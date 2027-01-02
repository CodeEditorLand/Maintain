//! # Derivation::Catalog::Behavior::Core::FactKeys: behavior adapter for `Maintain.FactKeys`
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
		ID: "Maintain.FactKeys",

		Domain_ID: || {
			<::DeriveFactKeys::FactKeys::Domain::Domain as Hosted::Derivation::Domain>::ID
		},

		Version: || {
			<::DeriveFactKeys::FactKeys::Domain::Domain as Hosted::Derivation::Domain>::VERSION
		},

		Run: crate::Derivation::Catalog::Run::Core::FactKeys::Fn,

		Emit: |Machine, Root| {
			crate::Derivation::Catalog::Emit_Domain::Fn::<::DeriveFactKeys::FactKeys::Domain::Domain>(
				Root,
				Machine,
				&::DeriveFactKeys::FactKeys::Domain::Input {
					Root: Root.to_path_buf(),
				},
			)
		},

		Check: |Machine, Root| {
			crate::Derivation::Catalog::Check_Domain::Fn::<::DeriveFactKeys::FactKeys::Domain::Domain>(
				Root,
				Machine,
				&::DeriveFactKeys::FactKeys::Domain::Input {
					Root: Root.to_path_buf(),
				},
			)
		},
	}
}
