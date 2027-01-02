//! # Derivation::TestBuild::Applicability_Classes: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::APPLICABILITY_CLASSES` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Allowed applicability rule classes, mirrored from
/// `APPLICABILITY_CLASSES` in `Script/Test/lib/applicability.mjs`.
pub const Const: &[&str] = &[
	"intentional-variant",
	"intentional-branding",
	"environment-prerequisite",
	"known-upstream-defect",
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
