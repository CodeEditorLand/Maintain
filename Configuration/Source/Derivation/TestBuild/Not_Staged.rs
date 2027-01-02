//! # Derivation::TestBuild::Not_Staged: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::NOT_STAGED` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Harness directory entries that are never staged into a package.
pub const Const: &[&str] = &["README.md", "selftest.mjs"];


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
