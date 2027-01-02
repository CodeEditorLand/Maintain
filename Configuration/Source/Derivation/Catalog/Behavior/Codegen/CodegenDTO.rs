//! # Derivation::Catalog::Behavior::Codegen::CodegenDTO: behavior adapter for `Maintain.Codegen.DTO`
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
		ID: "Maintain.Codegen.DTO",

		Domain_ID: || ::CodegenDTOModel::Model::Domain_ID,

		Version: || ::CodegenDTOModel::Model::Domain_Version,

		Run: |Machine, Root| {
			let Outcome = Machine
				.Derive::<::CodegenDTO::Derivation::DTO::Domain>(
					&::CodegenDTO::Derivation::DTO::Input::New(Root),
				)?;

			Ok(Outcome.Certificate)
		},

		// The folded cross-language contract codecs are part of the DTO
		// domain; a Catalog emit also publishes the typed CrossLanguage
		// rows into `Target/Knowledge.redb` (the `Codegen DTO` generator
		// does the same after a real `Machine::Emit`).
		Emit: |Machine, Root| {
			let Emitted =
				crate::Derivation::Catalog::Emit_Domain::Fn::<::CodegenDTO::Derivation::DTO::Domain>(
					Root,
					Machine,
					&::CodegenDTO::Derivation::DTO::Input::New(Root)
						.With_Record(true),
				)?;

			::CodegenContract::Contract::Derived::Publish(Root)
				.map_err(|Why| Error::Fn("Maintain.Codegen.DTO", Why))?;

			Ok(Emitted)
		},

		Check: |Machine, Root| {
			crate::Derivation::Catalog::Check_Domain::Fn::<::CodegenDTO::Derivation::DTO::Domain>(
				Root,
				Machine,
				&::CodegenDTO::Derivation::DTO::Input::New(Root),
			)
		},
	}
}

use Hosted::Derivation::Error;
