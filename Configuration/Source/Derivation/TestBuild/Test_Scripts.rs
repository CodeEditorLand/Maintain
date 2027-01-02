//! # Derivation::TestBuild::Test_Scripts: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::TEST_SCRIPTS` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Root package scripts that expose the runners explicitly (never automatic).
pub const Const: &[(&str, &str)] = &[
	(
		"Test:Build:Upstream",
		"pwsh -NoProfile -File Element/Rest/Test/Upstream/Build.ps1",
	),
	("Test:Cocoon", "pnpm --filter @codeeditorland/cocoon test"),
	("Test:Mountain", "pwsh -NoProfile -File Element/Mountain/Test/Run.ps1"),
	("Test:Mountain:App", "node Element/Mountain/Test/App/FunctionalSmoke.mjs"),
	(
		"Test:Mountain:IPC",
		"node --test Element/Mountain/Test/App/TauriIPCTransport.test.mjs",
	),
	(
		"Test:Oracle:Electron",
		"node Element/Rest/Test/Upstream/ElectronOracle.mjs",
	),
	("Test:Upstream", "node Element/Rest/Test/Upstream/Run.mjs"),
	(
		"Test:Upstream:Browser",
		"node Element/Rest/Test/Upstream/Run.mjs --lane browser",
	),
	(
		"Test:Upstream:Node",
		"node Element/Rest/Test/Upstream/Run.mjs --lane node",
	),
	("Test:Upstream:Self", "node --test Script/Test/test"),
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
