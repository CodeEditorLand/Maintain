//! # Codegen::Show: render the artefacts a generator wrote or would write
//!
//! ## What this is
//!
//! The renderer: one class of artefact, then one line per `Emit` naming the
//! path and whether its bytes changed.
//!
//! ## Why it exists
//!
//! `--DryRun` exists so the list can be read without being worked through,
//! and that only holds if the printed list is the list the run would write.
//! The renderer therefore derives every line from the `Emit` values: the
//! class of artefact, the path, and whether its bytes changed. A reader can
//! run the same command without the flag and see the same set under the same
//! classes.
//!
//! ## What it refuses
//!
//! - A summary instead of the rows: every artefact is named, so a total can
//!   never hide one.
//! - A second name table: the class a line prints is the class the caller
//!   passed, so the dry run and the real run cannot drift apart.
//! - A judgement: the rendering reports the run, it never re-decides it.

use crate::Codegen::Emit;

use std::sync::atomic::{AtomicBool, Ordering};

/// Whether any artefact rendered since the last reset would have changed.
///
/// `--check` is the reason this exists: the answer is already computed per
/// artefact and printed, but a caller that wants to gate a build on it needs
/// the answer, not the line. Recording it here means the four generators do
/// not each have to grow a return value for it.
static ANY_CHANGED:AtomicBool = AtomicBool::new(false);

/// Forget what earlier renders in this process saw.
pub fn Reset() {
	ANY_CHANGED.store(false, Ordering::Relaxed);
}

/// Whether any artefact rendered since the last [`Reset`] would have changed.
pub fn Changed() -> bool {
	ANY_CHANGED.load(Ordering::Relaxed)
}

/// Render one class of artefact as the lines the verb prints.
pub fn Fn(Class:&str, Emits:&[Emit::Struct]) {
	for Each in Emits {
		if Each.Changed {
			ANY_CHANGED.store(true, Ordering::Relaxed);
		}

		println!(
			"{}\t{}\t{}",
			Class,
			Each.Path.display(),
			match Each.Changed {
				true => "changed",
				false => "unchanged",
			}
		);
	}
}
