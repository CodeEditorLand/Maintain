//! # Derive::SkyChannel::Extract::Emit::Rust::RustCollector: The one selection pass over a parsed Rust module.
//!
//! ## Contract
//!
//! - `Struct`: the one selection pass over a parsed Rust module.
//!
//! ## Limits
//!
//! - One leaf of `Derive::SkyChannel::Extract::Emit::Rust`; the parent module
//!   owns the shared contract.

use bbtree::unsync::BBTreeMap;

use crate::Derive::Channel::Project::Event;
use crate::Derive::SkyChannel::Extract::Emit::Target::Enum as Target;
use crate::Derive::SkyChannel::Project::Emit;

/// The one selection pass over a parsed Rust module.
pub(crate) struct Struct<'a> {
	/// The repository-relative file the call sites were read from.
	pub(crate) File:String,

	/// The emit call sites found, in source order.
	pub(crate) Found:Vec<Emit::Struct>,

	/// The event table that resolves a `SkyEvent::Enum::<Variant>` argument.
	pub(crate) Events:&'a [Event::Struct],

	/// The module-level `const` bindings that hold a resolved wire, a
	/// `format!` prefix or a union of them.
	pub(crate) Consts:&'a BBTreeMap<String, Target>,

	/// The module-level function bindings whose last expression resolves to a
	/// wire (`AlreadyOpenEvent`, `Webview::Event_Of` and their kind).
	pub(crate) Tuples:&'a BBTreeMap<String, Target>,

	/// The suffix literals named in this module, used to narrow a dynamic
	/// `format!` channel prefix to the wires it can actually complete.
	pub(crate) Suffixes:&'a [String],

	/// The local `let` bindings per open block that hold a resolved wire or
	/// a `format!` prefix.
	pub(crate) Scopes:Vec<BBTreeMap<String, Target>>,
}

#[path = "RustCollector/Expand.rs"]
pub mod Expand;

#[path = "RustCollector/ImplVisit.rs"]
pub mod ImplVisit;

#[path = "RustCollector/Record.rs"]
pub mod Record;

#[path = "RustCollector/Resolve.rs"]
pub mod Resolve;
