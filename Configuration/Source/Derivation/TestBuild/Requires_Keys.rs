//! # Derivation::TestBuild::Requires_Keys: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::REQUIRES_KEYS` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Allowed `requires` keys, mirrored from `REQUIRES_KEYS` in
/// `Script/Test/lib/applicability.mjs`.
pub const Const: &[&str] =
	&["brandProfile", "variant", "capabilities", "fixture"];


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
