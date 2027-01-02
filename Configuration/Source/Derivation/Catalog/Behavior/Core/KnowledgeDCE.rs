//! # Derivation::Catalog::Behavior::Core::KnowledgeDCE: behavior adapter for `Maintain.KnowledgeDCE`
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
		ID: "Maintain.KnowledgeDCE",

		Domain_ID: || {
			<crate::Derivation::KnowledgeDCE::Domain as Hosted::Derivation::Domain>::ID
		},

		Version: || {
			<crate::Derivation::KnowledgeDCE::Domain as Hosted::Derivation::Domain>::VERSION
		},

		Run: crate::Derivation::Catalog::Run::Core::KnowledgeDCE::Fn,

		Emit: |Machine, Root| {
			let Emitted =
				crate::Derivation::Catalog::Emit_Domain::Fn::<crate::Derivation::KnowledgeDCE::Domain>(
					Root,
					Machine,
					&crate::Derivation::KnowledgeDCE::Input::New(
						Root.to_path_buf(),
					),
				)?;

			crate::KnowledgeDCE::Rows::Publish(Root).map_err(|Why| {
				Hosted::Derivation::Error::Fn("Maintain.KnowledgeDCE", Why)
			})?;

			Ok(Emitted)
		},

		Check: |Machine, Root| {
			crate::Derivation::Catalog::Check_Domain::Fn::<crate::Derivation::KnowledgeDCE::Domain>(
				Root,
				Machine,
				&crate::Derivation::KnowledgeDCE::Input::New(
					Root.to_path_buf(),
				),
			)
		},
	}
}
