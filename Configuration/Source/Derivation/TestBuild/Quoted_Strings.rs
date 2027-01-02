//! # Derivation::TestBuild::Quoted_Strings: one helper leaf of the test-build contract
//!
//! ## Contract
//!
//! - `Fn`: the former `TestBuild::Quoted_Strings` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Derivation::TestBuild` router; contract behavior is unchanged.

/// Collect every double-quoted string in `Text`, honouring backslash escapes.
pub(super) fn Fn(Text: &str) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	let mut Chars = Text.chars();

	let mut In_String = false;

	let mut Current = String::new();

	while let Some(Each) = Chars.next() {
		if In_String {
			if Each == '"' {
				Out.push(std::mem::take(&mut Current));

				In_String = false;
			} else if Each == '\\' {
				if let Some(Next) = Chars.next() {
					Current.push(Next);
				}
			} else {
				Current.push(Each);
			}
		} else if Each == '"' {
			In_String = true;
		}
	}

	Out
}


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
