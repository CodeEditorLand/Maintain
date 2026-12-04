//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Error.rs
//=============================================================================//
// Module: Error
//
// Brief Description: The one error type every maintenance verb returns.
//
// WHY THIS EXISTS:
// ================
//
// A verb fails for a small number of reasons a caller wants to tell apart:
// the policy is wrong, a manifest cannot be read, a git call fails, the
// disk fails, an external program cannot start, or Land refuses the
// request outright. One enum keeps that list closed, so a new verb adds no
// error type and a caller matches instead of parsing a message.
//
// WHAT IT REFUSES:
// ================
//
// - Panics as control flow: a failure is a value, never a process abort.
// - Unclassified strings: every variant names the layer that failed.
// - Swallowing: `Io` carries the operating system error rather than its
//   rendering, so a caller can still inspect the cause.
//=============================================================================//

use std::io;

use thiserror::Error as ThisError;

/// Every way a maintenance verb can fail.
#[derive(Debug, ThisError)]
pub enum Error {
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
	Io(#[from] io::Error),

	/// An external program could not be started.
	#[error("command: {0}")]
	Command(String),

	/// Land refuses to act on what it found.
	#[error("refused: {0}")]
	Refused(String),
}

/// The result every maintenance verb returns.
pub type Result<T> = std::result::Result<T, Error>;
