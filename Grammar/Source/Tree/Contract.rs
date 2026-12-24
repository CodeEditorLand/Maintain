//! # Grammar::Tree::Contract: the `ModuleTree!` declaration and tree model
//!
//! ## Contract
//!
//! - `ModuleTreeDecl::Struct`, `TreeDirectory::Struct`: the `ModuleTree!`
//!   declaration and one derived directory node.
//!
//! ## Limits
//!
//! - One category router of `Grammar::Tree`; each leaf owns one type.

pub(crate) mod ModuleTreeDecl;

pub(crate) mod TreeDirectory;
