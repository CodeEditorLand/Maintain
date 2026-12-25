//! # Test::Identity::Capture::Profile: Profile cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `AConfigurationTheCallerCannotStateIsRefused`,
//!   `TheProfileMovesTheConfiguration`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Profile/AConfigurationTheCallerCannotStateIsRefused.rs"]
pub mod AConfigurationTheCallerCannotStateIsRefused;

#[path = "Profile/TheProfileMovesTheConfiguration.rs"]
pub mod TheProfileMovesTheConfiguration;
