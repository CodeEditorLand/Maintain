//! # Derivation::Catalog::Behavior::Provenance::ContributionGraph: behavior adapter for `Maintain.ContributionGraph`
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
		ID: "Maintain.ContributionGraph",

		Domain_ID: || {
			<crate::ContributionGraph::Derive::Domain as Hosted::Derivation::Domain>::ID
		},

		Version: || {
			<crate::ContributionGraph::Derive::Domain as Hosted::Derivation::Domain>::VERSION
		},

		Run: crate::Derivation::Catalog::Run::Provenance::ContributionGraph::Fn,

		Emit: |Machine, Root| {
			let Emitted =
				crate::Derivation::Catalog::Emit_Domain::Fn::<crate::ContributionGraph::Derive::Domain>(
					Root,
					Machine,
					&crate::ContributionGraph::Derive::Input::New(Root),
				)?;

			crate::ContributionGraph::Render::Publish(Root).map_err(
				|Why| {
					Hosted::Derivation::Error::Fn(
						"Maintain.ContributionGraph",
						Why,
					)
				},
			)?;

			Ok(Emitted)
		},

		Check: |Machine, Root| {
			crate::Derivation::Catalog::Check_Domain::Fn::<crate::ContributionGraph::Derive::Domain>(
				Root,
				Machine,
				&crate::ContributionGraph::Derive::Input::New(Root),
			)
		},
	}
}
