//! # Viewer::Document: a generated document, rendered through a Topcoat view
//!
//! ## What this is
//!
//! One function: a document's text goes in as a view, and the view is rendered
//! to a `String` by Topcoat's own pipeline - `view!` builds the tree,
//! `ViewExt::single` resolves its non-live content, and `ViewHandle::render`
//! is the string that comes out.
//!
//! ## Why it exists
//!
//! The module is named for what it does, not for the one file that uses it
//! today: `Dockerfile` is the document, `Container/ConsoleViewer.Dockerfile` is
//! the artefact, and this is the seam between them. A reader looking for the
//! Dockerfile should find the document, not a Rust file wearing its name.
//!
//! ## What it refuses
//!
//! - A live view: `single` panics on one, and these documents never stream.
//! - A runtime of its own: the render builds a current-thread runtime for one
//!   document, so it works from a plain `main` and spawns no pool.
//! - A silent error: a view failure is returned as the cause, never an empty
//!   document.
//!
//! ## What the caller owes it
//!
//! The text enters through `Unescaped::new_unchecked` - the one door the view
//! layer leaves open for text that is trusted markup by construction - because
//! Topcoat escapes interpolated values by default, which is right for a page
//! and wrong for a container build file whose `>` and `<` and `&` are
//! instructions. The text comes from our own document, carried by
//! `include_str!`, so nothing user-supplied reaches this path.

use topcoat::{
	context::Cx,
	view::{Unescaped, View, ViewExt, view},
};

/// Render one document from its text.
pub fn Fn(Text:&str) -> Result<String, String> {
	let cx = Cx::new();

	let Document = view! {
		(Unescaped::new_unchecked(Text.to_string()))
	};

	let Done = match tokio::runtime::Builder::new_current_thread().build() {
		Ok(Runtime) => Runtime.block_on(async { Document.single().await }),

		Err(Cause) => return Err(format!("document view: {Cause}")),
	};

	match Done {
		Ok(Handle) => Ok(Handle.render(&Cx::new())),

		Err(Cause) => Err(format!("document view: {Cause}")),
	}
}
