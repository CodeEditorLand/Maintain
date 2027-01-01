//! # DeriveSkyChannel::SkyChannel::Extract::Emit::Rust::RustCollector: The one selection pass over a parsed Rust module.
//!
//! ## Contract
//!
//! - `RustRustCollector`: the one selection pass over a parsed Rust module.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Emit::Rust`; the parent module
//!   owns the shared contract.

/// The one selection pass over a parsed Rust module.
pub struct RustRustCollector<'a> {

	/// The repository-relative file the call sites were read from.
	pub File:String,

	/// The emit call sites found, in source order.
	pub Found:Vec<Emit::ProjectEmit>,

	/// The event table that resolves a `SkyEvent::Enum::<Variant>` argument.
	pub Events:&'a [Event::ProjectEventRow],

	/// The module-level `const` bindings that hold a resolved wire, a
	/// `format!` prefix or a union of them.
	pub Consts:&'a BBTreeMap<String, Target>,

	/// The module-level function bindings whose last expression resolves to a
	/// wire (`AlreadyOpenEvent`, `Webview::Event_Of` and their kind).
	pub Tuples:&'a BBTreeMap<String, Target>,

	/// The suffix literals named in this module, used to narrow a dynamic
	/// `format!` channel prefix to the wires it can actually complete.
	pub Suffixes:&'a [String],

	/// The local `let` bindings per open block that hold a resolved wire or
	/// a `format!` prefix.
	pub Scopes:Vec<BBTreeMap<String, Target>>,
}

#[path = "RustCollector/Expand.rs"]
pub mod Expand;

#[path = "RustCollector/ImplVisit.rs"]
pub mod ImplVisit;

#[path = "RustCollector/Record.rs"]
pub mod Record;

#[path = "RustCollector/Resolve.rs"]
pub mod Resolve;

use bbtree::unsync::BBTreeMap;

use crate::{
	SkyChannel::{Extract::Emit::Target::Enum as Target, Project::Emit},
};

use ::DeriveChannel::Channel::Project::Event;
