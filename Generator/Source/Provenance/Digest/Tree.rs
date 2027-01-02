//! # Provenance::Digest::Tree: deterministic SHA-256 of files, trees and globs
//!
//! ## Contract
//!
//! - `File::Fn`, `Directory::Fn` and `Glob::Fn` delegate to `Hosted::Digest::Tree`.
//!
//! ## Limits
//!
//! - Walks regular files only; symbolic links are skipped and build/cache directories are pruned by the shared owner.

pub mod Directory;

pub mod File;

pub mod Glob;
