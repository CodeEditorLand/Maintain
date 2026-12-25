//! # Derive::Provider::Source: the single source of truth for the Wind ↔ Mountain IPC channel registry.
//!
//! ## Contract
//!
//! - `Const`: the path
//!   `Element/Common/Configuration/Source/Workbench/IPC/Channel.rs` of the one
//!   channel registry the provider rows are derived from.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Provider`; the parent module owns the shared
//!   contract.

/// The single source of truth for the Wind ↔ Mountain IPC channel registry.
pub(crate) const Const:&str =
	"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs";
