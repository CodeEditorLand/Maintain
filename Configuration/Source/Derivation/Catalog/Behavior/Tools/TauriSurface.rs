//! # Derivation::Catalog::Behavior::Tools::TauriSurface: behavior adapter for `tools.tauri-surface`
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
		ID: "tools.tauri-surface",

		Domain_ID: || {
			<crate::Tools::Derive::TauriSurfaceDomain as Hosted::Derivation::Domain>::ID
		},

		Version: || {
			<crate::Tools::Derive::TauriSurfaceDomain as Hosted::Derivation::Domain>::VERSION
		},

		Run: crate::Derivation::Catalog::Run::Tools::TauriSurface::Fn,

		Emit: |Machine, Root| {
			crate::Derivation::Catalog::Emit_Domain::Fn::<crate::Tools::Derive::TauriSurfaceDomain>(
				Root,
				Machine,
				&crate::Tools::Derive::TauriSurfaceInput {
					Root: Root.to_path_buf(),
				},
			)
		},

		Check: |Machine, Root| {
			crate::Derivation::Catalog::Check_Domain::Fn::<crate::Tools::Derive::TauriSurfaceDomain>(
				Root,
				Machine,
				&crate::Tools::Derive::TauriSurfaceInput {
					Root: Root.to_path_buf(),
				},
			)
		},
	}
}
