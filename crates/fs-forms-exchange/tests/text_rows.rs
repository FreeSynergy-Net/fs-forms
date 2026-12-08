//! `[[text]]` rows: one row per key with every language, the same model as the `[[message]]` rows; what the model cannot keep
//! is refused, never dropped.

use std::path::Path;

use fs_forms_exchange::{Format, read_layout};

const HEAD: &str = "schema = 3\nkind = \"frontend\"\nid = \"t\"\nextends = \"net.freesynergy.T\"\nexec = \"fs-forms-run\"\ntitle = \"a\"\n";

/// (element id, key, language, message)
type Row = (String, String, String, String);

fn read(rows: &str) -> Result<Vec<Row>, Vec<String>> {
    let file = format!("{HEAD}\n{rows}");
    match read_layout(&mut file.as_bytes(), Path::new("t.toml"), Format::Toml) {
        Ok(doc) => Ok(doc
            .messages
            .into_iter()
            .map(|m| {
                let elem = m.elem.map(|e| e.as_str().to_owned()).unwrap_or_default();
                (elem, m.v.key, m.v.lang, m.v.message)
            })
            .collect()),
        Err(problems) => Err(problems.iter().map(|p| format!("{p:?}")).collect()),
    }
}

#[test]
fn a_text_row_is_the_same_as_one_message_row_per_language() {
    let short = read("[[text]]\nkey = \"a\"\nmap = { de = \"Neu\", en = \"New\" }\n").unwrap();
    let long = read(
        "[[message]]\nelem = \"message:a/de\"\nkey = \"a\"\nlang = \"de\"\ntext = \"Neu\"\n\n\
         [[message]]\nelem = \"message:a/en\"\nkey = \"a\"\nlang = \"en\"\ntext = \"New\"\n",
    )
    .unwrap();
    assert_eq!(short, long);
}

fn refused(row: &str, cause: &str) {
    let problems = read(row).unwrap_err();
    assert!(
        problems.iter().any(|p| p.contains(cause)),
        "{row}: {problems:?}"
    );
}

#[test]
fn what_the_model_cannot_keep_is_refused() {
    refused(
        "[[text]]\nkey = \"a\"\ncommon = \"common.new\"\n",
        "text-common-unsupported",
    );
    refused(
        "[[text]]\nkey = \"a\"\nmap = { en = \"x\" }\nreason = \"why\"\n",
        "text-common-unsupported",
    );
}

#[test]
fn a_broken_row_is_said() {
    refused("[[text]]\nkey = \"a\"\n", "key-missing");
    refused("[[text]]\nkey = \"a\"\nmap = {}\n", "key-missing");
    refused("[[text]]\nkey = \"a\"\nmap = { en = 1 }\n", "type");
    refused(
        "[[text]]\nkey = \"a\"\nmap = { en = \"x\" }\nlang = \"en\"\n",
        "key-unknown",
    );
}
