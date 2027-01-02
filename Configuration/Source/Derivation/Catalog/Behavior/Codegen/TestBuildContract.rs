//! # Derivation::Catalog::Behavior::Codegen::TestBuildContract: behavior adapter for `Maintain.TestBuildContract`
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
		ID: "Maintain.TestBuildContract",

		Domain_ID: || crate::Derivation::TestBuild::Domain_ID::Const,

		Version: || crate::Derivation::TestBuild::Domain_Version::Const,

		Run: crate::Derivation::Catalog::Run::Codegen::TestBuildContract::Fn,

		Emit: |Machine, Root| {
			crate::Derivation::Catalog::Emit_Domain::Fn::<crate::Derivation::TestBuild::Domain::Struct>(
				Root,
				Machine,
				&crate::Derivation::TestBuild::Input::Struct {
					Root: Root.to_path_buf(),
				},
			)
		},

		// Build-only artifact: the certificate is emitted per test build
		// under Target/land-test and never checked in, so the generic
		// repository freshness check has nothing committed to compare
		// against. `Machine::Check` still works for a concrete input.
		Check: |_Machine, _Root| Ok(Vec::new()),
	}
}
