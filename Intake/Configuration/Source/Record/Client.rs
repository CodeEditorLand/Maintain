//! # Intake::Record::Client: a configured development-mode exchange client
//!
//! ## Contract
//!
//! - `Struct`: a configured development-mode exchange client; `Cargo` builds it
//!   from the environment, `Call` sends one request, `ReadRequire` reads a
//!   `Require` document and `RecordPath` names a content-addressed record.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Record`; the parent module owns the shared contract.

pub mod Call;

pub mod Cargo;

pub mod Pin;

pub mod ReadRequire;

pub mod RecordPath;

pub mod Store;

/// A configured development-mode exchange client.
pub struct Struct {

	/// The Maintain executable to spawn.
	Tool:PathBuf,

	/// The Editor root directory.
	Editor:PathBuf,

	/// The pinned upstream revision, lowercased.
	Pin:String,

	/// The knowledge store root records publish into.
	Store:PathBuf,

	/// The build identity the client is scoped to.
	pub Context:Context,
}

use std::path::PathBuf;

use crate::Record::Context::Struct as Context;
