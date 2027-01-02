//! # Derivation::TestBuild::Extract_Const_String: one helper leaf of the test-build contract
//!
//! ## Contract
//!
//! - `Fn`: the former `TestBuild::Extract_Const_String` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Derivation::TestBuild` router; contract behavior is unchanged.

/// Read the first string literal after a `const NAME:&str =` anchor.
pub(super) fn Fn(Source: &str, Anchor: &str) -> Option<String> {
	let At = Source.find(Anchor)?;

	Quoted_Strings(&Source[At + Anchor.len()..]).into_iter().next()
}


use super::Quoted_Strings::Fn as Quoted_Strings;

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
