//! # Test::Validate::Selection::Impact: change-impact selection mapping and determinism tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `impact_selection_changed_and_unchanged_modes_are_deterministic`,
//!   `impact_selection_declarations_cover_every_registered_check`,
//!   `impact_selection_falls_back_to_full_matrix_for_unmapped_file`,
//!   `impact_selection_is_deterministic_and_every_check_has_a_reason`,
//!   `impact_selection_maps_declared_validator_input_without_full_fallback`,
//!   `impact_selection_maps_generator_input_to_generator_and_gate`,
//!   `impact_selection_maps_generator_output_to_declared_validator_input`,
//!   `impact_selection_maps_ledger_input_to_validators`,
//!   `impact_selection_maps_matrix_owner_source_to_validator_tests_and_probes`,
//!   `impact_selection_maps_scenario_definition_to_probes_and_negative_control`,
//!   `impact_selection_narrows_broad_generator_change_to_declared_checks`,
//!   `impact_selection_owner_and_generator_inputs_are_validated`,
//!   `impact_selection_parses_porcelain_lines_and_full_request`,
//!   `impact_selection_uses_declared_owner_and_digest_inputs`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Impact/impact_selection_changed_and_unchanged_modes_are_deterministic.rs"]
pub mod impact_selection_changed_and_unchanged_modes_are_deterministic;

#[path = "Impact/impact_selection_declarations_cover_every_registered_check.rs"]
pub mod impact_selection_declarations_cover_every_registered_check;

#[path = "Impact/impact_selection_falls_back_to_full_matrix_for_unmapped_file.rs"]
pub mod impact_selection_falls_back_to_full_matrix_for_unmapped_file;

#[path = "Impact/impact_selection_is_deterministic_and_every_check_has_a_reason.rs"]
pub mod impact_selection_is_deterministic_and_every_check_has_a_reason;

#[path = "Impact/impact_selection_maps_declared_validator_input_without_full_fallback.rs"]
pub mod impact_selection_maps_declared_validator_input_without_full_fallback;

#[path = "Impact/impact_selection_maps_generator_input_to_generator_and_gate.rs"]
pub mod impact_selection_maps_generator_input_to_generator_and_gate;

#[path = "Impact/impact_selection_maps_generator_output_to_declared_validator_input.rs"]
pub mod impact_selection_maps_generator_output_to_declared_validator_input;

#[path = "Impact/impact_selection_maps_ledger_input_to_validators.rs"]
pub mod impact_selection_maps_ledger_input_to_validators;

#[path = "Impact/impact_selection_maps_matrix_owner_source_to_validator_tests_and_probes.rs"]
pub mod impact_selection_maps_matrix_owner_source_to_validator_tests_and_probes;

#[path = "Impact/impact_selection_maps_scenario_definition_to_probes_and_negative_control.rs"]
pub mod impact_selection_maps_scenario_definition_to_probes_and_negative_control;

#[path = "Impact/impact_selection_narrows_broad_generator_change_to_declared_checks.rs"]
pub mod impact_selection_narrows_broad_generator_change_to_declared_checks;

#[path = "Impact/impact_selection_owner_and_generator_inputs_are_validated.rs"]
pub mod impact_selection_owner_and_generator_inputs_are_validated;

#[path = "Impact/impact_selection_parses_porcelain_lines_and_full_request.rs"]
pub mod impact_selection_parses_porcelain_lines_and_full_request;

#[path = "Impact/impact_selection_uses_declared_owner_and_digest_inputs.rs"]
pub mod impact_selection_uses_declared_owner_and_digest_inputs;
