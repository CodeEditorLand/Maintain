//! # Codegen::Engine::Show: render the artefacts a generator wrote or would write
//!
//! ## Contract
//!
//! - `Fn(Class:&str, Emits:&[Emit::Struct]) -> bool`: print one tab-separated
//!   line per emit with the class, path and `changed`/`unchanged`, and return
//!   whether any emit changed.
//! - `MUST` name every emit in the slice (mechanism: loop over `Emits`).
//! - `MUST NOT` re-decide a change; it reads `Emit::Struct::Changed`
//!   (mechanism: field read).
//!
//! ## Limits
//!
//! - Does not write, compare or sort artefacts; it renders the given slice in
//!   order.
//! - Does not summarise or hide a row.
//!
//! Because: `--DryRun` is only useful if the printed list is the list the
//! run would write, so every line comes from the `Emit` values.

/// Render one class of artefact as the lines the verb prints.
///
/// Returns whether any artefact in this class would have changed. The answer is
/// a **value**, not a process-global: a generator that runs concurrently with
/// another must not be able to reset the other's observation, and the caller
/// must not depend on the order in which classes were rendered.
pub fn Fn(Class:&str, Emits:&[Emit::Struct::EngineEmit]) -> bool {

	let mut Changed = false;

	for Each in Emits {
		if Each.Changed {
			Changed = true;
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

	Changed
}

use crate::Codegen::Engine::Emit;
