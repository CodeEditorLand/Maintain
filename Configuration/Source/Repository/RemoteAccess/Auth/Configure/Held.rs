//! # Repository::RemoteAccess::Auth::Configure::Held: the URL the fork remote already holds
//!
//! ## Contract
//!
//! - `Fn(Handle) -> Option<String>`: returns the URL of the first of `Source`
//!   and `origin` that carries one.
//! - `MUST` prefer `Source` over `origin` (mechanism: array order with
//!   `find_map`).
//!
//! ## Limits
//!
//! - Does not validate the URL; it returns the remote's stored URL.
//! - Returns `None` when neither remote has a URL (mechanism: `Option`).

/// The URL the fork remote currently holds, from `Source` or `origin`.
pub fn Fn(Handle:&git2::Repository) -> Option<String> {

	["Source", "origin"].iter().find_map(|Name| {
		crate::Repository::RemoteAccess::Access::Remote::URL::Fn(Handle, Name)
	})
}
