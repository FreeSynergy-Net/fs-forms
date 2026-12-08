//! The record a create has just made is chosen where the page offers it. The one that carried the create out only tells the page
//! ([`MadeScope::made`]); the `select` of the page whose options hold that record takes it when it is drawn with the new options
//! (before that the id is no option of it and the choice would be lost). No kind of record is known here: the options of the source
//! say which `select` it belongs to; a record no `select` offers changes nothing.
//!
//! Pattern: Mailbox (one pending id, handed out once) - nearest in the catalog: Observer, with the observer asking at its next draw.

use std::sync::{Arc, Mutex, PoisonError};

use fs_components_core::form_read::FormInput;
use fs_components_core::page_scope::{NoScope, PageScope};
use fs_components_core::states::Load;
use fs_components_widgets::select;

use crate::page_scope::{ActiveScope, HostScope};
use crate::place_info::PlaceInfo;
use crate::repaint::{BlincRepaint, Repaint};

/// The pending record of one page.
#[derive(Debug, Default)]
pub(crate) struct Pending(Mutex<Option<String>>);

impl Pending {
    fn put(&self, record: &str) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(record.to_owned());
    }

    /// The pending record, once, when `offered` says it is one of the options.
    pub(crate) fn take_if(&self, offered: impl Fn(&str) -> bool) -> Option<String> {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if held.as_deref().is_some_and(offered) {
            held.take()
        } else {
            None
        }
    }
}

/// Pattern: Null Object by default - a page scope that can be told which record was just made; a scope without a page ignores it.
pub(crate) trait MadeScope: PageScope {
    /// A create made `record`.
    fn made(&self, _record: &str) {}
}

impl MadeScope for NoScope {}

impl MadeScope for HostScope {
    fn made(&self, record: &str) {
        self.pending.put(record);
        BlincRepaint.wake();
    }
}

/// The menu bar tells the page that is shown now.
impl MadeScope for ActiveScope {
    fn made(&self, record: &str) {
        self.now().made(record);
    }
}

/// Shorthand for what a click and a question hold.
pub(crate) type Scope = Arc<dyn MadeScope>;

/// For a `select` of one choice that now offers the pending record: its scope and that record. Asked before the component gets the
/// input, chosen after it ([`choose`]): only then is the record one of its options.
pub(crate) fn offered(
    page: &HostScope,
    block: &str,
    info: &PlaceInfo,
    input: &FormInput,
) -> Option<(String, String)> {
    let is_select = crate::blocks::widget_of(block).is_some_and(|w| w == select::form_view::WIDGET);
    let several = info.options.get("multiple").is_some_and(|v| v == "true");
    let waiting = matches!(input.load, Load::Loading | Load::Failed(_));
    if !is_select || several || waiting {
        return None;
    }
    let record = page
        .pending
        .take_if(|id| input.rows.iter().any(|r| r.key == id))?;
    let scope = info.options.get("scope").map_or("all", String::as_str);
    Some((scope.to_owned(), record))
}

/// Chooses what [`offered`] found; called without a lock of the mounts (the listeners of the scope run now).
pub(crate) fn choose(page: &HostScope, made: Option<(String, String)>) {
    if let Some((scope, record)) = made {
        page.choose(&scope, Some(&record));
    }
}
