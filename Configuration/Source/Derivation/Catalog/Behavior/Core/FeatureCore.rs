//! # Derivation::Catalog::Behavior::Core::FeatureCore: behavior adapter for `Maintain.FeatureCore`
//!
//! ## Contract
//!
//! - `Fn() -> Behavior::Struct`: the id/version accessors, `Run`/`Emit`/`Check` adapters and closures for this catalog row; behavior is preserved verbatim from the former inline `Behaviors` row.
//!
//! ## Limits
//!
//! - One behavior row leaf; `Behavior::List` orders every row and `Catalog::All::Fn` pairs it with its registry row.

/// One catalog behavior adapter row.
pub(crate) fn Fn() -> crate::Derivation::Catalog::Behavior::Struct::Struct {
	crate::Derivation::Catalog::Behavior::Struct::Struct {
		ID: "Maintain.FeatureCore",

		Domain_ID: || {
			<crate::FeatureCore::Derive::Domain as Hosted::Derivation::Domain>::ID
		},

		Version: || {
			<crate::FeatureCore::Derive::Domain as Hosted::Derivation::Domain>::VERSION
		},

		Run: crate::Derivation::Catalog::Run::Core::FeatureCore::Fn,

		Emit: |Machine, Root| {
			let Emitted = crate::Derivation::Catalog::Emit_Domain::Fn::<crate::FeatureCore::Derive::Domain>(
				Root,
				Machine,
				&crate::FeatureCore::Derive::Input::New(Root),
			)?;

			crate::FeatureCore::Graph::Publish(Root)
				.map_err(|Why| Error::Fn("Maintain.FeatureCore", Why))?;

			Ok(Emitted)
		},

		Check: |Machine, Root| {
			crate::Derivation::Catalog::Check_Domain::Fn::<crate::FeatureCore::Derive::Domain>(
				Root,
				Machine,
				&crate::FeatureCore::Derive::Input::New(Root),
			)
		},
	}
}

use Hosted::Derivation::Error;
