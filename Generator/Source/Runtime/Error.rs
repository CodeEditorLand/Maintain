//! # Runtime::Error: the one error type every verb returns
//!
//! ## Contract
//!
//! - `RuntimeErrorEnum`: closed set of failure variants `Policy`, `Manifest`,
//!   `Git`, `IO`, `Command`, `Refused` and `Knowledge`, each rendered with its
//!   layer prefix by `thiserror`.
//! - `Result::ErrorResultType<T>`: alias for `std::result::Result<T, Enum>`.
//! - `MUST` keep the list closed: a failure is returned as
//!   `Result::ErrorResultType<T>` and matched by variant, never parsed from a
//!   message (mechanism: `RuntimeErrorEnum` and `Result::ErrorResultType`).
//! - `MUST` name the layer that failed: every variant is classified, not an
//!   unclassified string (mechanism: the enum's variants).
//! - Refuses a second error parameter: the enum is fixed by the path
//!   (mechanism: `Result::ErrorResultType`).
//!
//! ## Limits
//!
//! - Only `IO` retains a typed cause (`io::Error`); the remaining variants
//!   carry a rendered `String`.
//! - Does not classify, retry or render a failure; callers match on the
//!   variant.
//!
//! Because: one enum keeps the list closed, so a new verb adds no error type
//! and a caller matches instead of parsing a message.

/// Every way a maintenance verb can fail.
#[derive(Debug, Error)]
pub enum RuntimeErrorEnum {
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

	/// An external program could not be started, waited on or finished before
	/// its deadline.
	#[error("command: {0}")]
	Command(String),

	/// Land refuses to act on what it found, or a pool invariant failed.
	#[error("refused: {0}")]
	Refused(String),

	/// The knowledge database refused an operation.
	#[error("knowledge: {0}")]
	Knowledge(String),
}

pub mod Result {
	//! # Runtime::Error::Result: the alias every fallible verb returns
	//!
	//! ## Contract
	//!
	//! - `Type<T>`: alias for `std::result::Result<T,
	//!   Runtime::Error::RuntimeErrorEnum>`.
	//!
	//! ## Limits
	//!
	//! - Nothing at this level: type alias; `Runtime::Error::RuntimeErrorEnum`
	//!   owns every failure variant.

	/// The result every maintenance verb returns.
	pub type ErrorResultType<T> =
		std::result::Result<T, super::RuntimeErrorEnum>;
}

use std::io;

use thiserror::Error;
