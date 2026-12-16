//! # Script::Action: the closed set of `Profile` operations
//!
//! ## What this is
//!
//! The five actions the `Profile` script accepts: list every profile, show
//! one, validate one, list the workbenches and list the features.
//!
//! ## Why it exists
//!
//! The `Profile` script is the one script in this family that takes a
//! second word. Naming the five as variants means the parser accepts
//! exactly those words and the dispatcher matches them exhaustively
//! instead of comparing strings, so a new action is one variant and one
//! match arm the compiler insists on.
//!
//! ## What it refuses
//!
//! - A catch-all: there is no `Other`, so an unknown word is a parse error.
//! - A second vocabulary: the dispatcher matches this enum, so the set is
//!   stated once.
//! - A lowercase command value: every variant states its `#[value(name)]`, so
//!   the command surface is PascalCase like the rest of `Maintain`.
//! - Behaviour: an action names what to print, never how.

use clap::ValueEnum;

/// One operation the `Profile` script runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Enum {
	/// List every build profile.
	#[value(name = "List")]
	List,

	/// Show one build profile.
	#[value(name = "Show")]
	Show,

	/// Validate one build profile.
	#[value(name = "Validate")]
	Validate,

	/// List every workbench.
	#[value(name = "Workbenches")]
	Workbenches,

	/// List every feature.
	#[value(name = "Features")]
	Features,
}
