//! # Derivation::Catalog::Behavior::Product::SelfSolution: behavior adapter for `Maintain.SelfSolution`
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
		ID: "Maintain.SelfSolution",

		Domain_ID: || crate::Derivation::SelfSolution::Domain_ID,

		Version: || crate::Derivation::SelfSolution::Domain_Version,

		Run: crate::Derivation::Catalog::Run::Product::SelfSolution::Fn,

		Emit: |Machine, Root| {
			let Emitted =
				crate::Derivation::Catalog::Emit_Domain::Fn::<crate::Derivation::SelfSolution::Domain>(
					Root,
					Machine,
					&crate::Derivation::SelfSolution::Input {
						Root: Root.to_path_buf(),
					},
				)?;

			let Outcome = Machine
				.Derive::<crate::Derivation::SelfSolution::Domain>(
					&crate::Derivation::SelfSolution::Input {
						Root: Root.to_path_buf(),
					},
				)?;

			crate::Derivation::SelfSolution::Publish(
				&Root
					.join(Common::Profile::Layout::Build::StoreFile::Const),
				&Outcome.Value,
			)
			.map_err(|Why| Error::Fn("Maintain.SelfSolution", Why))?;

			Ok(Emitted)
		},

		// Build-only certificate under Target/SelfSolution: nothing is
		// checked in, so the generic repository freshness check is a no-op
		// and Machine::Check still works for a concrete input.
		Check: |_Machine, _Root| Ok(Vec::new()),
	}
}

use Hosted::Derivation::Error;
