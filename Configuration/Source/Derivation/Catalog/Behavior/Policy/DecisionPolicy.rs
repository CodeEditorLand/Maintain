//! # Derivation::Catalog::Behavior::Policy::DecisionPolicy: behavior adapter for `Maintain.DecisionPolicy`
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
		ID: "Maintain.DecisionPolicy",

		Domain_ID: || {
			<::DecisionPolicy::Derive::Domain as Hosted::Derivation::Domain>::ID
		},

		Version: || {
			<::DecisionPolicy::Derive::Domain as Hosted::Derivation::Domain>::VERSION
		},

		Run: crate::Derivation::Catalog::Run::Policy::DecisionPolicy::Fn,

		// Emit writes the typed TypeScript/Rust projections and publishes
		// the same decisions as typed `Derived::DecisionPolicy` rows into
		// `Target/Knowledge.redb`, so the build's catalog emit loop
		// populates the derived-knowledge store too. `Publish_To` takes
		// the memoized typed output instead of deriving a second time.
		Emit: |Machine, Root| {
			let Emitted = crate::Derivation::Catalog::Emit_Domain::Fn::<::DecisionPolicy::Derive::Domain>(
				Root,
				Machine,
				&::DecisionPolicy::Derive::Input::New(Root),
			)?;

			let Outcome = Machine
				.Derive::<::DecisionPolicy::Derive::Domain>(
					&::DecisionPolicy::Derive::Input::New(Root),
				)?;

			::DecisionPolicy::Rows::Publish_To(
				&Root
					.join(Common::Profile::Layout::Build::StoreFile::Const),
				&Outcome.Value,
			)
			.map_err(|Why| Error::Fn("Maintain.DecisionPolicy", Why))?;

			Ok(Emitted)
		},

		Check: |Machine, Root| {
			crate::Derivation::Catalog::Check_Domain::Fn::<::DecisionPolicy::Derive::Domain>(
				Root,
				Machine,
				&::DecisionPolicy::Derive::Input::New(Root),
			)
		},
	}
}

use Hosted::Derivation::Error;
