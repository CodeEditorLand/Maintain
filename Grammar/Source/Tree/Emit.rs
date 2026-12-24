//! # Grammar::Tree::Emit: the `ModuleTree!` expansion
//!
//! ## Contract
//!
//! - `EmitModuleTree::Fn`, `ExpandModuleTree::Fn`, `Entry::Fn`: render the
//!   derived module tree and expand one `ModuleTree!` declaration.
//!
//! ## Limits
//!
//! - One category router of `Grammar::Tree`; each leaf owns one function.

pub(crate) mod EmitModuleTree;

pub(crate) mod Entry;

pub(crate) mod ExpandModuleTree;
