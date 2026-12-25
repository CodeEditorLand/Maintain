//! # Test::Knowledge::SampledExtractorContract::Registration: Registration cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Registration_Sampled_Invariants`,
//!   `Registration_Synthetic_Receipt_Rows`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Registration/Registration_Sampled_Invariants.rs"]
pub mod Registration_Sampled_Invariants;

#[path = "Registration/Registration_Synthetic_Receipt_Rows.rs"]
pub mod Registration_Synthetic_Receipt_Rows;
