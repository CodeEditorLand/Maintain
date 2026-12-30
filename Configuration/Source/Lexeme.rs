//! # LibraryMaintain::Lexeme: Maintain's local lexeme
//!
//! ## Contract
//!
//! - `M!`: the local Factory lexicon: the shared shapes only.
//! - `MUST NOT` define crate-specific shapes; unknown lexemes fall back to the
//!   shared Factory lexicon.
//!
//! ## Limits
//!
//! - Owns no shape; `Substrate/Factory/Lexeme` owns the shared lexicon and
//!   `Repository::Lexeme` owns the `Take_Ok_Unless` shape its walk needs.

L! {
	local M
}

use Lexeme::L;
