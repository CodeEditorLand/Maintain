//! # Codegen::Sync::Registry::SkyChannel::RequestCollector::Struct: the selection pass state for `SendUserInterfaceRequest`
//!
//! ## Contract
//!
//! - `Struct`: the selection pass state over one parsed Rust module: the
//!   file, the call sites found, the event table and the open block scopes.

/// The one selection pass over a parsed Rust module for
/// `SendUserInterfaceRequest` call sites.
pub(in crate::Codegen::Sync::Registry::SkyChannel) struct Struct<'a> {
	/// The repository-relative file the call sites were read from.
	pub(in crate::Codegen::Sync::Registry::SkyChannel) File:String,

	/// The emit call sites found, in source order.
	pub(in crate::Codegen::Sync::Registry::SkyChannel) Found:Vec<Emit::Struct>,

	/// The event table that resolves a `SkyEvent::Enum::<Variant>` argument.
	pub(in crate::Codegen::Sync::Registry::SkyChannel) Events:&'a [Event::Struct],

	/// The local `let` bindings per open block that hold a resolved wire.
	pub(in crate::Codegen::Sync::Registry::SkyChannel) Scopes:Vec<BBTreeMap<String, String>>,
}

use bbtree::unsync::BBTreeMap;

use crate::Derive::Channel::Project::Event;
use crate::Derive::SkyChannel::Project::Emit;
