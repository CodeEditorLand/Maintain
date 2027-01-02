//! # Test::Validate::Selection::Shard: test shard selection and grouping tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `shard_group_preserves_canonical_shard_order`,
//!   `shard_mapping_reuses_store_shard_taxonomy`,
//!   `shard_selection_expands_changed_store_file_and_is_deterministic`,
//!   `shard_selection_selects_only_shard_mapped_checks`,
//!   `shard_selection_validates_names_and_full_and_unchanged_plans`,
//!   `test_shard_groups_suites_by_canonical_shard_order`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Shard/shard_group_preserves_canonical_shard_order.rs"]
pub mod shard_group_preserves_canonical_shard_order;

#[path = "Shard/shard_mapping_reuses_store_shard_taxonomy.rs"]
pub mod shard_mapping_reuses_store_shard_taxonomy;

#[path = "Shard/shard_selection_expands_changed_store_file_and_is_deterministic.rs"]
pub mod shard_selection_expands_changed_store_file_and_is_deterministic;

#[path = "Shard/shard_selection_selects_only_shard_mapped_checks.rs"]
pub mod shard_selection_selects_only_shard_mapped_checks;

#[path = "Shard/shard_selection_validates_names_and_full_and_unchanged_plans.rs"]
pub mod shard_selection_validates_names_and_full_and_unchanged_plans;

#[path = "Shard/test_shard_groups_suites_by_canonical_shard_order.rs"]
pub mod test_shard_groups_suites_by_canonical_shard_order;
