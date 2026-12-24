//! # Boundary::Scan: line scans and file collection for the boundary gate
//!
//! ## Contract
//!
//! - Declares `Scan_Text`, `Scan_Tokens` and `Named_Files`.
//! - `Scan_Text::Fn(Text) -> Vec<(usize, &'static str)>`: line-numbered hits of
//!   a forbidden token in code lines; `//` comments are not facts.
//! - `Scan_Tokens::Fn(Text, Tokens) -> Vec<(usize, &'static str)>`:
//!   line-numbered hits of any token in `Tokens` in code lines.
//! - `Named_Files::Fn(Dir, Names, Out)`: collects files under `Dir` whose path
//!   contains one of `Names`.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; only `//` comments are stripped.
//! - `Named_Files` skips `Target`, `node_modules` and `.git` while walking.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Named_Files;

pub mod Scan_Text;

pub mod Scan_Tokens;
