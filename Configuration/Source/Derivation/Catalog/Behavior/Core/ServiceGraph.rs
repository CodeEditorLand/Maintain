//! # Derivation::Catalog::Behavior::Core::ServiceGraph: behavior adapter for `Maintain.ServiceGraph`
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
		ID: "Maintain.ServiceGraph",

		Domain_ID: || {
			<crate::Derivation::ServiceGraph::Domain as Hosted::Derivation::Domain>::ID
		},

		Version: || {
			<crate::Derivation::ServiceGraph::Domain as Hosted::Derivation::Domain>::VERSION
		},

		Run: crate::Derivation::Catalog::Run::Core::ServiceGraph::Fn,

		Emit: |Machine, Root| {
			crate::Derivation::Catalog::Emit_Domain::Fn::<crate::Derivation::ServiceGraph::Domain>(
				Root,

				Machine,

				&::ServiceGraph::Derive::Input {
					Root:Root.to_path_buf(),

					Options: ::ServiceGraph::Options::ServiceGraphOptionsRow::default(),
				},
			)
		},

		Check: |Machine, Root| {
			crate::Derivation::Catalog::Check_Domain::Fn::<crate::Derivation::ServiceGraph::Domain>(
				Root,

				Machine,

				&::ServiceGraph::Derive::Input {
					Root:Root.to_path_buf(),

					Options: ::ServiceGraph::Options::ServiceGraphOptionsRow::default(),
				},
			)
		},
	}
}
