//! # Template::Render: one Topcoat view, resolved to its text
//!
//! ## Contract
//!
//! - `Fn(<Content>) -> Result<String, String>`: resolves one non-live view with
//!   `ViewExt::single` on a current-thread Tokio runtime and returns the text
//!   `ViewHandle::render` produces.
//! - `MUST` return a view failure as `Err` naming the cause, never an empty
//!   string (mechanism: `Result` and `match`).
//! - `MUST` build a current-thread runtime for one view, so it works from a
//!   plain `main` and spawns no pool (mechanism:
//!   `Builder::new_current_thread`).
//!
//! ## Limits
//!
//! - Does not stream or support a live view; only non-live content is resolved.
//! - Does not reuse a runtime across calls; each call builds its own.
//! - Does not add a runtime error context beyond the `template view:` prefix.

use topcoat::{
	context::Cx,
	view::{View, ViewExt},
};

/// Resolve one non-live view to the text Topcoat renders for it.
///
/// # Errors
///
/// Returns `Err` when the current-thread runtime cannot be built or when the
/// view fails to resolve.
pub fn Fn<Content:View>(Content:Content) -> Result<String, String> {

	let Runtime = M!(Take_Ok_Or(
		tokio::runtime::Builder::new_current_thread().build(),

		Each,

		Cause,

		return Err(format!("template view: {Cause}"))
	));

	let Done = Runtime.block_on(async { Content.single().await });

	match Done {
		Ok(Handle) => Ok(Handle.render(&Cx::new())),

		Err(Cause) => Err(format!("template view: {Cause}")),
	}
}
