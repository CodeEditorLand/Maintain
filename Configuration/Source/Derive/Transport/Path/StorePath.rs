//! # Derive::Transport::Path::StorePath: the store path used to locate the generated fact tree.
//!
//! ## Contract
//!
//! - `Const`: the store path used to locate the generated fact tree.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Path`; the parent module owns the shared
//!   contract.

/// The store path used to locate the generated fact tree.
pub(crate) const Const:&str =
	Common::Profile::Layout::Build::StoreFile::Const;
