//! # Repository::Run::State: the word a report uses for a submodule
//!
//! ## What this is
//!
//! The one lowercase word each submodule prints: `initialised` when its
//! repository is on disk, `declared` when only `.gitmodules` names it.
//!
//! ## Why it exists
//!
//! The distinction is the reason `Submodules` carries a boolean at all;
//! naming it once keeps the status block and any later reader saying the
//! same word.
//!
//! ## What it refuses
//!
//! - A third state: a submodule is either initialised or declared.
//!
//! Implementation detail: `Fn` is the only function here.

/// The word a report uses for a submodule's presence on disk.
pub fn Fn(Initialised:bool) -> &'static str {
	match Initialised {
		true => "initialised",

		false => "declared",
	}
}
