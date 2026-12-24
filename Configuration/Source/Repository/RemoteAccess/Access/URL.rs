//! # Repository::RemoteAccess::Access::URL: the one GitHub spelling this tree uses
//!
//! ## Contract
//!
//! - `Schema index:` declares the URL relation: `Normalise` rewrites any GitHub
//!   URL form to the canonical `ssh://git@github.com/<owner>/<repo>.git`
//!   spelling and `Slug` extracts the `owner/repository` pair of the `Source`
//!   remote.
//! - `MUST` classify every GitHub URL the same way whichever verb reads it
//!   (mechanism: `Normalise::Fn` is the one rewrite).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Normalise` and `Slug` own the
//!   URL rules.
//! - Does not handle a non-GitHub URL: `Normalise::Fn` returns `None` and the
//!   caller decides.
//!
//! Because: `Configure` and `Transport` both rewrite GitHub remotes, and one
//! rule means they agree about what "already correct" means.

pub mod Normalise;

pub mod Slug;
