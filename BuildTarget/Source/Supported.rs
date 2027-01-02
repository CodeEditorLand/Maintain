//! # BuildTarget::Supported: the platform table view over Hosted::Platform::Target
//!
//! ## Contract
//!
//! - `Row`/`Const`/`Find` are the one platform table owned by
//!   `Hosted::Platform::Target` (compile-time OS and architecture names, the
//!   Tauri target triple, the human-readable name and the release support
//!   flag).
//! - `Fn() -> Vec<crate::Architecture::BuildTargetArchitecture>`: every
//!   platform a release build supports, projected from `Const`.
//!
//! ## Limits
//!
//! - Compatibility view over `Hosted::Platform::Target`; no table, triple or
//!   support flag is authored here.

pub use Hosted::Platform::Target::{Const, Find, Row};

/// Every platform a release build supports.
pub fn Fn() -> Vec<crate::Architecture::BuildTargetArchitecture> {
	Const
		.iter()
		.filter(|Each| Each.IsSupported)
		.map(|Each| {
			crate::Architecture::BuildTargetArchitecture {
				Triple: Each.Triple.to_string(),

				Name: Each.Name.to_string(),

				IsSupported: Each.IsSupported,
			}
		})
		.collect()
}
