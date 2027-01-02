//! # Derivation::TestBuild::Read_Text: one helper leaf of the test-build contract
//!
//! ## Contract
//!
//! - `Fn`: the former `TestBuild::Read_Text` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Derivation::TestBuild` router; contract behavior is unchanged.

pub(super) fn Fn(
	Root: &Path,

	Relative: &str,
) -> Result<std::sync::Arc<str>, Error> {
	Hosted::Scan::File::Text(&Root.join(Relative)).map_err(|Why| {
		Error::Input(
			Domain_ID,
			format!("test-build contract input `{Relative}`: {Why}"),
		)
	})
}


use super::Domain_ID::Const as Domain_ID;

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
