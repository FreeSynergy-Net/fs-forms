//! The words `{param}` in every string of a description outside the messages. Element ids carry none (their rule has no brace).
//!
//! Pattern: Visitor over the strings; the grammar is read by `fs_module::ParamSource` (Interpreter, RFC 6570 level 1).

use std::collections::BTreeSet;

use fs_module::ParamSource;

use crate::codes::LayoutCode;
use crate::doc::{
    ActionTarget, BindFrom, BlockDoc, FilterDoc, Item, LayoutDoc, MenuDoc, SourceScope,
};
use crate::place::{AttrDoc, PlaceNode};
use crate::shim::Coded;
use crate::template::{Fill, Template};
use crate::template_names::ParamName;

/// The word of the host as written: it passes through unchanged.
const HOST_TEXT: &str = "{selected-list}";

struct Words<'a> {
    template: &'a Template,
    fill: &'a Fill,
    out: &'a mut Vec<Coded<LayoutCode>>,
    /// The words met so far.
    seen: BTreeSet<ParamName>,
}

impl Words<'_> {
    /// Fills one string; a string with a problem stays as it is.
    fn text(&mut self, text: &mut String, line: u32) {
        if !text.contains(['{', '}']) {
            return;
        }
        let source = ParamSource::new("word", text.as_str());
        let unknown: Vec<String> = if source.is_valid() {
            // the grammar gives no empty name and none with a brace, so every one parses
            let names: Vec<ParamName> = source
                .vars()
                .into_iter()
                .filter_map(ParamName::parse)
                .collect();
            let unknown = names
                .iter()
                .filter(|n| !n.is_host() && !self.template.declares(n))
                .map(|n| format!("{{{n}}}"))
                .collect();
            self.seen.extend(names);
            unknown
        } else {
            vec![text.clone()]
        };
        if !unknown.is_empty() {
            for word in unknown {
                self.out.push(
                    Coded::new(LayoutCode::FillWordUnknown)
                        .with("template", self.template.id())
                        .with("word", word)
                        .with("line", line),
                );
            }
            return;
        }
        let fill = self.fill;
        let filled = source.expand(|n| {
            let name = ParamName::parse(n)?;
            if name.is_host() {
                Some(HOST_TEXT)
            } else {
                fill.written(&name)
            }
        });
        if let Some(filled) = filled {
            *text = filled; // `None`: a value is missing, already reported
        }
    }

    fn opt(&mut self, text: &mut Option<String>, line: u32) {
        if let Some(t) = text {
            self.text(t, line);
        }
    }

    fn scope(&mut self, scope: &mut Option<SourceScope>, line: u32) {
        let Some(s) = scope else { return };
        let mut text = s.text().to_owned();
        self.text(&mut text, line);
        if let Some(filled) = SourceScope::from_text(&text) {
            *s = filled;
        } else {
            self.out.push(
                Coded::new(LayoutCode::ImportInvalid)
                    .with("file", self.template.id())
                    .with("line", line)
                    .with("cause", "scope-invalid"),
            );
        }
    }

    fn menu(&mut self, items: &mut [Item<MenuDoc>]) {
        for m in items {
            self.opt(&mut m.v.label_key, m.line);
            if let Some((_, command)) = &mut m.v.command {
                self.text(command, m.line);
            }
            self.opt(&mut m.v.shortcut, m.line);
            self.opt(&mut m.v.view, m.line);
            self.menu(&mut m.v.children);
        }
    }

    fn attrs(&mut self, set: &mut [Item<AttrDoc>]) {
        for a in set {
            self.text(&mut a.v.name, a.line);
            self.text(&mut a.v.value, a.line);
        }
    }

    fn block(&mut self, b: &mut BlockDoc, line: u32) {
        self.text(&mut b.place, line);
        self.text(&mut b.block, line);
        self.opt(&mut b.title_key, line);
        self.opt(&mut b.text_key, line);
        self.attrs(&mut b.set);
        for bd in &mut b.bindings {
            self.text(&mut bd.v.slot, bd.line);
            match &mut bd.v.from {
                BindFrom::Field { path, role } => {
                    self.text(path, bd.line);
                    self.text(role, bd.line);
                }
                BindFrom::Grouping(t) | BindFrom::Order(t) | BindFrom::Command(t) => {
                    self.text(t, bd.line);
                }
                BindFrom::Records | BindFrom::Lock | BindFrom::Condition => {}
            }
            for s in bd.v.schemes.iter_mut().flatten() {
                self.text(&mut s.v, s.line);
            }
        }
    }

    fn places(&mut self, items: &mut [Item<PlaceNode>]) {
        for it in items {
            match &mut it.v {
                PlaceNode::Block(b) => self.block(b, it.line),
                PlaceNode::Frame(f) => {
                    self.text(&mut f.place, it.line);
                    self.text(&mut f.frame, it.line);
                    self.attrs(&mut f.set);
                    self.places(&mut f.children);
                }
                PlaceNode::Frontend(e) => {
                    self.text(&mut e.place, it.line);
                    self.text(&mut e.key.extends, it.line);
                    self.text(&mut e.key.frontend, it.line);
                    for flag in &mut e.user {
                        self.text(flag, it.line);
                    }
                }
            }
        }
    }

    fn filter(&mut self, f: &mut Item<FilterDoc>) {
        match &mut f.v {
            FilterDoc::Op { children, .. } => {
                for c in children {
                    self.filter(c);
                }
            }
            FilterDoc::Is {
                path,
                value,
                low,
                high,
                values,
                ..
            } => {
                self.text(path, f.line);
                self.opt(value, f.line);
                self.opt(low, f.line);
                self.opt(high, f.line);
                for v in values {
                    self.text(&mut v.v, v.line);
                }
            }
        }
    }
}

/// Fills every word of `doc` and returns the words it met (filled or not); problems are appended to `out`.
pub(crate) fn fill_words(
    doc: &mut LayoutDoc,
    template: &Template,
    fill: &Fill,
    out: &mut Vec<Coded<LayoutCode>>,
) -> BTreeSet<ParamName> {
    let mut w = Words {
        template,
        fill,
        out,
        seen: BTreeSet::new(),
    };
    w.text(&mut doc.exec, 0);
    w.text(&mut doc.title_key, 0);
    w.opt(&mut doc.style, 0);
    for r in &mut doc.requires {
        w.text(&mut r.v.range, r.line);
    }
    for s in &mut doc.sources {
        w.text(&mut s.v.range, s.line);
        w.text(&mut s.v.data_type, s.line);
        w.scope(&mut s.v.scope, s.line);
    }
    w.menu(&mut doc.menu);
    for p in &mut doc.pages {
        w.text(&mut p.v.page, p.line);
        w.text(&mut p.v.frame, p.line);
        for b in &mut p.v.blocks {
            w.block(&mut b.v, b.line);
        }
        w.places(&mut p.v.places);
    }
    for a in &mut doc.actions {
        match &mut a.v.target {
            ActionTarget::Command { command, .. } => w.text(command, a.line),
            ActionTarget::Workflow(r) => w.text(&mut r.0, a.line),
            ActionTarget::Open { .. } => {}
        }
    }
    for v in &mut doc.views {
        w.text(&mut v.v.view, v.line);
        if let Some(o) = &mut v.v.owner {
            w.text(&mut o.0, v.line);
        }
        w.opt(&mut v.v.grouping, v.line);
        w.opt(&mut v.v.search_kind, v.line);
        for o in &mut v.v.orders {
            w.text(&mut o.v.name, o.line);
        }
        if let Some(f) = &mut v.v.filter {
            w.filter(f);
        }
    }
    w.seen
}
