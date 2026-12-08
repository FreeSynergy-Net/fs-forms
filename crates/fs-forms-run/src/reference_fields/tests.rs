//! What the draw path of a window gives a block for its reference fields, with a fake owner of `Person`.
//!
//! Pattern: none (tests; a Test Double stands for the records and the owner).

use std::sync::{Arc, Mutex};

use fs_components_core::form_read::{FormInput, FormRow, HeadRow, Heads};
use fs_components_core::referent::{AskerMark, ReasonWord, Referent, ShownText};
use fs_forms_bind::{Basic, FormRef, ModuleForm};
use fs_interfaces::module::{Named, RecordId, TargetType};
use fs_types::describe::{FieldDescription, TypeDescription};
use fs_types::types_capnp::BasicType;

use super::ReferenceFields;
use crate::block_input::input_for;
use crate::form_at::SourceId;
use crate::form_data::FormData;
use crate::names::{Candidates, Names, Referred, Sought};
use crate::records::{Records, SideItem};
use crate::view::Coded;

/// Every question, as `(type, ids)`.
type Asked = Arc<Mutex<Vec<(String, Vec<String>)>>>;

struct Persons {
    asked: Asked,
}

impl Names for Persons {
    fn owns(&self, target: &TargetType) -> bool {
        target.as_str() == "Person"
    }
    fn names(&self, target: &TargetType, ids: &[RecordId]) -> Vec<Referred> {
        self.asked.lock().unwrap().push((
            target.as_str().to_owned(),
            ids.iter().map(|i| i.as_str().to_owned()).collect(),
        ));
        ids.iter()
            .map(|id| match id.as_str() {
                "urn:ann" => Referred::Answer(Named::shown("Ann").with_detail("Berlin").of_asker()),
                "urn:gone" => Referred::Answer(Named::Gone),
                "urn:late" => Referred::Pending,
                _ => Referred::Answer(Named::NotShown),
            })
            .collect()
    }
    fn candidates(&self, _target: &TargetType, _sought: &Sought) -> Result<Candidates, Coded> {
        Ok(Candidates::Pending)
    }
}

/// The records of one window; `names` is its own connection.
struct Window {
    forms: Arc<Vec<FormData>>,
    names: Option<Asked>,
}

impl Records for Window {
    fn side(&self) -> Vec<SideItem> {
        Vec::new()
    }
    fn forms(&self) -> Arc<Vec<FormData>> {
        Arc::clone(&self.forms)
    }
    fn names_port(&self) -> Arc<dyn Names> {
        match &self.names {
            Some(asked) => Arc::new(Persons {
                asked: Arc::clone(asked),
            }),
            None => Arc::new(crate::names::NoNames),
        }
    }
}

const IDS: [&str; 5] = ["urn:ann", "urn:gone", "urn:late", "urn:secret", "urn:never"];

/// A form of `block` whose channel `assignee` is a reference to Person and whose channel `facts` one that names no type.
fn data(block: &str) -> FormData {
    let name = crate::blocks::forms_of(block)
        .first()
        .expect("a form")
        .name()
        .to_owned();
    let form = ModuleForm {
        form: FormRef {
            name,
            major: 1,
            minor: 0,
        },
        data_type: String::new(),
        map: vec![
            ("label".into(), vec!["title".into()]),
            ("assignee".into(), vec!["who".into()]),
            ("facts".into(), vec!["thing".into()]),
        ],
        fields: vec![
            ("title".into(), Basic::Text),
            ("who".into(), Basic::Reference),
            ("thing".into(), Basic::Reference),
        ],
    };
    let rows = IDS
        .iter()
        .map(|id| {
            let mut row = FormRow::of(id, &[("label", "T"), ("assignee", id), ("facts", id)]);
            for (channel, values) in &mut row.values {
                let path = match channel.as_str() {
                    "assignee" => "who",
                    "facts" => "thing",
                    _ => "title",
                };
                for v in values {
                    path.clone_into(&mut v.path);
                }
            }
            row
        })
        .collect();
    let mut description = TypeDescription::new("Task", "fs-tasks", "", "task");
    description.fields = vec![
        FieldDescription::new("who", BasicType::Reference).target("Person"),
        FieldDescription::new("thing", BasicType::Reference),
    ];
    FormData::read_only(form, rows).with_type_description(description)
}

