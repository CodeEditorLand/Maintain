//! # Derivation::TestBuild::Check_Defaults: one helper leaf of the test-build contract
//!
//! ## Contract
//!
//! - `Fn`: the former `TestBuild::Check_Defaults` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Derivation::TestBuild` router; contract behavior is unchanged.

/// Validate Maintain/Rest default roots and the default harness directory.
pub(super) fn Fn(
	Root: &Path,

	Test_Axis: &str,

	Roots: &str,

	Problems: &mut Vec<String>,
) {
	match (
		Extract_Const_String(Test_Axis, "const DEFAULT_ROOTS"),
		Extract_Const_String(Roots, "pub const Const:&str"),
	) {
		(Some(Maintain), Some(Rest))
			if Maintain == Rest && !Maintain.is_empty() => {},

		(Some(Maintain), Some(Rest)) => {
			Problems.push(format!(
				"default-roots-drift: Maintain DEFAULT_ROOTS `{Maintain}` != Rest \
			 Roots::Const `{Rest}`"
			))
		},

		(Maintain, Rest) => {
			Problems.push(format!(
				"default-roots-unreadable: could not read Maintain DEFAULT_ROOTS \
			 (found: {}) or Rest Roots::Const (found: {})",
				Maintain.is_some(),
				Rest.is_some()
			))
		},
	}

	match Extract_Const_String(Test_Axis, "const DEFAULT_HARNESS_REL") {
		Some(Relative) => {
			if !Root
				.join("Element")
				.join(&Relative)
				.join("harness.html")
				.is_file()
			{
				Problems.push(format!(
					"default-harness-drift: Maintain DEFAULT_HARNESS_REL \
					 `{Relative}` does not resolve to \
					 Element/{Relative}/harness.html"
				));
			}
		},

		None => {
			Problems.push(String::from(
				"default-harness-unreadable: could not read Maintain \
			 DEFAULT_HARNESS_REL",
			))
		},
	}
}


use super::Extract_Const_String::Fn as Extract_Const_String;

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
