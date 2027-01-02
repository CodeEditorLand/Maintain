//! # Test::Validate::Validator::Behavior: behavioral validator fixture tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `build_environment_read_ratchet_flags_unallowlisted_and_accepts_owner_reads`,
//!   `environment_registry_accepts_owner_reads_and_unique_rows`,
//!   `environment_registry_flags_new_raw_reads`,
//!   `environment_registry_ratchets_known_areas_below_baseline`,
//!   `execution_spawn_flags_new_raw_construction_and_ratchets_legacy_files`,
//!   `execution_spawn_skips_cfg_test_owner_home_and_test_directories`,
//!   `reload_lifecycle_accepts_ordered_owner_and_reports_migrated_handlers`,
//!   `reload_lifecycle_rejects_missing_owner_misordered_phases_and_bypassed_handlers`,
//!   `reload_lifecycle_reports_pending_handler_migration_as_warning`,
//!   `template_profile_validation_folds_the_preset_and_icon_checks`,
//!   `test_applicability_accepts_the_authored_profile`,
//!   `test_applicability_rejects_structural_violations`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Behavior/build_environment_read_ratchet_flags_unallowlisted_and_accepts_owner_reads.rs"]
pub mod build_environment_read_ratchet_flags_unallowlisted_and_accepts_owner_reads;

#[path = "Behavior/environment_registry_accepts_owner_reads_and_unique_rows.rs"]
pub mod environment_registry_accepts_owner_reads_and_unique_rows;

#[path = "Behavior/environment_registry_flags_new_raw_reads.rs"]
pub mod environment_registry_flags_new_raw_reads;

#[path = "Behavior/environment_registry_ratchets_known_areas_below_baseline.rs"]
pub mod environment_registry_ratchets_known_areas_below_baseline;

#[path = "Behavior/execution_spawn_flags_new_raw_construction_and_ratchets_legacy_files.rs"]
pub mod execution_spawn_flags_new_raw_construction_and_ratchets_legacy_files;

#[path = "Behavior/execution_spawn_skips_cfg_test_owner_home_and_test_directories.rs"]
pub mod execution_spawn_skips_cfg_test_owner_home_and_test_directories;

#[path = "Behavior/reload_lifecycle_accepts_ordered_owner_and_reports_migrated_handlers.rs"]
pub mod reload_lifecycle_accepts_ordered_owner_and_reports_migrated_handlers;

#[path = "Behavior/reload_lifecycle_rejects_missing_owner_misordered_phases_and_bypassed_handlers.rs"]
pub mod reload_lifecycle_rejects_missing_owner_misordered_phases_and_bypassed_handlers;

#[path = "Behavior/reload_lifecycle_reports_pending_handler_migration_as_warning.rs"]
pub mod reload_lifecycle_reports_pending_handler_migration_as_warning;

#[path = "Behavior/template_profile_validation_folds_the_preset_and_icon_checks.rs"]
pub mod template_profile_validation_folds_the_preset_and_icon_checks;

#[path = "Behavior/test_applicability_accepts_the_authored_profile.rs"]
pub mod test_applicability_accepts_the_authored_profile;

#[path = "Behavior/test_applicability_rejects_structural_violations.rs"]
pub mod test_applicability_rejects_structural_violations;
