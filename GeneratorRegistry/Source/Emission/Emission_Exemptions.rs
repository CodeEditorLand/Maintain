//! # GeneratorRegistry::Emission::Emission_Exemptions: committed emission exemption rows
//!
//! ## Contract
//!
//! - `Fn`: empty. The emission splice gate and its manual-emission exemptions were
//!   scrapped (task-297); task-179 removed the stale exemption rows so only
//!   build/product-genuine metadata remains. The typed table and ledger section
//!   stay empty for schema compatibility.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Emission`; the parent owns the shared contract.

/// No committed emission-exemption rows remain; the manual-emission exemptions are retired.
pub fn Fn() -> &'static [Emission_Exemption] {
	&[]
}

use crate::Emission::Emission_Exemption::Struct as Emission_Exemption;
