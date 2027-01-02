//! # Derivation::Catalog::Behavior::Product::SourceInventory: behavior adapter for `Maintain.SourceInventory`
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
		ID: "Maintain.SourceInventory",

		Domain_ID: || crate::Derivation::SourceInventory::Domain_ID,

		Version: || crate::Derivation::SourceInventory::Domain_Version,

		Run: |Machine, Root| {
			let Outcome = Machine
				.Derive::<crate::Derivation::SourceInventory::Domain>(
					&crate::Derivation::SourceInventory::Input::New(
						Root.to_path_buf(),
					),
				)?;

			Ok(Outcome.Certificate)
		},

		Emit: |Machine, Root| {
			let Emitted =
				crate::Derivation::Catalog::Emit_Domain::Fn::<crate::Derivation::SourceInventory::Domain>(
					Root,
					Machine,
					&crate::Derivation::SourceInventory::Input::New(
						Root.to_path_buf(),
					),
				)?;

			crate::Derivation::SourceInventory::Publish(Root)
				.map_err(|Why| Error::Fn("Maintain.SourceInventory", Why))?;

			Ok(Emitted)
		},

		Check: |Machine, Root| {
			let mut Stale =
				crate::Derivation::Catalog::Check_Domain::Fn::<crate::Derivation::SourceInventory::Domain>(
					Root,
					Machine,
					&crate::Derivation::SourceInventory::Input::New(
						Root.to_path_buf(),
					),
				)?;

			if let Err(Why) = crate::Derivation::SourceInventory::Check(Root) {
				Stale.push(Why);
			}

			Ok(Stale)
		},
	}
}

use Hosted::Derivation::Error;
