//! # Repository::GitHub: the one `gh` command seam
//!
//! ## What this is
//!
//! The relation between a `gh` argument list and the one verdict a verb
//! reports: success, or the exit code that refused it.
//!
//! ## Why it exists
//!
//! `Rename` and `Default` each carried an identical copy of the invocation,
//! and `Setting` carried a third that built its own arguments. One seam
//! means every GitHub call spawns the same program with the same closed
//! stdin, and a refusal reads the same way whichever verb made it.
//!
//! ## What it refuses
//!
//! - A shell: the arguments are a list.
//! - A swallowed exit code: a non-zero exit is the verb's error, not a
//!   warning.
//!
//! Schema index: `GitHub` declares the seam and its one relation.

pub mod API;
