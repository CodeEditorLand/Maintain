//! # Derivation::TestBuild::Certificate_Relative: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Certificate_Relative` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Build-only canonical certificate emitted by this domain, relative to the
/// Land root. Never checked in.
pub const Const: &str =
	Common::Profile::Layout::TestOutput::TestBuildCertificateFile::Const;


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
