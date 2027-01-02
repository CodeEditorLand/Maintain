//! # Test::Validate::Repository: repository helper and report tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `diff_sets_reports_sorted_missing_and_extra`,
//!   `line_at_maps_offsets_to_one_based_lines`,
//!   `only_names_split_trim_and_drop_empty_entries`,
//!   `read_json_and_write_json_round_trip_and_report_parse_errors`,
//!   `report_severities_summarise_and_strict_mode_only_affects_passing`,
//!   `run_reports_unknown_validator_names_as_errors`,
//!   `sample_bounds_the_number_of_shown_items`,
//!   `walk_applies_ignore_directories_extensions_and_ignore_predicate`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Repository/diff_sets_reports_sorted_missing_and_extra.rs"]
pub mod diff_sets_reports_sorted_missing_and_extra;

#[path = "Repository/line_at_maps_offsets_to_one_based_lines.rs"]
pub mod line_at_maps_offsets_to_one_based_lines;

#[path = "Repository/only_names_split_trim_and_drop_empty_entries.rs"]
pub mod only_names_split_trim_and_drop_empty_entries;

#[path = "Repository/read_json_and_write_json_round_trip_and_report_parse_errors.rs"]
pub mod read_json_and_write_json_round_trip_and_report_parse_errors;

#[path = "Repository/report_severities_summarise_and_strict_mode_only_affects_passing.rs"]
pub mod report_severities_summarise_and_strict_mode_only_affects_passing;

#[path = "Repository/run_reports_unknown_validator_names_as_errors.rs"]
pub mod run_reports_unknown_validator_names_as_errors;

#[path = "Repository/sample_bounds_the_number_of_shown_items.rs"]
pub mod sample_bounds_the_number_of_shown_items;

#[path = "Repository/walk_applies_ignore_directories_extensions_and_ignore_predicate.rs"]
pub mod walk_applies_ignore_directories_extensions_and_ignore_predicate;
