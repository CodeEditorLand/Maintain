//! # Test::Validate::TOML: TOML parser and comment-stripping tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `duplicate_keys_and_malformed_documents_are_refused`,
//!   `parses_tables_dotted_keys_inline_tables_and_arrays`,
//!   `property_comment_stripping_never_changes_strings_containing_hash_or_bracket`,
//!   `property_seeded_random_documents_round_trip_through_the_toml_parser`,
//!   `repository_manifests_parse_with_the_expected_shapes`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "TOML/duplicate_keys_and_malformed_documents_are_refused.rs"]
pub mod duplicate_keys_and_malformed_documents_are_refused;

#[path = "TOML/parses_tables_dotted_keys_inline_tables_and_arrays.rs"]
pub mod parses_tables_dotted_keys_inline_tables_and_arrays;

#[path = "TOML/property_comment_stripping_never_changes_strings_containing_hash_or_bracket.rs"]
pub mod property_comment_stripping_never_changes_strings_containing_hash_or_bracket;

#[path = "TOML/property_seeded_random_documents_round_trip_through_the_toml_parser.rs"]
pub mod property_seeded_random_documents_round_trip_through_the_toml_parser;

#[path = "TOML/repository_manifests_parse_with_the_expected_shapes.rs"]
pub mod repository_manifests_parse_with_the_expected_shapes;
