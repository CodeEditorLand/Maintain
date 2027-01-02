//! # Test::Validate::Selection::CLI: impact-selection and shard CLI flag tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `cli_accepts_shard_flag_on_validate_gate_and_test`,
//!   `validate_cli_accepts_impact_selection_flags`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "CLI/cli_accepts_shard_flag_on_validate_gate_and_test.rs"]
pub mod cli_accepts_shard_flag_on_validate_gate_and_test;

#[path = "CLI/validate_cli_accepts_impact_selection_flags.rs"]
pub mod validate_cli_accepts_impact_selection_flags;
