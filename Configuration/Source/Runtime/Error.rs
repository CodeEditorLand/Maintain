//! # Runtime::Error: the one error type every verb returns
//!
//! ## What this is
//!
//! A closed enum of the ways a maintenance verb fails: the policy, a
//! manifest, a git call, the disk, an external program that will not start,
//! and a refusal.
//!
//! ## Why it exists
//!
//! One enum keeps the list closed, so a new verb adds no error type and a
//! caller matches instead of parsing a message. `IO` carries the operating
//! system error rather than its rendering, so the cause stays inspectable.
//!
//! ## What it refuses
//!
//! - Panics as control flow: a failure is a value, never a process abort.
//! - Unclassified strings: every variant names the layer that failed.
//! - Swallowing: a cause is kept, not rendered and dropped.

use std::io;

use thiserror::Error;

/// Every way a maintenance verb can fail.
#[derive(Debug, Error)]
pub enum Enum {
	/// The policy file is missing, unreadable or contradicts the schema.
	#[error("policy: {0}")]
	Policy(String),

	/// A manifest could not be read or parsed.
	#[error("manifest: {0}")]
	Manifest(String),

	/// A git operation failed.
	#[error("git: {0}")]
	Git(String),

	/// The file system refused an operation.
	#[error("io: {0}")]
	IO(#[from] io::Error),

	/// An external program could not be started.
	#[error("command: {0}")]
	Command(String),

	/// Land refuses to act on what it found.
	#[error("refused: {0}")]
	Refused(String),

	/// The knowledge database refused an operation.
	#[error("knowledge: {0}")]
	Knowledge(String),
}

pub mod Result {

	//! # Runtime::Error::Result: the alias every fallible verb returns
	//!
	//! ## What this is
	//!
	//! `Type<T>` is `std::result::Result<T, Runtime::Error::Enum>`.
	//!
	//! ## Why it exists
	//!
	//! A verb's signature then names one error type and one spelling, so a
	//! caller reads `Type<()>` and knows which failure it will match.
	//!
	//! ## What it refuses
	//!
	//! - A second error parameter: the enum is fixed by the path.
	//! - `anyhow`: the enum is the contract.

	/// The result every maintenance verb returns.
	pub type Type<T> = std::result::Result<T, super::Enum>;
}
