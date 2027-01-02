//! # Derivation::Catalog::Behavior::Provenance::RestFacts: behavior adapter for `Maintain.RestFacts`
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
		ID: "Maintain.RestFacts",

		Domain_ID: || {
			<crate::Derivation::RestFacts::Domain as Hosted::Derivation::Domain>::ID
		},

		Version: || {
			<crate::Derivation::RestFacts::Domain as Hosted::Derivation::Domain>::VERSION
		},

		Run: crate::Derivation::Catalog::Run::Provenance::RestFacts::Fn,

		Emit: |Machine, Root| {
			crate::Derivation::Catalog::Emit_Domain::Fn::<crate::Derivation::RestFacts::Domain>(
				Root,
				Machine,
				&crate::Derivation::RestFacts::Input {
					Root: Root.to_path_buf(),
				},
			)
		},

		Check: |Machine, Root| {
			crate::Derivation::Catalog::Check_Domain::Fn::<crate::Derivation::RestFacts::Domain>(
				Root,
				Machine,
				&crate::Derivation::RestFacts::Input {
					Root: Root.to_path_buf(),
				},
			)
		},
	}
}
