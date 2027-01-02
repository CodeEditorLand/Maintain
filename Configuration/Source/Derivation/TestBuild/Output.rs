//! # Derivation::TestBuild::Output: typed output of the test-build contract derivation (struct + Ok method)
//!
//! ## Contract
//!
//! - `Struct`: the former `TestBuild::Output` struct and `impl Output` verbatim.
//!
//! ## Limits
//!
//! - Data/method leaf only.

/// Typed in-memory output: the contract counts this domain validated.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Harness files Rest stages into `<out>/vs/land-test/`.
	pub Harness_Files: usize,

	/// Staged harness files under `vendor/`.
	pub Harness_Vendor_Files: usize,

	/// Test-only root devDependencies that match their exact pin.
	pub Test_Dev_Dependencies: usize,

	/// Root test runner scripts that match their exact command.
	pub Test_Scripts: usize,

	/// Declared applicability rules.
	pub Applicability_Rules: usize,

	/// Declared exact applicability titles across all rules.
	pub Applicability_Titles: usize,

	/// Declared element-local test programs across Rest, Mountain and Cocoon.
	pub Test_Programs: usize,

	/// Deterministic contract problems; empty means every check holds.
	pub Problems: Vec<String>,
}

impl Struct {
	/// Whether the authored test-build contract is consistent.
	pub fn Ok(&self) -> bool { self.Problems.is_empty() }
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
