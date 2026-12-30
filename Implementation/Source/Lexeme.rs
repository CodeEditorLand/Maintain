//! # Implementation::Lexeme: Implementation's local lexeme registration
//!
//! ## Contract
//!
//! - `M!`: the local Factory lexeme name this crate resolves through
//!   `Lexeme::Local!`; the block declares no local shapes of its own and every
//!   call resolves against the shared Factory lexicon.
//!
//! ## Limits
//!
//! - Owns no shape; `Substrate/Factory/Lexeme` owns the shared lexicon and
//!   `Repository::Lexeme` owns the `Take_Ok_Unless` shape its walk needs.

L! {
	local M
}

use Lexeme::L;
