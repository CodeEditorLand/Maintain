//! # FeatureCore::Render::Certificate_JSON: one public FeatureCore projection renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Certificate_JSON` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// The canonical `Land.Certificate/1` certificate artifact for one derived
/// core.
///
/// # Errors
///
/// Returns a message when the input key cannot be computed or the certificate
/// cannot be serialised.
pub fn Fn(Root: &Path, Core: &Core) -> Result<String, String> {
	let Input = super::Derive::Input::New(Root);

	let Key = Hosted::Derivation::Machine::New()
		.Key_Of::<super::Derive::Domain>(&Input)
		.map_err(|Why| format!("feature core certificate key: {Why}"))?;

	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Maintain FeatureCore",
		Contract::Version,
		Contract::DomainID,
		"cargo run -q -p Maintain -- FeatureCore",
	);

	let mut Certificate =
		Hosted::Provenance::Emit::Draft(&Generator, &Key, &[]);

	Stamp(&Input, Core, &mut Certificate);

	Hosted::Provenance::Emit::JSON(&Certificate)
		.map_err(|Cause| format!("feature core certificate: {Cause}"))
}


use super::Stamp::Fn as Stamp;

use std::fmt::Write as _;
use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::FeatureCore::Model::{
	Core,
	FeatureDef,
	FeatureRow,
	FeatureSnapshot,
	Policy,
};

use super::super::{Contract, Resolve};
