//! The words of a file: `[[text]]` rows (one row per key, every language in `map`) and the older `[[message]]` rows (one row per
//! key and language). Both become the same elements of the model, so the store and the wire keep what they had.
//!
//! Pattern: Adapter (the import form of a text object to the rows of the model).
//!
//! A reference by another key (`common = "..."`) and an override of a shared text (`reason = "..."`) are refused, never dropped:
//! the layouts contract has no place for them yet. A part that wants a shared text writes its name where it writes a key
//! (`label = "common.new"`).

use fs_forms_layout::{ElemId, ElemKind, Item, MessageDoc};

use crate::fields::{Ctx, Fields};
use crate::read::items;
use crate::tree::Tree;

/// All words of the file, the `[[message]]` rows first (their order in the model is by key and language anyway).
pub(crate) fn messages(f: &mut Fields<'_>, cx: &mut Ctx<'_>) -> Vec<Item<MessageDoc>> {
    let mut out = items(f.list(cx, "message"), "message", cx, |f, cx| MessageDoc {
        key: f.req_str(cx, "key"),
        lang: f.req_str(cx, "lang"),
        message: f.req_str(cx, "text"),
    });
    for row in f.list(cx, "text") {
        text_row(row, cx, &mut out);
    }
    out
}

/// One `[[text]]` row as one element per language; its ids are the natural ones (`message:<key>/<lang>`).
fn text_row(row: &Tree, cx: &mut Ctx<'_>, out: &mut Vec<Item<MessageDoc>>) {
    let Some(mut row) = Fields::new(row, "text", cx) else {
        return;
    };
    let line = row.line();
    let key = row.req_str(cx, "key");
    for later in ["common", "reason"] {
        if row.str(cx, later).is_some() {
            cx.bad_at(line, "text-common-unsupported", later);
        }
    }
    let map = row.table(cx, "map").map(|(map, _)| map).unwrap_or_default();
    if map.is_empty() {
        cx.bad_at(line, "key-missing", "map");
    }
    for (lang, value) in map {
        let Tree::Str(message) = value else {
            cx.bad_at(line, "type", lang);
            continue;
        };
        out.push(Item {
            elem: Some(ElemId::natural(ElemKind::Message, &[&key, lang])),
            line,
            v: MessageDoc {
                key: key.clone(),
                lang: lang.clone(),
                message: message.clone(),
            },
        });
    }
    row.done(cx);
}
