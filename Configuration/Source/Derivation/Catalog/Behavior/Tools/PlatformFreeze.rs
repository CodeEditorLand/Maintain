//! # Derivation::Catalog::Behavior::Tools::PlatformFreeze: behavior adapter for `Store.Freeze.Platform`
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
		ID: "Store.Freeze.Platform",

		Domain_ID: || Store::Build::Freeze::Platform::Derivation::ID,

		Version: || Store::Build::Freeze::Platform::Derivation::VERSION,

		Run: crate::Derivation::Catalog::Run::Tools::PlatformFreeze::Fn,

		Emit: |Machine, Root| {
			crate::Derivation::Catalog::Emit_Domain::Fn::<
				Store::Build::Freeze::Platform::Derivation::PlatformFreeze,
			>(
				Root,
				Machine,
				&Store::Build::Freeze::Platform::Derivation::Input {
					Root: Root.to_path_buf(),

					Variant: "default".to_string(),

					Env: BBTreeMap::new(),
				},
			)
		},

		// Build-only artifact: the certificate is emitted per build
		// target/variant, so the generic repository freshness check has
		// nothing committed to compare against. `Machine::Check` still
		// works when a caller holds a concrete input.
		Check: |_Machine, _Root| Ok(Vec::new()),
	}
}

use bbtree::unsync::BBTreeMap;
