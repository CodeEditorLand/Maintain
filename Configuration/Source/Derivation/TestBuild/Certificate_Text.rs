//! # Derivation::TestBuild::Certificate_Text: one public test-build contract leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `TestBuild::Certificate_Text` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Derivation::TestBuild` router; contract behavior is unchanged.

/// Render the canonical `Land.Certificate/1` certificate for `Output` without
/// writing it.
///
/// # Errors
///
/// Returns a message when the input fingerprint or serialization fails.
pub fn Fn(
	Root: &Path,

	Output: &Output,
) -> Result<String, String> {
	let Input = Input { Root: Root.to_path_buf() };

	let Key = Machine::New()
		.Key_Of::<Domain>(&Input)
		.map_err(|Why| format!("test-build contract certificate key: {Why}"))?;

	let mut Certificate =
		Hosted::Provenance::Emit::Draft(&Provenance_Generator(), &Key, &[]);

	Stamp(Root, Output, &mut Certificate);

	Hosted::Provenance::Emit::JSON(&Certificate)
		.map_err(|Why| format!("test-build contract certificate: {Why}"))
}


use super::Provenance_Generator::Fn as Provenance_Generator;
use super::Stamp::Fn as Stamp;
use super::Input::Struct as Input;
use super::Output::Struct as Output;
use super::Domain::Struct as Domain;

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
