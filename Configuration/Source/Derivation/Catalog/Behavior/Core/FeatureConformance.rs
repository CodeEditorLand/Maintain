//! # Derivation::Catalog::Behavior::Core::FeatureConformance: behavior adapter for `Maintain.FeatureConformance`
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
		ID: "Maintain.FeatureConformance",

		Domain_ID: || {
			<crate::FeatureConformance::Derive::Domain as Hosted::Derivation::Domain>::ID
		},

		Version: || {
			<crate::FeatureConformance::Derive::Domain as Hosted::Derivation::Domain>::VERSION
		},

		Run: crate::Derivation::Catalog::Run::Core::FeatureConformance::Fn,

		Emit: |Machine, Root| {
			crate::Derivation::Catalog::Emit_Domain::Fn::<crate::FeatureConformance::Derive::Domain>(
				Root,
				Machine,
				&crate::FeatureConformance::Derive::Input::New(Root),
			)
		},

		Check: |Machine, Root| {
			crate::Derivation::Catalog::Check_Domain::Fn::<crate::FeatureConformance::Derive::Domain>(
				Root,
				Machine,
				&crate::FeatureConformance::Derive::Input::New(Root),
			)
		},
	}
}
