//! # Test::Census::Census: Census cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Census_Counts_Rust_Files_And_Tokens`, `Census_Groups_By_Crate`, `Census_Groups_Substrate_Crates`, `Census_Refuses_A_Missing_Root`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Census_Counts_Rust_Files_And_Tokens;

pub mod Census_Groups_By_Crate;

pub mod Census_Groups_Substrate_Crates;

pub mod Census_Refuses_A_Missing_Root;
