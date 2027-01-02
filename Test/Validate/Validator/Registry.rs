//! # Test::Validate::Validator::Registry: registry metadata anchor consistency tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `cross_owner_prefixes_exist_cover_verification_leaves_and_reject_retired_split_roots`,
//!   `registry_metadata_paths_exist_and_have_no_retired_split_roots`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Registry/cross_owner_prefixes_exist_cover_verification_leaves_and_reject_retired_split_roots.rs"]
pub mod cross_owner_prefixes_exist_cover_verification_leaves_and_reject_retired_split_roots;

#[path = "Registry/registry_metadata_paths_exist_and_have_no_retired_split_roots.rs"]
pub mod registry_metadata_paths_exist_and_have_no_retired_split_roots;
