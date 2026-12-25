//! # Test::Knowledge::ExtractorEnvironment::Provider: Provider cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Provider_Pinned_Swallow_Policy`,
//!   `Provider_Synthetic_Swallow_Rows`,
//!   `SkyChannel_TypeScript_Pinned_InstallDebug`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Provider/Provider_Pinned_Swallow_Policy.rs"]
pub mod Provider_Pinned_Swallow_Policy;

#[path = "Provider/Provider_Synthetic_Swallow_Rows.rs"]
pub mod Provider_Synthetic_Swallow_Rows;

#[path = "Provider/SkyChannel_TypeScript_Pinned_InstallDebug.rs"]
pub mod SkyChannel_TypeScript_Pinned_InstallDebug;
