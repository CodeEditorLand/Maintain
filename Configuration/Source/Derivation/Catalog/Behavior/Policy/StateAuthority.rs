//! # Derivation::Catalog::Behavior::Policy::StateAuthority: behavior adapter for `Maintain.StateAuthority`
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
		ID: "Maintain.StateAuthority",

		Domain_ID: || ::StateAuthority::Domain::Struct::Struct::ID,

		Version: || ::StateAuthority::Domain::Struct::Struct::VERSION,

		Run: crate::Derivation::Catalog::Run::Policy::StateAuthority::Fn,

		// Emit writes the typed TypeScript projection and publishes the
		// same derived rows into `Target/Knowledge.redb`, so the build's
		// catalog emit loop populates the derived-knowledge store too.
		// `Publish_To` takes the memoized typed output instead of deriving
		// a second time.
		Emit: |Machine, Root| {
			let Emitted = crate::Derivation::Catalog::Emit_Domain::Fn::<::StateAuthority::Domain::Struct::Struct>(
				Root,
				Machine,
				&::StateAuthority::Model::Input::Struct::Struct::New(Root),
			)?;

			let Outcome = Machine.Derive::<::StateAuthority::Domain::Struct::Struct>(
				&::StateAuthority::Model::Input::Struct::Struct::New(Root),
			)?;

			::StateAuthority::Derived::Publish_To::Fn(
				&Root
					.join(Common::Profile::Layout::Build::StoreFile::Const),
				&Outcome.Value,
			)
			.map_err(|Why| Error::Fn("Maintain.StateAuthority", Why))?;

			Ok(Emitted)
		},

		Check: |Machine, Root| {
			crate::Derivation::Catalog::Check_Domain::Fn::<::StateAuthority::Domain::Struct::Struct>(
				Root,
				Machine,
				&::StateAuthority::Model::Input::Struct::Struct::New(Root),
			)
		},
	}
}

use Hosted::Derivation::Error;
