//! # Repository::Scope: the repositories one invocation covers
//!
//! ## What this is
//!
//! The answer to "which repositories does this operation act on": the one the
//! working directory is in, or - when `--Tree` is passed - the Land root and
//! every initialised submodule below it.
//!
//! ## Why it exists
//!
//! A repository verb writes a repository's own state: an index, a ref, a
//! config key. Those writes belong to the repository that owns them, so the
//! default scope is one repository, and asking for the whole tree is an
//! explicit choice. Before this module the only scope was the tree, which is
//! how a commit in Land came to stage a gitlink in Element.
//!
//! ## What it refuses
//!
//! - An implicit tree: a verb that acts on every repository says so with
//!   `--Tree`, and the header of a verb that cannot be scoped says why.
//! - A second walk: the whole-tree answer is `Tree::Fn`, unchanged.
//!
//! Implementation detail: `Fn` is the only function here.

use std::path::Path;

use crate::Runtime::Error::Result::Type;

/// The repositories `Tree` asks for: the tree, or the one that owns `Root`.
pub fn Fn(Root:&Path, Tree:bool) -> Type<Vec<crate::Repository::Struct>> {
	match Tree {
		true => crate::Repository::Tree::Fn(Root),

		false => Ok(vec![crate::Repository::Open::Fn(Root)?]),
	}
}
