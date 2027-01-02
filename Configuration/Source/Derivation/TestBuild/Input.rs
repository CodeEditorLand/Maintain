//! # Derivation::TestBuild::Input: typed input of the test-build contract derivation
//!
//! ## Contract
//!
//! - `Struct`: the former `TestBuild::Input` struct verbatim.
//!
//! ## Limits
//!
//! - Data only.

/// Typed input of the test-build contract derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Land repository root.
	pub Root: PathBuf,
}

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
