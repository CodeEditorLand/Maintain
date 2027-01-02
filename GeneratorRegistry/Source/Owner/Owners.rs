//! # GeneratorRegistry::Owner::Owners: committed owner rows
//!
//! ## Contract
//!
//! - `Fn`: committed owner rows.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Owner`; the parent owns the shared contract.

/// Every owner row in committed generation-ledger order.
pub fn Fn() -> &'static [Owner] {
	static ROWS: &[Owner] = &[
		Owner {
			Name: "Maintain",

			Root: "Element/Maintain",

			Provides: &["Codegen", "MountainComposition"],
		},
		Owner {
			Name: "Exchange",

			Root: "Element/Exchange",

			Provides: &["Catalog"],
		},
		Owner { Name: "Common", Root: "Element/Common", Provides: &["DTO"] },
	];

	ROWS
}

use crate::Owner::Struct as Owner;
