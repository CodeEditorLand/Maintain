//! # Oracle::Origin::Git: a source pinned to a Git commit
//!
//! ## Contract
//!
//! - `Struct`: a pinned commit: these bytes belong to that revision because Git
//!   says so; `Open` opens one commit and `ImplSource` reads its tree.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Origin`; the parent module owns the shared contract.

pub mod ImplSource;

pub mod Open;

/// A pinned commit: these bytes belong to that revision because Git says so.
///
/// This is the source that turns a revision in the evidence from a claim into a
/// fact. `Working` exists for a developer scan; `Git` exists for a
/// construction, where reading whatever happens to be on disk would make the
/// observation depend on state the pin does not name.
pub struct Struct {

	Repository:git2::Repository,

	Revision:String,

	Tree:git2::Oid,
}
