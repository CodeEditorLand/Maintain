//! # Viewer::Document: a generated document, rendered through a Topcoat view
//!
//! ## Contract
//!
//! - `Fn(Text:&str) -> Result<String, String>`: render `Text` as a Topcoat view
//!   through `view!`, `ViewExt::single` and `ViewHandle::render`.
//! - `MUST` insert `Text` unescaped through `Unescaped::new_unchecked`
//!   (mechanism: the `view!` call; Topcoat would otherwise escape markup).
//! - `MUST` build a current-thread runtime per call through
//!   `Hosted::Execution::Runtime::Current_Thread` and drive it with
//!   `Hosted::Execution::Runtime::Block_On_Owned` (mechanism: the
//!   Hosted::Execution runtime owner), so it works from a plain `main`.
//! - Refuses a runtime build or view resolution failure as
//!   `Err(format!("document view: {Cause}"))` (mechanism: `match` on both
//!   `Result`s).
//!
//! ## Limits
//!
//! - Does not escape or validate `Text`; the caller MUST pass trusted markup
//!   (mechanism: `Unescaped::new_unchecked`).
//! - Does not support a live view; `single` resolves non-live content only.
//! - Does not own the document text; `Dockerfile` is supplied by the caller.

/// Render one document from its text.
///
/// # Errors
///
/// Returns `Err` when the current-thread runtime cannot be built or the view
/// cannot be resolved.
pub fn Fn(Text: &str) -> Result<String, String> {

	let cx = Cx::new();

	let Document = view! {
		(Unescaped::new_unchecked(Text.to_string()))
	};

	match match Hosted::Execution::Runtime::Current_Thread() {
		Ok(Runtime) => {
			Hosted::Execution::Runtime::Block_On_Owned(&Runtime, async {
				Document.single().await
			})
		},

		Err(Cause) => return Err(format!("document view: {Cause}")),
	} {
		Ok(Handle) => Ok(Handle.render(&Cx::new())),

		Err(Cause) => Err(format!("document view: {Cause}")),
	}
}

use topcoat::{
	context::Cx,
	view::{Unescaped, View, ViewExt, view},
};
