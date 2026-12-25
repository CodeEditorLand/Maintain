//! # Test::Census::Census: Census cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Census_Counts_Rust_Files_And_Tokens`,
//!   `Census_Groups_By_Crate`, `Census_Groups_Substrate_Crates`,
//!   `Census_Refuses_A_Missing_Root`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Census/Census_Counts_Rust_Files_And_Tokens.rs"]
pub mod Census_Counts_Rust_Files_And_Tokens;

#[path = "Census/Census_Groups_By_Crate.rs"]
pub mod Census_Groups_By_Crate;

#[path = "Census/Census_Groups_Substrate_Crates.rs"]
pub mod Census_Groups_Substrate_Crates;

#[path = "Census/Census_Refuses_A_Missing_Root.rs"]
pub mod Census_Refuses_A_Missing_Root;
