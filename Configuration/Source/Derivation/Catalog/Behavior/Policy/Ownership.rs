//! # Derivation::Catalog::Behavior::Policy::Ownership: behavior adapter for `Maintain.Ownership`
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
		ID: "Maintain.Ownership",

		Domain_ID: || crate::Ownership::Contract::Domain_ID,

		Version: || crate::Ownership::Contract::Domain_Version,

		Run: |Machine, Root| {
			let Outcome = Machine
				.Derive::<crate::Ownership::Domain::Domain>(
					&crate::Ownership::Domain::Input {
						Root: Root.to_path_buf(),
					},
				)?;

			Ok(Outcome.Certificate)
		},

		Emit: |Machine, Root| {
			crate::Derivation::Catalog::Emit_Domain::Fn::<crate::Ownership::Domain::Domain>(
				Root,
				Machine,
				&crate::Ownership::Domain::Input {
					Root: Root.to_path_buf(),
				},
			)
		},

		Check: |Machine, Root| {
			crate::Derivation::Catalog::Check_Domain::Fn::<crate::Ownership::Domain::Domain>(
				Root,
				Machine,
				&crate::Ownership::Domain::Input {
					Root: Root.to_path_buf(),
				},
			)
		},
	}
}
