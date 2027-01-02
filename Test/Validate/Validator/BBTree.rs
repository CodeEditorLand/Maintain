//! # Test::Validate::Validator::BBTree: bbtree adoption and ordering validator tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `bbtree_adoption_flags_std_maps_and_allows_bbtree_and_strings`,
//!   `bbtree_adoption_generated_artifact_scan_flags_std_maps`,
//!   `bbtree_adoption_scan_text_ignores_comments_and_literals`,
//!   `bbtree_adoption_template_scan_flags_std_map_injection`,
//!   `bbtree_ordering_and_serde_match_std_btree_map_and_set`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "BBTree/bbtree_adoption_flags_std_maps_and_allows_bbtree_and_strings.rs"]
pub mod bbtree_adoption_flags_std_maps_and_allows_bbtree_and_strings;

#[path = "BBTree/bbtree_adoption_generated_artifact_scan_flags_std_maps.rs"]
pub mod bbtree_adoption_generated_artifact_scan_flags_std_maps;

#[path = "BBTree/bbtree_adoption_scan_text_ignores_comments_and_literals.rs"]
pub mod bbtree_adoption_scan_text_ignores_comments_and_literals;

#[path = "BBTree/bbtree_adoption_template_scan_flags_std_map_injection.rs"]
pub mod bbtree_adoption_template_scan_flags_std_map_injection;

#[path = "BBTree/bbtree_ordering_and_serde_match_std_btree_map_and_set.rs"]
pub mod bbtree_ordering_and_serde_match_std_btree_map_and_set;
