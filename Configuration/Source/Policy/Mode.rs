//! # Policy::Mode: which authority wins when the sources disagree
//!
//! ## Contract
//!
//! - `Enum`: the three answers: `Defined` (the manifests), `Outdated` (the
//!   committed tree) and `Latest` (the registry).
//! - `MUST` round-trip one spelling per surface: `Policy.json` keeps `defined`,
//!   `outdated` and `latest` (serde `lowercase`), the CLI spells `Defined`,
//!   `Outdated` and `Latest` (`#[value(name = ...)]`), and `Display` writes the
//!   file spelling.
//! - Refuses an unknown mode: serde and clap reject a value outside the three
//!   (mechanism: `Result` from deserialization and clap's parser).
//!
//! ## Limits
//!
//! - Does not decide a version itself: the variant only names the authority;
//!   `Update::Plan::Build` applies the choice.
//!
//! Because: every update answers this question first, and a closed enum
//! stops a verb from inventing a fourth mode or comparing strings.

use clap::ValueEnum;
use serde::{Deserialize, Serialize};

/// Which authority decides a version: the manifests, the committed tree or
/// the registry.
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
	/// The manifests win; the pass refreshes the lock file within the
	/// declared ranges and rewrites nothing.
	#[value(name = "Defined")]
	Defined,

	/// The committed tree wins; nothing is updated and an install is frozen.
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
