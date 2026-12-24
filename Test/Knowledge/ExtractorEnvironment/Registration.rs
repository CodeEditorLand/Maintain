//! # Test::Knowledge::ExtractorEnvironment::Registration: Registration cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Registration_Pinned_Services`, `Registration_Synthetic_If_Block_Is_Omitted`, `Registration_Telemetry_Bindings_Inside_If`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Registration_Pinned_Services;

pub mod Registration_Synthetic_If_Block_Is_Omitted;

pub mod Registration_Telemetry_Bindings_Inside_If;
