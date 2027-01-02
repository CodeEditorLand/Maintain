//! # Test::Performance::Catalog: catalog invariants and generated telemetry names
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Catalog_Covers_Every_Dimension_With_Relative_Tolerances`,
//!   `Startup_Phase_Rows_Pin_Generated_Telemetry_Names`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Catalog/Catalog_Covers_Every_Dimension_With_Relative_Tolerances.rs"]
pub mod Catalog_Covers_Every_Dimension_With_Relative_Tolerances;

#[path = "Catalog/Startup_Phase_Rows_Pin_Generated_Telemetry_Names.rs"]
pub mod Startup_Phase_Rows_Pin_Generated_Telemetry_Names;
