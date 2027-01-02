//! # Derivation::TestBuild::Provenance_Generator: one public test-build contract leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `TestBuild::Provenance_Generator` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Derivation::TestBuild` router; contract behavior is unchanged.

/// The shared provenance identity of this generator.
pub fn Fn() -> Hosted::Provenance::Emit::Generator {
	Hosted::Provenance::Emit::Generator::New(
		Generator,
		Domain_Version,
		Domain_ID,
		Regen_Command,
	)
	.With_Policy("BuildOnly")
}


use super::Domain_ID::Const as Domain_ID;
use super::Domain_Version::Const as Domain_Version;
use super::Generator::Const as Generator;
use super::Regen_Command::Const as Regen_Command;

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
