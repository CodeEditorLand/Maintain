//! # Derivation::TestBuild::Required_Harness: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::REQUIRED_HARNESS` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Assets the real-Mocha harness requires in `<out>/vs/land-test/`.
pub const Const: &[&str] = &[
	"harness.html",
	"runner.js",
	"bridge.js",
	"assert.js",
	"vendor/mocha.js",
	"vendor/mocha.css",
	"vendor/sinon-esm.js",
	"vendor/sinon-test-es.js",
	"vendor/xterm.mjs",
	"vendor/iconv-lite-umd.js",
	"vendor/jschardet.min.js",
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
