//! # Boundary::Scan::Scan_Text: forbidden-token text scan
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<(usize, &'static str)>`: line-numbered hits of a
//!   forbidden token in code lines; `//` comments are not facts and a token
//!   matches only as a whole file-name token.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; only `//` comments are stripped.

/// Line-numbered hits of a forbidden token in code lines.
///
/// `//` comments are not facts and are skipped.
pub fn Fn(Text: &str) -> Vec<(usize, &'static str)> {
	super::Scan_Tokens::Fn(Text, &ForbiddenTokens::Const)
}

use super::super::Contract::ForbiddenTokens;
