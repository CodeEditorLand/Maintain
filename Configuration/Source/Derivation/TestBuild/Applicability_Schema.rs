//! # Derivation::TestBuild::Applicability_Schema: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Applicability_Schema` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Applicability overlay schema id shared with
/// `Script/Test/lib/applicability.mjs`.
pub const Const: &str = "land.test.applicability.v1";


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
