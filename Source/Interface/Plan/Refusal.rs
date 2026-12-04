//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Plan/Refusal.rs
//=============================================================================//
// Module: Refusal
//
// Brief Description: One entry the pass saw and did not touch.
//
// WHY THIS EXISTS:
// ================
//
// A refusal answers the question an update run is tempted to hide: which
// declarations did it see and leave alone. A vendored fork, a crate the
// policy rejects and a manifest that will not parse all look the same from
// the outside - nothing changed - and the difference between them is the
// whole report. Recording the file, the name and the reason means a run
// cannot say "nothing changed" when what it means is "I skipped four
// things and did not mention them".
//
// WHAT IT REFUSES:
// ================
//
// - Silence: a refusal without a reason is not a refusal, it is a bug.
// - A verdict: the entry is named, not judged; the reason says which rule
//   refused it and never argues with the policy.
// - A repair: a refusal is reported, never acted on.
//=============================================================================//

use std::path::PathBuf;

/// One entry the pass saw and did not touch, with the reason.
#[derive(Debug, Clone)]
pub struct Refusal {
	/// The manifest the entry sits in.
	pub File:PathBuf,

	/// The dependency name, or `*` when the whole file is refused.
	pub Name:String,

	/// Which rule refused the entry, and what it would need to allow it.
	pub Reason:String,
}
