//! # Derivation::TestBuild::Problems_Without: one helper leaf of the test-build contract
//!
//! ## Contract
//!
//! - `Fn`: the former `TestBuild::Problems_Without` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Derivation::TestBuild` router; contract behavior is unchanged.

pub(super) fn Fn(Output: &Output, Prefixes: &[&str]) -> bool {
	Output.Problems.iter().all(|Problem| {
		!Prefixes.iter().any(|Prefix| Problem.starts_with(*Prefix))
	})
}


use super::Output::Struct as Output;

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
