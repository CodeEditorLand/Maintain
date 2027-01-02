//! # Derivation::Catalog::Behavior::Provenance::Provenance: behavior adapter for `Maintain.Provenance`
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
		ID: "Maintain.Provenance",

		Domain_ID: || {
			<crate::Provenance::Domain::Domain as Hosted::Derivation::Domain>::ID
		},

		Version: || {
			<crate::Provenance::Domain::Domain as Hosted::Derivation::Domain>::VERSION
		},

		Run: crate::Derivation::Catalog::Run::Provenance::Provenance::Fn,

		Emit: |Machine, Root| {
			let Emitted = crate::Derivation::Catalog::Emit_Domain::Fn::<crate::Provenance::Domain::Domain>(
				Root,
				Machine,
				&crate::Provenance::Domain::Input {
					Root: Root.to_path_buf(),
				},
			)?;

			crate::Provenance::Manifest::Publish(Root).map_err(|Why| {
				Hosted::Derivation::Error::Fn("Maintain.Provenance", Why)
			})?;

			Ok(Emitted)
		},

		Check: |Machine, Root| {
			crate::Derivation::Catalog::Check_Domain::Fn::<crate::Provenance::Domain::Domain>(
				Root,
				Machine,
				&crate::Provenance::Domain::Input {
					Root: Root.to_path_buf(),
				},
			)
		},
	}
}
