//! # CodegenSync::Sync::Registry::Channel::Constants::Source: the channel registry source path
//!
//! ## Contract
//!
//! - `Const`: the single source of truth for the Wind ↔ Mountain IPC channel
//!   registry.

/// The single source of truth for the Wind ↔ Mountain IPC channel registry.
pub const Const: &str =
	::DeriveImplementation::Implementation::Path::Common::Channel::Const;
