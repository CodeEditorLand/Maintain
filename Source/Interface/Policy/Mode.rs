//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Policy/Mode.rs
//=============================================================================//
// Module: Mode
//
// Brief Description: Which authority wins when the sources disagree.
//
// WHY THIS EXISTS:
// ================
//
// Every update in Land answers one question first: does the manifest, the
// policy or the registry decide the version. Naming the three answers as a
// closed enum means a verb cannot invent a fourth and cannot compare
// strings to find out which pass it is in.
//
// WHAT IT REFUSES:
// ================
//
// - An unknown mode: serde and the parser both reject it, so a typo is a
//   policy error rather than a silent fallback to the default pass.
// - A free-form string: the three spellings live in `Display` alone, and
//   the parser derives the same three from the variant names.
//=============================================================================//

use clap::ValueEnum;
use serde::{Deserialize, Serialize};

/// Which authority wins when the manifests and the policy disagree.
#[derive(
	Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, ValueEnum,
)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
	/// The manifests win; the pass only refreshes what they already allow.
	Defined,

	/// The policy wins where it names a version, the manifests elsewhere.
	Outdated,

	/// The registry wins; every dependency moves to its latest version.
	Latest,
}

impl std::fmt::Display for Mode {
	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let Text = match self {
			Mode::Defined => "defined",
			Mode::Outdated => "outdated",
			Mode::Latest => "latest",
		};

		Formatter.write_str(Text)
	}
}
