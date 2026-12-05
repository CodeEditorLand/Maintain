//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Script/Action.rs
//=============================================================================//
// Module: Action
//
// Brief Description: The closed set of `profile` operations.
//
// WHY THIS EXISTS:
// ================
//
// `Profile.sh` is the one script in this family that takes a second word:
// it lists the profiles, shows one, validates one, and lists the
// workbenches and the features. Naming the five as variants means the
// parser accepts exactly the words the script handled, and the dispatcher
// matches them exhaustively instead of comparing strings.
//
// WHAT IT REFUSES:
// ================
//
// - A catch-all: there is no `Other`, so an unknown word is a parse error.
// - A second vocabulary: the dispatcher matches this enum, so a new action
//   is one variant and one arm.
// - Behaviour: an action names what to print, never how.
//=============================================================================//

use clap::ValueEnum;

/// One operation the `profile` script runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Action {
	/// List every build profile.
	List,

	/// Show one build profile.
	Show,

	/// Validate one build profile.
	Validate,

	/// List every workbench.
	Workbenches,

	/// List every feature.
	Features,
}
