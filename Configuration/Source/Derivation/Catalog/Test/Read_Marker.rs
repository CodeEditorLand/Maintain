//! # Derivation::Catalog::Test::Read_Marker: read the stage marker for a derivation input
//!
//! ## Contract
//!
//! - `Fn<D>(Root, Input) -> Hosted::Stage::Cache::Marker`: derives the input on a fresh machine, builds its identity and reads the marker or panics.
//!
//! ## Limits
//!
//! - Test-only helper.

pub(super) fn Fn<D: Derivation_Domain>(
	Root: &Path,

	Input: &D::Input,
) -> Hosted::Stage::Cache::Marker {
	let Machine = Machine::New();

	let Derived = Machine.Derive::<D>(Input).expect("derive for marker");

	let Identity = Identity_For::<D>(&Derived, &Machine);

	let Key = Identity.Key().expect("identity key");

	match Hosted::Stage::Cache::Manager_Of(Root)
		.Read::<Hosted::Stage::Cache::Marker>(&Key)
	{
		Hosted::Cache::Manager::Read::Hit(Marker) => Marker,

		_ => panic!("stage marker missing for {}", D::ID),
	}
}

use std::path::Path;

use Hosted::Derivation::{Domain as Derivation_Domain, Machine};

use super::Identity_For::Fn as Identity_For;