fn looks(input: &FormInput, channel: &str) -> Vec<Option<Referent>> {
    input
        .rows
        .iter()
        .flat_map(|r| r.values_of(channel))
        .map(|v| v.refers.clone())
        .collect()
}

fn withheld(word: &str) -> Option<Referent> {
    ReasonWord::parse(word).map(Referent::Withheld)
}

fn expected() -> Vec<Option<Referent>> {
    vec![
        Some(Referent::Name {
            name: ShownText::new("Ann"),
            detail: Some(ShownText::new("Berlin")),
            mine: AskerMark::Mine,
        }),
        withheld("ref-gone"),
        Some(Referent::Waiting),
        withheld("ref-not-shown"),
        withheld("ref-not-shown"),
    ]
}

#[test]
fn every_block_of_the_window_gets_every_reference_value_told_with_one_question_per_type() {
    for block in ["board", "table", "code-editor"] {
        let asked = Asked::default();
        let window = Window {
            forms: Arc::new(vec![data(block)]),
            names: Some(Arc::clone(&asked)),
        };

        let input = input_for(&window, (block, SourceId::UNSAID), &[]);

        assert_eq!(looks(&input, "assignee"), expected(), "{block}");
        assert_eq!(
            looks(&input, "facts"),
            vec![withheld("ref-kind-unknown"); IDS.len()],
            "{block}"
        );
        assert_eq!(looks(&input, "label"), vec![None; IDS.len()], "{block}");
        // the id stays the key
        let keys: Vec<&str> = input.rows.iter().flat_map(|r| r.all("assignee")).collect();
        assert_eq!(keys, IDS, "{block}");
        let asked = asked.lock().unwrap();
        assert_eq!(asked.len(), 1, "{block}");
        assert_eq!(asked[0].0, "Person");
        assert_eq!(asked[0].1.len(), IDS.len());
    }
}

#[test]
fn the_names_of_one_window_are_never_seen_by_another_over_the_same_records() {
    let forms = Arc::new(vec![data("board")]);
    let a = Window {
        forms: Arc::clone(&forms),
        names: Some(Asked::default()),
    };
    let b = Window {
        forms: Arc::clone(&forms),
        names: None,
    };

    let told = input_for(&a, ("board", SourceId::UNSAID), &[]);
    let other = input_for(&b, ("board", SourceId::UNSAID), &[]);

    assert_eq!(looks(&told, "assignee"), expected());
    assert_eq!(
        looks(&other, "assignee"),
        vec![withheld("ref-no-owner"); IDS.len()]
    );
    assert!(
        forms[0]
            .rows
            .iter()
            .all(|r| r.values_of("assignee")[0].refers.is_none())
    );
}

#[test]
fn the_heads_of_lanes_grouped_by_a_reference_are_told_and_others_are_not() {
    let data = data("board");
    let port = Persons {
        asked: Asked::default(),
    };
    let mut input = crate::form_data::input_of(&data);
    input.heads = Some(Heads::Rows(vec![
        HeadRow::new("urn:ann", ""),
        HeadRow::new("urn:secret", ""),
    ]));
    let heads = |input: &FormInput| match &input.heads {
        Some(Heads::Rows(rows)) => rows.iter().map(|h| h.refers.clone()).collect(),
        _ => Vec::new(),
    };

    let mut plain = input.clone();
    ReferenceFields::of(&data).tell(&mut plain, Some("label"), &port);
    ReferenceFields::of(&data).tell(&mut input, Some("assignee"), &port);

    assert_eq!(heads(&plain), vec![None, None]);
    assert_eq!(
        heads(&input),
        vec![expected()[0].clone(), withheld("ref-not-shown")]
    );
}

#[test]
fn an_empty_value_asks_nobody_and_says_nothing() {
    let mut data = data("board");
    data.rows = vec![FormRow::of("a", &[("assignee", "")])];
    data.rows[0].values[0].1[0] = fs_components_core::form_read::FieldValue::new("who", "");
    let asked = Asked::default();
    let port = Persons {
        asked: Arc::clone(&asked),
    };
    let mut input = crate::form_data::input_of(&data);

    ReferenceFields::of(&data).tell(&mut input, None, &port);

    assert_eq!(looks(&input, "assignee"), vec![None]);
    assert!(asked.lock().unwrap().is_empty());
}
