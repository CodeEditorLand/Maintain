//! # Derivation::Catalog::Behavior::Codegen::ReactorDescriptors: behavior adapter for `Maintain.ReactorDescriptors`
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
		ID: "Maintain.ReactorDescriptors",

		Domain_ID: || crate::Derivation::ReactorDescriptors::Domain_ID::Const,

		Version: || crate::Derivation::ReactorDescriptors::Domain_Version::Const,

		Run: |Machine, Root| {
			let Outcome = Machine
				.Derive::<crate::Derivation::ReactorDescriptors::Domain::Struct>(
				&crate::Derivation::ReactorDescriptors::Input::Struct::New(
					Root.to_path_buf(),
				),
			)?;

			Ok(Outcome.Certificate)
		},

		Emit: |Machine, Root| {
			crate::Derivation::Catalog::Emit_Domain::Fn::<crate::Derivation::ReactorDescriptors::Domain::Struct>(
				Root,
				Machine,
				&crate::Derivation::ReactorDescriptors::Input::Struct::New(
					Root.to_path_buf(),
				),
			)
		},

		Check: |Machine, Root| {
			crate::Derivation::Catalog::Check_Domain::Fn::<crate::Derivation::ReactorDescriptors::Domain::Struct>(
				Root,
				Machine,
				&crate::Derivation::ReactorDescriptors::Input::Struct::New(
					Root.to_path_buf(),
				),
			)
		},
	}
}
