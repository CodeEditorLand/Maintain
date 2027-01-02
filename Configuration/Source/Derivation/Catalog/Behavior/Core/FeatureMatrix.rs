//! # Derivation::Catalog::Behavior::Core::FeatureMatrix: behavior adapter for `Maintain::FeatureMatrix`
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
		ID: "Maintain::FeatureMatrix",

		Domain_ID: || {
			<crate::FeatureMatrix::Derive::Domain as Hosted::Derivation::Domain>::ID
		},

		Version: || {
			<crate::FeatureMatrix::Derive::Domain as Hosted::Derivation::Domain>::VERSION
		},

		Run: crate::Derivation::Catalog::Run::Core::FeatureMatrix::Fn,

		Emit: |Machine, Root| {
			crate::Derivation::Catalog::Emit_Domain::Fn::<crate::FeatureMatrix::Derive::Domain>(
				Root,
				Machine,
				&crate::FeatureMatrix::Derive::Input::New(Root),
			)
		},

		Check: |Machine, Root| {
			crate::Derivation::Catalog::Check_Domain::Fn::<crate::FeatureMatrix::Derive::Domain>(
				Root,
				Machine,
				&crate::FeatureMatrix::Derive::Input::New(Root),
			)
		},
	}
}
