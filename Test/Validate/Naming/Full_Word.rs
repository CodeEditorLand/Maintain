//! # Test::Validate::Naming::Full_Word: full-word, abbreviation and action-name ratchet tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `naming_full_words_flag_abbreviations_and_action_names_with_boundaries`,
//!   `naming_ratchet_scans_generated_output_and_abbreviations_with_removal_only_baseline`,
//!   `naming_scan_flags_abbreviations_and_action_names_but_preserves_language_names`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Full_Word/naming_full_words_flag_abbreviations_and_action_names_with_boundaries.rs"]
pub mod naming_full_words_flag_abbreviations_and_action_names_with_boundaries;

#[path = "Full_Word/naming_ratchet_scans_generated_output_and_abbreviations_with_removal_only_baseline.rs"]
pub mod naming_ratchet_scans_generated_output_and_abbreviations_with_removal_only_baseline;

#[path = "Full_Word/naming_scan_flags_abbreviations_and_action_names_but_preserves_language_names.rs"]
pub mod naming_scan_flags_abbreviations_and_action_names_but_preserves_language_names;
