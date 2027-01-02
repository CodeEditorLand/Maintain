//! # Derivation::TestBuild::Regen_Command: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Regen_Command` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Exact catalog command that re-emits the build-only certificate.
pub const Const: &str = "cargo run -q -p Maintain -- Derivations Emit --Only Maintain.TestBuildContract";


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
