//! # ui-schema-rust-material-code: `@ui-schema/material-code`, translated to Rust
//!
//! From `@ui-schema/material-code`: UI Schema's Material code widgets (WidgetCode, WidgetCodeSelectable, CodeBar) and the Material editor theme and highlight style, drawn with egui and Material 3.
//!
//! Part of ui-schema-rust-codemirror, an unofficial Rust translation of UI Schema's code editor widgets: [react-codemirror](https://github.com/ui-schema/react-codemirror)'s `@ui-schema/material-code`
//! translated by a pipeline (source -> BPMN step models -> Rust), not by hand, at commit `2ff088e`.
//! It is not an official UI Schema release. Its exports keep the original's names in snake_case; see the repository's
//! README.md for how it is made and what is proven to match.
#![allow(clippy::all)]

#[doc(hidden)]
pub use ui_schema_rust_runtime::{adapters, bridge, rt};
// the runtime's macros the translated code names through crate:: (constant text made once)
#[doc(hidden)]
pub use ui_schema_rust_runtime::{by_name, lit};
#[doc(hidden)]
pub use ui_schema_rust_runtime::slot;
#[doc(hidden)]
pub use ui_schema_rust_runtime::method_at;
#[doc(hidden)]
pub mod model;

/// The typed values and calls, the runtime's own; calls register this crate's model (and its dependencies') first.
#[doc(hidden)]
pub mod support {
    pub use ui_schema_rust_runtime::support::*;
    pub fn call(f: crate::rt::ProcFn, args: Vec<crate::rt::V>) -> Result<Value> { crate::register(); ui_schema_rust_runtime::support::call(f, args) }
    pub fn value_of(f: crate::rt::ProcFn) -> Result<Value> { crate::register(); ui_schema_rust_runtime::support::value_of(f) }
    pub fn run(f: impl FnOnce() -> crate::rt::R) -> Result<Value> { crate::register(); ui_schema_rust_runtime::support::run(f) }
}
pub use support::{Error, Key, Result, Value};

/// The translated library's raw values and calls, for the generated tests (not part of the public API).
#[doc(hidden)]
pub mod __translated {
    pub use ui_schema_rust_runtime::support::__translated::*;
    pub fn call_process(id: &str, args: &[crate::rt::V]) -> crate::rt::R { crate::register(); ui_schema_rust_runtime::support::__translated::call_process(id, args) }
    pub fn export_value(id: &str, name: &str) -> crate::rt::R { crate::register(); ui_schema_rust_runtime::support::__translated::export_value(id, name) }
    pub fn class_value(id: &str) -> crate::rt::R { crate::register(); ui_schema_rust_runtime::support::__translated::class_value(id) }
    pub fn class_new(id: &str, args: &[crate::rt::V]) -> crate::rt::R { crate::register(); ui_schema_rust_runtime::support::__translated::class_new(id, args) }
}


/// Joins this crate's model (after its dependencies') to the runtime's registry; the typed calls do it themselves.
pub fn register() {
    thread_local! { static DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    if DONE.with(|d| d.replace(true)) { return; }
    ui_schema_rust_ds_material::register();
    ui_schema_rust_kit_codemirror::register();
    ui_schema_rust_engine::register();
    ui_schema_rust::register();
    ui_schema_rust_runtime::model::register(ui_schema_rust_runtime::model::Model { name: "@ui-schema/material-code", process: model::process, class: model::class, library_class: model::library_class, react_error_handler: model::react_error_handler, param_keys: model::param_keys, live_objects: model::LIVE_OBJECTS, init_library: model::init_library, init_module: model::init_module });
}
