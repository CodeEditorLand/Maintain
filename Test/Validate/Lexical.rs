//! # Test::Validate::Lexical: lexical helpers and CSV splitting
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `mask_strings_blanks_string_contents_but_keeps_identifiers_and_quotes`,
//!   `property_strip_comments_preserves_length_and_newline_count`,
//!   `split_csv_trims_and_drops_empty_items`,
//!   `strip_comments_blanks_comments_keeps_strings_length_and_newlines`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Lexical/mask_strings_blanks_string_contents_but_keeps_identifiers_and_quotes.rs"]
pub mod mask_strings_blanks_string_contents_but_keeps_identifiers_and_quotes;

#[path = "Lexical/property_strip_comments_preserves_length_and_newline_count.rs"]
pub mod property_strip_comments_preserves_length_and_newline_count;

#[path = "Lexical/split_csv_trims_and_drops_empty_items.rs"]
pub mod split_csv_trims_and_drops_empty_items;

#[path = "Lexical/strip_comments_blanks_comments_keeps_strings_length_and_newlines.rs"]
pub mod strip_comments_blanks_comments_keeps_strings_length_and_newlines;
