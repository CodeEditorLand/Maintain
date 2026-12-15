//! # Template::Render: one Topcoat view, resolved to its text
//!
//! ## What this is
//!
//! One function: a view goes in, and the string Topcoat renders for it comes
//! out - `view!` builds the tree, `ViewExt::single` resolves its non-live
//! content, and `ViewHandle::render` is the text.
//!
//! ## Why it exists
//!
//! Every template and every layout ends at the same pipeline, so a rendered
//! card, a rendered index and a rendered HTML page cannot disagree about how a
//! view becomes bytes. It is the same seam `Viewer::Document` uses, lifted out
//! of that one caller so the template context owns it.
//!
//! ## What it refuses
//!
//! - A live view: `single` panics on one, and a template never streams.
//! - A runtime of its own: the render builds a current-thread runtime for one
//!   view, so it works from a plain `main` and spawns no pool.
//! - A silent error: a view failure is returned as the cause, never an empty
//!   string.

use topcoat::{
	context::Cx,
	view::{View, ViewExt},
};

/// Resolve one non-live view to the text Topcoat renders for it.
pub fn Fn<Content:View>(Content:Content) -> Result<String, String> {
	let Runtime = match tokio::runtime::Builder::new_current_thread().build() {
		Ok(Each) => Each,

		Err(Cause) => return Err(format!("template view: {Cause}")),
	};

	let Done = Runtime.block_on(async { Content.single().await });

	match Done {
		Ok(Handle) => Ok(Handle.render(&Cx::new())),

		Err(Cause) => Err(format!("template view: {Cause}")),
	}
}
