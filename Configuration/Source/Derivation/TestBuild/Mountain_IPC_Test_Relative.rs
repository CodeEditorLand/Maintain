//! # Derivation::TestBuild::Mountain_IPC_Test_Relative: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Mountain_IPC_Test_Relative` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Mountain-owned opt-in runtime IPC transport test.
pub const Const: &str =
	"Element/Mountain/Test/App/TauriIPCTransport.test.mjs";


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
