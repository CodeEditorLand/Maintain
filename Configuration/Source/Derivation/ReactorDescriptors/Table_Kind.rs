//! # Derivation::ReactorDescriptors::Table_Kind: which authored descriptor table is being derived
//!
//! ## Contract
//!
//! - `Enum`: the former private `Table_Kind` enum verbatim.
//!
//! ## Limits
//!
//! - Internal discriminator only.

/// Which authored descriptor table is being derived.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Enum {
	File,

	Domain,
}


use super::Domain::Struct as Domain;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Hosted::Derivation::{
	Certificate,
	Context,
	Domain as Derivation_Domain,
	Error,
	Fingerprint,
	Severity,
};
