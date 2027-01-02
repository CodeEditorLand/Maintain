//! # Test::Validate::Extractor::Runtime: runtime, plugin and environment extractor tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `extract_import_meta_environment_classifies_dot_bracket_dynamic_and_bare_reads`,
//!   `extract_process_environment_finds_process_environment_reads`,
//!   `runtime_rust_hits_extract_use_trees_calls_and_nested_paths`,
//!   `runtime_rust_hits_ignore_value_bindings_named_like_parser_crates`,
//!   `tauri_plugins_extract_expression_and_type_paths`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Runtime/extract_import_meta_environment_classifies_dot_bracket_dynamic_and_bare_reads.rs"]
pub mod extract_import_meta_environment_classifies_dot_bracket_dynamic_and_bare_reads;

#[path = "Runtime/extract_process_environment_finds_process_environment_reads.rs"]
pub mod extract_process_environment_finds_process_environment_reads;

#[path = "Runtime/runtime_rust_hits_extract_use_trees_calls_and_nested_paths.rs"]
pub mod runtime_rust_hits_extract_use_trees_calls_and_nested_paths;

#[path = "Runtime/runtime_rust_hits_ignore_value_bindings_named_like_parser_crates.rs"]
pub mod runtime_rust_hits_ignore_value_bindings_named_like_parser_crates;

#[path = "Runtime/tauri_plugins_extract_expression_and_type_paths.rs"]
pub mod tauri_plugins_extract_expression_and_type_paths;
