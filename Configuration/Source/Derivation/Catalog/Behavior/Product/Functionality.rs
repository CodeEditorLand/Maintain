//! # Derivation::Catalog::Behavior::Product::Functionality: behavior adapter for `Maintain.Functionality`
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
		ID: "Maintain.Functionality",

		Domain_ID: || crate::Derivation::Functionality::Domain_ID,

		Version: || crate::Derivation::Functionality::Domain_Version,

		Run: crate::Derivation::Catalog::Run::Product::Functionality::Fn,

		Emit: |Machine, Root| {
			let Emitted =
				crate::Derivation::Catalog::Emit_Domain::Fn::<crate::Derivation::Functionality::Domain>(
					Root,
					Machine,
					&crate::Derivation::Functionality::Input {
						Root: Root.to_path_buf(),
					},
				)?;

			let Store_Path =
				Root.join(Common::Profile::Layout::Build::StoreFile::Const);

			crate::Derivation::Functionality::Publish(&Store_Path)
				.map_err(|Why| Error::Fn("Maintain.Functionality", Why))?;

			Ok(Emitted)
		},

		Check: |Machine, Root| {
			crate::Derivation::Catalog::Check_Domain::Fn::<crate::Derivation::Functionality::Domain>(
				Root,
				Machine,
				&crate::Derivation::Functionality::Input {
					Root: Root.to_path_buf(),
				},
			)
		},
	}
}

use Hosted::Derivation::Error;
