//! # Derivation::Catalog::Behavior::Tools::NLS: behavior adapter for `tools.nls`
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
		ID: "tools.nls",

		Domain_ID: || {
			<crate::Tools::Derive::NLSDomain as Hosted::Derivation::Domain>::ID
		},

		Version: || {
			<crate::Tools::Derive::NLSDomain as Hosted::Derivation::Domain>::VERSION
		},

		Run: crate::Derivation::Catalog::Run::Tools::NLS::Fn,

		Emit: |Machine, Root| {
			crate::Derivation::Catalog::Emit_Domain::Fn::<crate::Tools::Derive::NLSDomain>(
				Root,
				Machine,
				&crate::Tools::Derive::NLSInput {
					Root: Root.to_path_buf(),

					Locale: None,

					Directories: Vec::new(),
				},
			)
		},

		Check: |Machine, Root| {
			crate::Derivation::Catalog::Check_Domain::Fn::<crate::Tools::Derive::NLSDomain>(
				Root,
				Machine,
				&crate::Tools::Derive::NLSInput {
					Root: Root.to_path_buf(),

					Locale: None,

					Directories: Vec::new(),
				},
			)
		},
	}
}
