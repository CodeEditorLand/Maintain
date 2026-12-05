//! # Integration: what an integration decision reads before it merges
//!
//! ## What this is
//!
//! The branch state of every repository in the tree, printed one block per
//! repository: the branch, its upstream, the distance to it, and how much
//! uncommitted work is in the way.
//!
//! ## Why it exists
//!
//! Integrating a tree of repositories is a decision a person makes: which
//! branch each repository is on, what it tracks, how far it has drifted from
//! that, and how much uncommitted work sits in the way. Reading those facts
//! is mechanical, and doing it by hand before every merge is how a
//! repository gets merged from the wrong branch.
//!
//! ## What it refuses
//!
//! - A merge: the plan names the state and never moves a reference, so the
//!   decision stays the owner's.
//! - A push: nothing here writes to a remote.
//! - A second walk: the repositories come from the repository context, so
//!   this family cannot disagree with `repository status` about what the
//!   tree contains.
//!
//! Schema index: this file declares its children and holds no definition.

pub mod Plan;
