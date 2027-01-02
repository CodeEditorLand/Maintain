//! # Derivation::TestBuild::Lifecycle_Scripts: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::LIFECYCLE_SCRIPTS` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Package lifecycle hooks that must never run upstream tests automatically.
pub const Const: &[&str] = &[
	"preinstall",
	"install",
	"postinstall",
	"prepare",
	"prepack",
	"postpack",
	"prepublish",
	"prepublishOnly",
];


use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Hosted::{
	Certificate::Invariant,
	Derivation::{
		Artifact,
		Certificate,
		Context,
		Domain as DerivationDomain,
		Error,
		Finding,
		Fingerprint,
		Machine,
		Severity,
	},
};
