//! # Policy::Verify: what runs after a write
//!
//! ## Contract
//!
//! - `Struct { Command, Timeout, Comment }`: the command a writing verb runs
//!   after a write to prove the graph still resolves, its timeout in seconds,
//!   and optional prose.
//! - `MUST` treat an empty `Command` as verification disabled (mechanism:
//!   documented field value; the writing verb checks it).
//!
//! ## Limits
//!
//! - Does not run the command or enforce `Timeout`; the writing verb honours
//!   them.
//! - Does not compile or build the graph; the command is a resolution only.
//! - Does not require the command to resolve the graph; the caller chooses it.

/// What runs after a write and how long it may take.
#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[schemars(rename = "Verify")]
#[serde(rename_all = "camelCase")]
pub struct PolicyVerify {
	/// The command a writing verb runs, or empty to disable verification.
	#[serde(default)]
	pub Command: String,

	/// How many seconds the command may run before it is abandoned.
	#[serde(default)]
	pub Timeout: u64,

	/// The prose the file carries for a human reader.
	#[serde(default)]
	pub Comment: Option<String>,
}

use serde::{Deserialize, Serialize};
