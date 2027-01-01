//! # Policy::Mode: which authority wins when the sources disagree
//!
//! ## Contract
//!
//! - `PolicyModeEnum`: the three answers: `Defined` (the manifests), `Outdated`
//!   (the committed tree) and `Latest` (the registry).
//! - `MUST` round-trip one spelling per surface: serde keeps `defined`,
//!   `outdated` and `latest` (`lowercase`), the CLI spells `Defined`,
//!   `Outdated` and `Latest` (`#[value(name = ...)]`), and `Display` writes the
//!   wire spelling.
//! - Refuses an unknown mode: serde and clap reject a value outside the three
//!   (mechanism: `Result` from deserialization and clap's parser).
//!
//! ## Limits
//!
//! - Does not decide a version itself: the variant only names the authority;
//!   `Update::Planning::Plan::Run::Build::Fn` applies the choice.
//!
//! Because: every update answers this question first, and a closed enum
//! stops a verb from inventing a fourth mode or comparing strings.

pub mod Display;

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
pub enum PolicyModeEnum {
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

use clap::ValueEnum;
use serde::{Deserialize, Serialize};
