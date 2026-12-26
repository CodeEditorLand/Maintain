//! # Derive::Handler::Extract::Record::Wires: The vocabulary and channel wire strings an ARRT handler can resolve to.
//!
//! ## Contract
//!
//! - `Struct`: The vocabulary and channel wire strings an ARRT handler can
//!   resolve to.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Handler::Extract::Record`; the parent module owns the
//!   shared contract.

/// The vocabulary and channel wire strings an ARRT handler can resolve to.
///
/// Keys are the alphanumeric lower-case spelling of a
/// `Store::Foundation::Vocabulary::IPC` constant name or a `Channel::Enum`
/// variant name, so acronym runs and underscore spellings meet
/// (`LocalPTYCreateProcess` and `Local_PTY_Create_Process` both key as
/// `localptycreateprocess`). A key claimed by two different wires is dropped as
/// ambiguous.
#[derive(Debug, Default)]
pub struct Struct {

	/// Normalised name to exact wire string.
	pub(crate) Map:HashMap<String, String>,
}

#[path = "Wires/Resolve.rs"]
pub mod Resolve;

use std::collections::{HashMap, HashSet};
