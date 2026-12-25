//! # Test::Repository::Save::Cases: Cases cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `a_clean_repository_is_left_alone`,
//!   `commits_the_index_and_keeps_it`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Cases/a_clean_repository_is_left_alone.rs"]
pub mod a_clean_repository_is_left_alone;

#[path = "Cases/commits_the_index_and_keeps_it.rs"]
pub mod commits_the_index_and_keeps_it;
