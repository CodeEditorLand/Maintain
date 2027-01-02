//! # Derivation::TestBuild::Test_Dev_Dependencies: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::TEST_DEV_DEPENDENCIES` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Test-only root `devDependencies` pins (exact versions).
pub const Const: &[(&str, &str)] = &[
	("mocha", "10.8.2"),
	("sinon", "12.0.1"),
	("sinon-test", "4.0.0"),
	("@xterm/xterm", "6.1.0-beta.340"),
	("@vscode/iconv-lite-umd", "0.7.1"),
	("jschardet", "3.1.4"),
	("asar", "3.0.3"),
	("@vscode/diff", "0.0.2-184"),
	("@anthropic-ai/claude-agent-sdk", "0.3.341"),
];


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
