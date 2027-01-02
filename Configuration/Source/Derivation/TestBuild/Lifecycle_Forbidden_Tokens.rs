//! # Derivation::TestBuild::Lifecycle_Forbidden_Tokens: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::LIFECYCLE_FORBIDDEN_TOKENS` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Tokens that must never appear in a package lifecycle hook command: they
/// would run test entry points or enable test staging automatically.
pub const Const: &[&str] = &[
	"Script/Test",
	"Element/Rest/Test/Upstream",
	"Element/Mountain/Test",
	"LandTestMode",
	"TestStage",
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
