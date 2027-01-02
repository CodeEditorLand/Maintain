//! # Test::Validate::Extractor::Handler: `generate_handler!` extraction tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `extract_generate_handler_reads_cfg_gated_and_unconditional_commands`,
//!   `extract_generate_handler_returns_none_without_a_handler_block`,
//!   `property_random_blank_lines_and_comments_do_not_change_the_handler_list`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Handler/extract_generate_handler_reads_cfg_gated_and_unconditional_commands.rs"]
pub mod extract_generate_handler_reads_cfg_gated_and_unconditional_commands;

#[path = "Handler/extract_generate_handler_returns_none_without_a_handler_block.rs"]
pub mod extract_generate_handler_returns_none_without_a_handler_block;

#[path = "Handler/property_random_blank_lines_and_comments_do_not_change_the_handler_list.rs"]
pub mod property_random_blank_lines_and_comments_do_not_change_the_handler_list;
