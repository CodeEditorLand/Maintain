//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Policy/Verify.rs
//=============================================================================//
// Module: Verify
//
// Brief Description: What runs after a write and how long it may take.
//
// WHY THIS EXISTS:
// ================
//
// A write that leaves the graph unsolvable is worse than no write, and the
// cheap proof of a solvable graph is a resolution without a build. This
// type names that command and its deadline once, so every verb that
// writes verifies the same way and a verb cannot invent a stronger or
// weaker check.
//
// WHAT IT REFUSES:
// ================
//
// - A build: the command resolves the graph, it does not compile it.
// - An unbounded run: `Timeout` is a value the verb must honour.
// - A silent skip: an empty command disables verification and says so.
//=============================================================================//

use serde::{Deserialize, Serialize};

/// What runs after a write and how long it may take.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Verify {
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
