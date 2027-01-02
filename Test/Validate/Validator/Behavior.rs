//! # Test::Validate::Validator::Behavior: behavioral validator fixture tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `rename_migration_rejects_drift_duplicates_and_bad_certificate`,
//!   `template_profile_validation_folds_the_preset_and_icon_checks`,
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Behavior/rename_migration_rejects_drift_duplicates_and_bad_certificate.rs"]
pub mod rename_migration_rejects_drift_duplicates_and_bad_certificate;

#[path = "Behavior/template_profile_validation_folds_the_preset_and_icon_checks.rs"]
pub mod template_profile_validation_folds_the_preset_and_icon_checks;
