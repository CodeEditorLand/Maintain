//! # CodegenSync::Sync::Registry::Channel::Constants::Startup: the startup channel variants
//!
//! ## Contract
//!
//! - `Const`: the Rust variant names the Preload startup closure consumes
//!   synchronously; the compact projection emits only these rows beside the
//!   route-prefix list, and every name must resolve in the derived channel
//!   table.
//!
//! ## Limits
//!
//! - A variant added here is emitted by variant spelling (after the declared
//!   alias); the generator refuses a name absent from the derived table.

/// The Rust variant names the Preload startup closure consumes synchronously.
pub const Const:&[&str] = &[
	"WindowGetZoom",

	"WindowSetZoom",

	"CocoonExtensionHostMessage",

	"CocoonExtensionHostReply",
];
