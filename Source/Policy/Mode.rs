//! # Policy::Mode: which authority wins when the sources disagree
//!
//! ## What this is
//!
//! A closed enum of the three answers: the manifests, the policy, or the
//! registry.
//!
//! ## Why it exists
//!
//! Every update in Land answers that question first. Naming the answers
//! means a verb cannot invent a fourth and cannot compare strings to find
//! out which pass it is in.
//!
//! ## What it refuses
//!
//! - An unknown mode: serde and the parser both reject it, so a typo is a
//!   policy error rather than a silent fallback to the default pass.
//! - A free-form string: the file spelling is carried by serde and the command
//!   spelling by the explicit value names.
//! - A lowercase command value: `Policy.json` keeps `defined`, `outdated` and
//!   `latest`, while the CLI spells `Defined`, `Outdated` and `Latest`.

use clap::ValueEnum;
use serde::{Deserialize, Serialize};

/// Which authority wins when the manifests and the policy disagree.
#[derive(
	Debug,
	Clone,
	Copy,
	PartialEq,
	Eq,
	Deserialize,
	Serialize,
	schemars::JsonSchema,
	ValueEnum,
)]
#[schemars(rename = "Mode")]
#[serde(rename_all = "lowercase")]
pub enum Enum {
	/// The manifests win; the pass only refreshes what they already allow.
	#[value(name = "Defined")]
	Defined,

	/// The policy wins where it names a version, the manifests elsewhere.
	#[value(name = "Outdated")]
	Outdated,

	/// The registry wins; every dependency moves to its latest version.
	#[value(name = "Latest")]
	Latest,
}

impl std::fmt::Display for Enum {
	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let Text = match self {
			Enum::Defined => "defined",

			Enum::Outdated => "outdated",

			Enum::Latest => "latest",
		};

		Formatter.write_str(Text)
	}
}
