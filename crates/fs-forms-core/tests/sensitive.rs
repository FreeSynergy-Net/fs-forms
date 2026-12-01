//! Sensitive surveys: DPV categories, and the store that refuses them unencrypted.

mod common;

use std::sync::Arc;

use common::*;
use fs_forms_core::{Anonymity, Error, SurveyRepo};
use fs_objects::traits::UnloggedObjects;
use fs_objects::{OpenOptions, TursoStore};

async fn file_store(opts: OpenOptions) -> (Arc<TursoStore>, std::path::PathBuf) {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path =
        std::env::temp_dir().join(format!("fs-forms-test-{}-{nanos}.db", std::process::id()));
    (
        Arc::new(
            TursoStore::open_with(&path, opts.with_owner(fs_objects::testing::owner()))
                .await
                .unwrap(),
        ),
        path,
    )
}

fn cleanup(path: &std::path::Path) {
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
}

const HEALTH: &str = "pd:Health";

#[tokio::test]
async fn an_unencrypted_store_refuses_the_categories() {
    let (main, path) = file_store(OpenOptions::default()).await;
    let ballots = Arc::new(mem_store().await);
    let repo = SurveyRepo::new(main, ballots, ME);
    let s = repo
        .create("Health check", Anonymity::AnonymousOpen, &[])
        .await
        .unwrap();
    let err = repo.classify(s.id(), &[HEALTH.into()]).await.unwrap_err();
    assert!(
        matches!(err, Error::Store(fs_objects::Error::EncryptionRequired(_))),
        "{err}"
    );
    assert_eq!(
        repo.get(s.id()).await.unwrap().unwrap().envelope.sensitive,
        [] as [std::string::String; 0]
    );
    drop(repo);
    cleanup(&path);
}

#[tokio::test]
async fn opted_out_the_survey_and_the_box_carry_the_categories() {
    // `OpenOptions` is non-exhaustive: set the field on a default
    let mut opts = OpenOptions::default();
    opts.allow_sensitive_unencrypted = true;
    let (main, path) = file_store(opts).await;
    let ballots = Arc::new(mem_store().await);
    let repo = SurveyRepo::new(main, ballots.clone(), ME)
        .with_ai_marking(std::sync::Arc::new(common::ai::Marks));
    let s = repo
        .create("Health check", Anonymity::AnonymousOpen, &[])
        .await
        .unwrap();
    let (_, q) = repo.add_question(s.id(), pick()).await.unwrap();
    let s = repo.classify(s.id(), &[HEALTH.into()]).await.unwrap();
    assert_eq!(s.envelope.sensitive, [HEALTH]);
    let s = repo.publish(s.id()).await.unwrap();
    repo.submit(s.id(), human(), choice(q, "a")).await.unwrap();
    let b = ballots.read_unlogged(s.id()).await.unwrap().unwrap();
    assert_eq!(
        b.envelope.sensitive,
        [HEALTH],
        "the box copies the categories"
    );
    let s = repo
        .classify(s.id(), &["pd:Religion".into()])
        .await
        .unwrap();
    let b = ballots.read_unlogged(s.id()).await.unwrap().unwrap();
    assert_eq!(
        b.envelope.sensitive,
        ["pd:Religion"],
        "reclassifying reaches the box too"
    );
    drop(repo);
    cleanup(&path);
}

#[tokio::test]
async fn an_unencrypted_ballot_store_refuses_the_box_of_a_sensitive_survey() {
    let main = Arc::new(mem_store().await);
    let (ballots, path) = file_store(OpenOptions::default()).await;
    let repo =
        SurveyRepo::new(main, ballots, ME).with_ai_marking(std::sync::Arc::new(common::ai::Marks));
    let s = repo
        .create("Faith", Anonymity::AnonymousOpen, &[])
        .await
        .unwrap();
    let (_, q) = repo.add_question(s.id(), pick()).await.unwrap();
    repo.classify(s.id(), &["pd:Religion".into()])
        .await
        .unwrap();
    let s = repo.publish(s.id()).await.unwrap();
    let r = repo.submit(s.id(), human(), choice(q, "a")).await;
    assert!(
        matches!(
            r,
            Err(Error::Store(fs_objects::Error::EncryptionRequired(_)))
        ),
        "{r:?}"
    );
    drop(repo);
    cleanup(&path);
}
