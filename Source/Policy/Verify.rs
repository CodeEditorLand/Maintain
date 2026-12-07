//! # Policy::Verify: what runs after a write
//!
//! ## What this is
//!
//! The command a writing verb runs to prove the graph still resolves, and
//! how long it may run.
//!
//! ## Why it exists
//!
//! A write that leaves the graph unsolvable is worse than no write, and the
//! cheap proof of a solvable graph is a resolution without a build. Naming
//! the command and its deadline once means every writing verb verifies the
//! same way.
//!
//! ## What it refuses
//!
//! - A build: the command resolves the graph, it does not compile it.
//! - An unbounded run: `Timeout` is a value the verb must honour.
//! - A silent skip: an empty command disables verification and says so.

use serde::{Deserialize, Serialize};

/// What runs after a write and how long it may take.
#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[schemars(rename = "Verify")]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The command a writing verb runs, or empty to disable verification.
	#[serde(default)]
	pub Command:String,

	/// How many seconds the command may run before it is abandoned.
	#[serde(default)]
	pub Timeout:u64,

	/// The prose the file carries for a human reader.
	#[serde(default)]
	pub Comment:Option<String>,
}
