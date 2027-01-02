//! # Derivation::Catalog::Behavior::Tools::BuildConfig: behavior adapter for `tools.build-config`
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
		ID: "tools.build-config",

		Domain_ID: || {
			<crate::Tools::Derive::BuildConfigurationDomain as Hosted::Derivation::Domain>::ID
		},

		Version: || {
			<crate::Tools::Derive::BuildConfigurationDomain as Hosted::Derivation::Domain>::VERSION
		},

		Run: crate::Derivation::Catalog::Run::Tools::BuildConfig::Fn,

		Emit: |Machine, Root| {
			crate::Derivation::Catalog::Emit_Domain::Fn::<crate::Tools::Derive::BuildConfigurationDomain>(
				Root,
				Machine,
				&crate::Tools::Derive::BuildConfigurationInput {
					Root: Root.to_path_buf(),
				},
			)
		},

		Check: |Machine, Root| {
			crate::Derivation::Catalog::Check_Domain::Fn::<crate::Tools::Derive::BuildConfigurationDomain>(
				Root,
				Machine,
				&crate::Tools::Derive::BuildConfigurationInput {
					Root: Root.to_path_buf(),
				},
			)
		},
	}
}
