//! # Derivation::TestBuild::Inputs: one authored test-build contract constant
//!
//! ## Contract
//!
//! - `Const`: the former `TestBuild::Inputs` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Declared inputs of the derivation.
pub const Const: &[&str] = &[
	Harness_Manifest_Relative,
	Roots_Source_Relative,
	Test_Axis_Relative,
	Package_Relative,
	Applicability_Relative,
	Harness_Dir_Relative,
	Upstream_Run_Relative,
	Upstream_Build_Relative,
	Upstream_Oracle_Relative,
	Mountain_Run_Relative,
	Mountain_IPC_Test_Relative,
	Rest_Program_Relative,
	Rest_Program_Source_Relative,
	Mountain_Program_Relative,
	Cocoon_Program_Relative,
];


use super::Harness_Manifest_Relative::Const as Harness_Manifest_Relative;
use super::Roots_Source_Relative::Const as Roots_Source_Relative;
use super::Test_Axis_Relative::Const as Test_Axis_Relative;
use super::Package_Relative::Const as Package_Relative;
use super::Applicability_Relative::Const as Applicability_Relative;
use super::Harness_Dir_Relative::Const as Harness_Dir_Relative;
use super::Upstream_Run_Relative::Const as Upstream_Run_Relative;
use super::Upstream_Build_Relative::Const as Upstream_Build_Relative;
use super::Upstream_Oracle_Relative::Const as Upstream_Oracle_Relative;
use super::Mountain_Run_Relative::Const as Mountain_Run_Relative;
use super::Mountain_IPC_Test_Relative::Const as Mountain_IPC_Test_Relative;
use super::Rest_Program_Relative::Const as Rest_Program_Relative;
use super::Rest_Program_Source_Relative::Const as Rest_Program_Source_Relative;
use super::Mountain_Program_Relative::Const as Mountain_Program_Relative;
use super::Cocoon_Program_Relative::Const as Cocoon_Program_Relative;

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
