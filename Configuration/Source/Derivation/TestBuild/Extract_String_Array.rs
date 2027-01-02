//! # Derivation::TestBuild::Extract_String_Array: one helper leaf of the test-build contract
//!
//! ## Contract
//!
//! - `Fn`: the former `TestBuild::Extract_String_Array` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Derivation::TestBuild` router; contract behavior is unchanged.

/// Read the string literals of a `const ... Files ... = &[ ... ];` declaration.
pub(super) fn Fn(Source: &str, Anchor: &str) -> Option<Vec<String>> {
	let At = Source.find(Anchor)?;

	let Rest = &Source[At..];

	let After = &Rest[Rest.find('=')?..];

	let Open = After.find('[')?;

	let Close = After[Open..].find(']')?;

	Some(Quoted_Strings(&After[Open + 1..Open + Close]))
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
