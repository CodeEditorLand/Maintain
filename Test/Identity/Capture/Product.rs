//! # Test::Identity::Capture::Product: Product cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `CompositionIsUnresolved`,
//!   `ConfigurationAdmitsItsGaps`, `DependencyIsTheLockfile`,
//!   `ProductAndVersionComeFromCargo`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Product/CompositionIsUnresolved.rs"]
pub mod CompositionIsUnresolved;

#[path = "Product/ConfigurationAdmitsItsGaps.rs"]
pub mod ConfigurationAdmitsItsGaps;

#[path = "Product/DependencyIsTheLockfile.rs"]
pub mod DependencyIsTheLockfile;

#[path = "Product/ProductAndVersionComeFromCargo.rs"]
pub mod ProductAndVersionComeFromCargo;
