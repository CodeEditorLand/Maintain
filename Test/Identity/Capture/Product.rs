//! # Test::Identity::Capture::Product: Product cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `CompositionIsUnresolved`, `ConfigurationAdmitsItsGaps`, `DependencyIsTheLockfile`, `ProductAndVersionComeFromCargo`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod CompositionIsUnresolved;

pub mod ConfigurationAdmitsItsGaps;

pub mod DependencyIsTheLockfile;

pub mod ProductAndVersionComeFromCargo;
