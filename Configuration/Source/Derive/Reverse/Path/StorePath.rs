//! # Derive::Reverse::Path::StorePath: the store path used to locate the Land root and the fact tree.
//!
//! ## Contract
//!
//! - `Const`: the store path used to locate the Land root and the fact tree.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Path`; the parent module owns the shared
//!   contract.

/// The store path used to locate the Land root and the fact tree.
pub(crate) const Const:&str =
	Common::Profile::Layout::Build::StoreFile::Const;
