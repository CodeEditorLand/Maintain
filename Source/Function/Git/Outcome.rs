//=============================================================================//
// File Path: Element/Maintain/Source/Function/Git/Outcome.rs
//=============================================================================//
// Module: Outcome
//
// Brief Description: Turn a seam result into the one line a verb prints.
//
// WHY THIS EXISTS:
// ================
//
// Three of the repository operations reach the command seam because libgit2
// cannot express them, and every one of them has the same question to answer
// afterwards: did the program succeed, and if not, what did it say. Answering
// it once means a non-zero exit reads the same way whichever verb produced
// it, and a new placeholder cannot invent a second wording.
//
// WHAT IT REFUSES:
// ================
//
// - An error for a non-zero exit: a submodule mid-fetch is a fact to report,
//   not a reason to abandon the rest of the tree.
// - A whole stream: only the first line of standard error is quoted, so a
//   verbose program cannot bury the report it is part of.
// - A verdict without a name: the caller says what ran, so the line says
//   which operation failed.
//=============================================================================//

use crate::Interface::Command::Output;

/// Render one seam result as the line a repository verb prints.
pub fn Fn(What:&str, Done:&Output) -> String {
	if Done.Code == 0 {
		return format!("{} ok", What);
	}

	let First = Done.Stderr.lines().next().unwrap_or("").trim();

	if First.is_empty() {
		return format!("{} failed ({})", What, Done.Code);
	}

	format!("{} failed ({}) {}", What, Done.Code, First)
}
