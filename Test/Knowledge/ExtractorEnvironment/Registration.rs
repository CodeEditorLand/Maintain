//! # Test::Knowledge::ExtractorEnvironment::Registration: Registration cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Registration_Pinned_Services`,
//!   `Registration_Synthetic_If_Block_Is_Omitted`,
//!   `Registration_Telemetry_Bindings_Inside_If`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Registration/Registration_Pinned_Services.rs"]
pub mod Registration_Pinned_Services;

#[path = "Registration/Registration_Synthetic_If_Block_Is_Omitted.rs"]
pub mod Registration_Synthetic_If_Block_Is_Omitted;

#[path = "Registration/Registration_Telemetry_Bindings_Inside_If.rs"]
pub mod Registration_Telemetry_Bindings_Inside_If;
