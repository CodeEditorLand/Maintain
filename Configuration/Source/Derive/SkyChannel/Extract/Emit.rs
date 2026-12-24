//! # Derive::SkyChannel::Extract::Emit: the Rust emit call sites and the targets they resolve to.
//!
//! ## Contract
//!
//! - `Legacy`: whether one Rust module's leading doc header marks it legacy.
//! - `Rust`: read every `sky://` emit call site in one Rust module.
//! - `Target`: a channel target an expression resolves to.
//! - `Collect_Consts` / `Collect_Tuples`: resolve the module-level `const` and
//!   tuple-returning function bindings.
//! - `Resolve_Expression` / `Same` / `Format_Expression`: resolve one
//!   expression to a target.
//! - `Collect_Suffixes` / `Suffix_Candidates` / `Add_Suffix_Token` / `Kebab`:
//!   narrow a dynamic `format!` channel prefix to the suffixes the module
//!   names.
//! - `Notify` / `Emitter`: classify an emitter call.
//!
//! ## Limits
//!
//! - Reads Rust syntax only; a macro or a function pointer that emits the
//!   channel is invisible.
//!
//! Because: the emit scan resolves every call site through one target model and
//! one expression resolver.

pub mod Call;

pub mod Collect;

pub mod Legacy;

pub mod Resolve;

pub mod Rust;

pub mod Suffix;

pub mod Target;
