//! `fs-forms-run`: the forms host, read only, first frame (H3 of the host plan, `PLAN-forms-host.md` section 1).
//!
//! The process asks the layouts of `fs-forms serve` for the resolved description, lets the catalog say which block is built,
//! puts the window together from `fs-components` blocks only and shows every problem where it happened (a locked part says why,
//! with its code; nothing is left out without a word). It has no widget of its own, no table "type to block" and no program name.
//!
//! Stand of what it reads: the plan types of the probe H1 `unreviewed/probe-forms-h1-bind` (`fs-forms-bind`, commit `7dde60c`
//! plus unpushed work of the builder): [`view::View`] is the narrow projection of its `Plan`; the crate joins when it is pinned.
//!
//! Pattern: Facade: this file only declares modules and re-exports the public API.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

#[cfg(test)]
extern crate self as fs_forms_run;

mod action_check;
mod after_write;
mod args;
mod bind_actions;
mod bind_spec;
mod block_forms;
mod block_input;
mod block_styles;
mod blocks;
mod catalog;
mod changes;
mod choice_records;
mod choosers;
mod clock;
mod clock_port;
mod columns_use;
mod command_params;
mod compose;
mod composite;
#[cfg(test)]
mod composite_form_tests;
mod create_ask;
mod described;
mod draw;
mod drawn_places;
mod empty_page;
mod error;
mod feed;
mod file;
mod file_io;
mod file_places;
mod form_at;
mod form_check;
mod form_data;
mod form_place;
mod frame_run;
mod from_layout;
mod from_places;
mod frontend_cell;
mod head_words;
mod heads_use;
pub mod history;
mod host_word;
pub mod known_types;
mod lanes;
mod link;
mod made;
mod menu_run;
mod menus;
mod module_words;
mod names;
mod other_views;
mod overlays_port;
mod owner_filter;
mod page;
mod page_scope;
mod panel;
mod panel_place;
mod panel_slot;
#[cfg(test)]
mod panel_tests;
mod part_names;
mod parts;
mod place_info;
mod place_words;
mod record_hub;
mod records;
#[cfg(test)]
mod records_delegate_tests;
mod records_gestures;
#[cfg(test)]
mod records_names_delegate_tests;
#[cfg(test)]
mod records_page_delegate_tests;
mod records_refusal;
#[cfg(test)]
mod records_rescope_delegate_tests;
mod reference_fields;
mod repaint;
mod room;
mod rules_adapter;
mod run;
#[cfg(test)]
mod sample_clock_tests;
#[cfg(test)]
mod sample_probe;
mod scope_template;
mod screens;
mod selection;
#[cfg(test)]
#[path = "../tests/settings_module/mod.rs"]
mod settings_module;
mod settings_open;
mod settings_reach;
mod settings_records;
mod source_state;
mod sources;
mod standard;
mod status;
mod steps;
mod style;
#[cfg(test)]
mod title_start_tests;
mod title_word;
mod unfinished;
mod unsaid;
mod view;
mod view_told;
mod window_views;
pub use window_views::DeclaredViews;
mod window;
mod window_owner;
#[cfg(test)]
mod window_style_tests;
mod word_key;
mod words;
pub mod write;
mod write_gate;

pub use action_check::action_report;
pub use args::{Command, Config, HELP, parse};
pub use bind_spec::{block_spec, module_forms};
pub use block_forms::CatalogBlockForms;
pub use blocks::Blocks;
pub use catalog::{Catalog, TestCatalog};
pub use changes::{ChangeCounter, ChangeWatch};
pub use clock::{Clock, FixedClock, Moment, SystemClock};
pub use command_params::{Access, Choice, DeclaredCommand, Param, ParamKind, declared, param};
pub use compose::{Composition, HostState, Node, ScreenTree, compose};
pub use composite::{CompositeRecords, RecordsPart};
pub use described::{Described, open_described, package_dir};
pub use error::{EXIT_CONTRACT, HostError};
pub use feed::{Feed, HeadsRef, OPENED, SELECTED_LIST, Want, feeds_of, wants_of};
pub use file::{FileLink, Loaded};
pub use form_at::{FormAt, SourceId};
pub use form_check::{Finding, problems as form_problems, report as form_report};
pub use form_data::{FormData, FormRecords, FormRow, input_of};
pub use form_place::{FormPlace, OpenedForm, WindowPlace};
pub use from_layout::view_of;
/// The question and the refusal [`Records::asked`] names (also in [`delegate_gestures`]).
pub use fs_components_core::{ask::CommandAsk, form_write::WriteRefused};
/// The answer of a call to the module (the macro [`delegate_gestures`] names it).
pub use fs_components_kanban::Answer;
pub use fs_interfaces::module::RevisionToken;
pub use fs_module::CommandKind;
pub use fs_objects::UndoState;
pub use host_word::HostFill;
pub use lanes::{Placed, pick, placed};
pub use link::{FixtureLink, LayoutLink, SocketLink};
pub use module_words::ModuleWords;
pub use names::{
    Candidates, Names, NamesFault, NamesSample, NamesStage, NoNames, Questions, Referred, Sought,
    check_names, listed_notice, target_of,
};
pub use owner_filter::OwnerFilter;
pub use page_scope::HostScope;
pub use place_info::PlaceInfo;
pub use record_hub::fake::{FakeModule, HoldCounts};
pub use record_hub::{ChangeSink, Link, Module, RecordGrip, RecordHub, RecordKey};
pub use records::{NoRecords, Records, SideItem, Unavailable, refused};
pub use repaint::{BlincRepaint, Repaint};
pub use rules_adapter::ContractRules;
pub use run::{run, run_code, run_code_in, run_code_with, run_with};
pub use settings_open::{SettingsOpener, SettingsParts, SettingsPort};
pub use settings_reach::SettingsReach;
pub use sources::{NoSources, Opened, Sources, name_of, open};
pub use style::{DEFAULT_STYLE, StyleCell, StyleSource, resolve, unknown};
pub use view::{ActionView, Coded, MenuItem, MenuState, PageView, PlaceText, PlaceView, View};
pub use window::{app, app_clocked, app_hosted, app_styled, app_with};
pub use window_owner::fake::{CountingRecords, FakeHold, FakeWindows};
pub use window_owner::host::{
    Asked, BlincSurfaces, Descriptions, HostWindows, Modules, OpenAsk, Surfaces,
};
pub use window_owner::{
    Decision, OpenFrontend, Opened as WindowOpened, OpenedFrontend, Placement, WhenOpen, WindowId,
    WindowOwner, decide, notice_of,
};
pub use word_key::word_key;
pub use words::{TEXTS, session_locale, words};
pub use write::{Invocation, Writer, allowed, args_of, command_key};
pub use write_gate::{DialogKey, Expectation, MISSING_EXPECTATION, OpenDialogs, Pin, ask_refused};
