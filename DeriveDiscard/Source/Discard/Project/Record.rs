//! # DeriveDiscard::Discard::Project::Record: one intentional null acknowledgement
//!
//! ## Contract
//!
//! - `Struct`: one `Discard::Ack::Fn(Reason::Struct::New("..."))` call site,
//!   the literal reason text and the repository-relative file it was written
//!   in.
//! - `MUST` carry the file locator so a row can be traced to its call site
//!   (mechanism: `File` field).
//!
//! ## Limits
//!
//! - Does not prove the handler returns `null` at runtime; the row records the
//!   syntactic acknowledgement call site only.

/// One intentional null acknowledgement call site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The reason literal text passed to `Reason::New`.
	pub Reason:String,

	/// The source file path relative to the Land root.
	pub File:String,
}

use serde::{Deserialize, Serialize};
