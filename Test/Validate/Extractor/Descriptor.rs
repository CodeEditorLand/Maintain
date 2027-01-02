//! # Test::Validate::Extractor::Descriptor: parser-backed descriptor and shared define table tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `generated_descriptors_parse_with_unique_names_resolved_bases_and_route_features`,
//!   `icon_variant_derivation_follows_of_environment_precedence`,
//!   `shared_define_tables_agree_between_rust_source_and_generated_ts_mirror`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Descriptor/generated_descriptors_parse_with_unique_names_resolved_bases_and_route_features.rs"]
pub mod generated_descriptors_parse_with_unique_names_resolved_bases_and_route_features;

#[path = "Descriptor/icon_variant_derivation_follows_of_environment_precedence.rs"]
pub mod icon_variant_derivation_follows_of_environment_precedence;

#[path = "Descriptor/shared_define_tables_agree_between_rust_source_and_generated_ts_mirror.rs"]
pub mod shared_define_tables_agree_between_rust_source_and_generated_ts_mirror;
