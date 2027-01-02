//! # Test::Validate::Validator::Behavior: behavioral validator fixture tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `environment_registry_accepts_unique_rows_and_vocabulary`,
//!   `reload_lifecycle_accepts_ordered_owner_and_reports_migrated_handlers`,
//!   `reload_lifecycle_rejects_missing_owner_misordered_phases_and_bypassed_handlers`,
//!   `reload_lifecycle_reports_pending_handler_migration_as_warning`,
//!   `rename_migration_rejects_drift_duplicates_and_bad_certificate`,
//!   `template_profile_validation_folds_the_preset_and_icon_checks`,
//!   `test_applicability_accepts_the_authored_profile`,
//!   `test_applicability_rejects_structural_violations`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Behavior/environment_registry_accepts_unique_rows_and_vocabulary.rs"]
pub mod environment_registry_accepts_unique_rows_and_vocabulary;

#[path = "Behavior/reload_lifecycle_accepts_ordered_owner_and_reports_migrated_handlers.rs"]
pub mod reload_lifecycle_accepts_ordered_owner_and_reports_migrated_handlers;

#[path = "Behavior/reload_lifecycle_rejects_missing_owner_misordered_phases_and_bypassed_handlers.rs"]
pub mod reload_lifecycle_rejects_missing_owner_misordered_phases_and_bypassed_handlers;

#[path = "Behavior/reload_lifecycle_reports_pending_handler_migration_as_warning.rs"]
pub mod reload_lifecycle_reports_pending_handler_migration_as_warning;

#[path = "Behavior/rename_migration_rejects_drift_duplicates_and_bad_certificate.rs"]
pub mod rename_migration_rejects_drift_duplicates_and_bad_certificate;

#[path = "Behavior/template_profile_validation_folds_the_preset_and_icon_checks.rs"]
pub mod template_profile_validation_folds_the_preset_and_icon_checks;

#[path = "Behavior/test_applicability_accepts_the_authored_profile.rs"]
pub mod test_applicability_accepts_the_authored_profile;

#[path = "Behavior/test_applicability_rejects_structural_violations.rs"]
pub mod test_applicability_rejects_structural_violations;
