//! # Test::Validate::Validator::Store: store, tabular and connective validator tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `connective_match_arms_refuses_duplicate_and_accepts_declared_rows`,
//!   `connective_match_arms_run_scans_substrate_and_element_fixtures`,
//!   `factory_shape_definition_checks_authored_parity`,
//!   `hand_defined_flags_new_table_and_stale_baseline`,
//!   `shape_exhaustiveness_fails_closed_without_facts`,
//!   `store_domain_names_flags_tokens_not_comments`,
//!   `store_seal_scratch_ratchet_flags_hand_rolled_patterns`,
//!   `store_terminal_defaults_checks_live_exit_lines`,
//!   `tabular_template_lexeme_accepts_only_local_s`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Store/connective_match_arms_refuses_duplicate_and_accepts_declared_rows.rs"]
pub mod connective_match_arms_refuses_duplicate_and_accepts_declared_rows;

#[path = "Store/connective_match_arms_run_scans_substrate_and_element_fixtures.rs"]
pub mod connective_match_arms_run_scans_substrate_and_element_fixtures;

#[path = "Store/factory_shape_definition_checks_authored_parity.rs"]
pub mod factory_shape_definition_checks_authored_parity;

#[path = "Store/hand_defined_flags_new_table_and_stale_baseline.rs"]
pub mod hand_defined_flags_new_table_and_stale_baseline;

#[path = "Store/shape_exhaustiveness_fails_closed_without_facts.rs"]
pub mod shape_exhaustiveness_fails_closed_without_facts;

#[path = "Store/store_domain_names_flags_tokens_not_comments.rs"]
pub mod store_domain_names_flags_tokens_not_comments;

#[path = "Store/store_seal_scratch_ratchet_flags_hand_rolled_patterns.rs"]
pub mod store_seal_scratch_ratchet_flags_hand_rolled_patterns;

#[path = "Store/store_terminal_defaults_checks_live_exit_lines.rs"]
pub mod store_terminal_defaults_checks_live_exit_lines;

#[path = "Store/tabular_template_lexeme_accepts_only_local_s.rs"]
pub mod tabular_template_lexeme_accepts_only_local_s;
