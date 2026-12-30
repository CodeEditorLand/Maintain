//! # Boundary::Scan: line scans and file collection for the boundary gate
//!
//! ## Contract
//!
//! - Declares `Boundary_Rule_File`, `Facades_Of`, `Named_Files`, `Scan_Text`
//!   and `Scan_Tokens`.
//! - `Boundary_Rule_File::Fn(Relative) -> bool`: whether a `/`-separated
//!   relative path is a `Boundary.rs` rule file or lies under a `Boundary`
//!   directory.
//! - `Facades_Of::Fn(Text) -> Vec<(usize, String)>`: cross-plane `pub use`
//!   facade lines; delegates to `Common::Boundary::Scan::Facades_Of::Fn`.
//! - `Scan_Text::Fn(Text) -> Vec<(usize, &'static str)>`: line-numbered hits of
//!   a forbidden token in code lines; `//` comments are not facts and tokens
//!   match only as whole file-name tokens.
//! - `Scan_Tokens::Fn(Text, Tokens) -> Vec<(usize, &'static str)>`:
//!   line-numbered hits of any token in `Tokens` in code lines; whole
//!   file-name tokens only.
//! - `Named_Files::Fn(Directory, Names, Out)`: collects files under `Directory`
//!   whose path contains one of `Names`.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; only `//` comments are stripped.
//! - `Named_Files` skips `Target`, `node_modules` and `.git` while walking.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Boundary_Rule_File;

pub mod Facades_Of;

pub mod Named_Files;

pub mod Scan_Text;

pub mod Scan_Tokens;
