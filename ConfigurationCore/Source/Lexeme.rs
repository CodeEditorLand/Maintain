//! # ConfigurationCore::Lexeme: ConfigurationCore's local lexeme registration
//!
//! ## Contract
//!
//! - `M!`: the local Factory lexeme name this crate resolves through
//!   `Lexeme::Local!`; the block declares no local shapes of its own and every
//!   call resolves against the shared Factory lexicon.
//!
//! ## Limits
//!
//! - Owns no shape; `Substrate/Factory/Lexeme` owns the shared lexicon.

L! {
	local M
}

use Lexeme::L;
