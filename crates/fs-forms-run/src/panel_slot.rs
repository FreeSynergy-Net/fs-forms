//! The panels of one window that were opened by a command while it runs: a keyed list, one entry per key, the same key never twice.
//! It keeps them and wakes the window; drawing them is `panel`, making their pages is `panel_place`. Removing an entry drops the
//! child's page and with it its records (the connection of the child signs off).
//!
//! Pattern: Registry (keyed, in the order of opening) with the port `Repaint` as the wake-up.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::panel::Embedded;
use crate::repaint::{BlincRepaint, Repaint};
use crate::window_owner::WindowId;

/// The command that closes the panel opened last (the key Escape).
pub(crate) const CLOSE: &str = "panel.close";

type OnClosed = Box<dyn FnOnce() + Send>;

struct Entry {
    key: WindowId,
    head: String,
    child: Embedded,
    on_closed: OnClosed,
}

/// One panel as the page draws it.
pub(crate) struct Shown {
    pub key: WindowId,
    pub head: String,
    pub child: Embedded,
}

/// The panels of a window. The default is the slot of a page that takes none (a child page, a host without a place for panels).
pub(crate) struct PanelSlot {
    entries: Mutex<Vec<Entry>>,
    repaint: Arc<dyn Repaint>,
    /// The words of the close button; `None` in a slot that takes no panels.
    close_word: Option<String>,
}

impl Default for PanelSlot {
    fn default() -> Self {
        Self {
            entries: Mutex::default(),
            repaint: Arc::new(BlincRepaint),
            close_word: None,
        }
    }
}

impl PanelSlot {
    /// The slot of a window that takes panels; `close_word` names the close button, `repaint` wakes the window.
    pub(crate) fn for_window(close_word: String, repaint: Arc<dyn Repaint>) -> Arc<Self> {
        Arc::new(Self {
            entries: Mutex::default(),
            repaint,
            close_word: Some(close_word),
        })
    }

    /// Whether a panel can come while the window runs: its style sheet has to hold the rules from the start (it is read once).
    pub(crate) fn takes_panels(&self) -> bool {
        self.close_word.is_some()
    }

    pub(crate) fn close_word(&self) -> &str {
        self.close_word.as_deref().unwrap_or_default()
    }

    fn entries(&self) -> MutexGuard<'_, Vec<Entry>> {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Adds the panel `key`; `false` (and `on_closed` never runs) when it is there already.
    pub(crate) fn open(
        &self,
        key: WindowId,
        head: String,
        child: Embedded,
        on_closed: OnClosed,
    ) -> bool {
        {
            let mut entries = self.entries();
            if entries.iter().any(|e| e.key == key) {
                return false;
            }
            entries.push(Entry {
                key,
                head,
                child,
                on_closed,
            });
        }
        self.repaint.wake();
        true
    }

    /// Removes the panel `key`; `false` when there is none.
    pub(crate) fn close(&self, key: &WindowId) -> bool {
        let gone = {
            let mut entries = self.entries();
            let at = entries.iter().position(|e| &e.key == key);
            at.map(|at| entries.remove(at))
        };
        self.dispose(gone)
    }

    /// Removes the panel opened last; `false` when there is none.
    pub(crate) fn close_last(&self) -> bool {
        let gone = self.entries().pop();
        self.dispose(gone)
    }

    /// Outside the lock: dropping the child and `on_closed` may call back into the window.
    fn dispose(&self, gone: Option<Entry>) -> bool {
        let Some(entry) = gone else {
            return false;
        };
        drop(entry.child);
        (entry.on_closed)();
        self.repaint.wake();
        true
    }

    /// The panels now, in the order of opening.
    pub(crate) fn shown(&self) -> Vec<Shown> {
        self.entries()
            .iter()
            .map(|e| Shown {
                key: e.key.clone(),
                head: e.head.clone(),
                child: e.child.clone(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use fs_components_words::Locale;

    use super::PanelSlot;
    use crate::panel::beside;
    use crate::panel_place::PanelPlace;
    use crate::repaint::Repaint;
    use crate::window_owner::WindowId;

    #[derive(Default)]
    struct Wakes(AtomicUsize);

    impl Repaint for Wakes {
        fn wake(&self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn child() -> crate::panel::Embedded {
        let place = PanelPlace::of_window(&Locale::english(), Arc::<crate::StyleCell>::default());
        let opened = crate::panel_tests::opened();
        crate::FormPlace::show(
            &place,
            &WindowId::of("p", "x"),
            "x",
            opened,
            Box::new(|| {}),
        )
        .expect("shown");
        place.slot.shown().remove(0).child
    }

    #[test]
    fn one_panel_per_key_closing_runs_its_end_once_and_wakes_the_window() {
        let wakes = Arc::new(Wakes::default());
        let slot = PanelSlot::for_window("Close".into(), wakes.clone());
        let ended = Arc::new(AtomicUsize::new(0));
        let end = || {
            let ended = ended.clone();
            Box::new(move || {
                ended.fetch_add(1, Ordering::SeqCst);
            })
        };
        let (a, b) = (WindowId::of("p", "a"), WindowId::of("p", "b"));
        assert!(slot.open(a.clone(), "A".into(), child(), end()));
        assert!(!slot.open(a.clone(), "A".into(), child(), end()));
        assert!(slot.open(b.clone(), "B".into(), child(), end()));
        assert_eq!((slot.shown().len(), wakes.0.load(Ordering::SeqCst)), (2, 2));
        assert!(slot.close_last(), "the one opened last");
        assert_eq!(slot.shown()[0].key, a);
        assert!(!slot.close(&b), "gone already");
        assert!(slot.close(&a));
        assert!(!slot.close_last());
        assert_eq!(ended.load(Ordering::SeqCst), 2);
        assert_eq!(wakes.0.load(Ordering::SeqCst), 4);
    }

    #[test]
    fn the_page_keeps_its_room_and_a_narrow_window_is_all_panel() {
        assert_eq!(beside(1000.0, 320.0), (480.0, 520.0));
        assert_eq!(beside(700.0, 320.0), (320.0, 380.0));
        assert_eq!(beside(640.0, 320.0), (320.0, 320.0));
        assert_eq!(beside(639.0, 320.0), (0.0, 639.0));
        assert!(!PanelSlot::default().takes_panels());
    }
}
