//! # Oracle::Origin: where a corpus's bytes come from
//!
//! ## Contract
//!
//! - `Source::OriginSourceTrait`, `Working::OriginWorking`, `Git::OriginGit`
//!   and `Collect::Fn`: the pinned-source contract, its working-tree and Git
//!   implementations and the Git blob collector.
//!
//! ## Limits
//!
//! - One category router of `Oracle`; each leaf owns one item.

pub mod Collect;

pub mod Git;

pub mod Source;

pub mod Working;
