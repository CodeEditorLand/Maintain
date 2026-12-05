//=============================================================================//
// File Path: Element/Maintain/Source/Function/Codegen/Show.rs
//=============================================================================//
// Module: Show
//
// Brief Description: Render the artefacts a generator wrote, or would write.
//
// WHY THIS EXISTS:
// ================
//
// `--dry-run` exists so the list can be read without being worked through,
// and that only holds if the printed list is the list the run would write.
// The renderer therefore derives every line from the `Emit` values: the
// class of artefact, the path, and whether its bytes changed. A reader can
// run the same command without the flag and see the same set under the same
// classes.
//
// WHAT IT REFUSES:
// ================
//
// - A summary instead of the rows: every artefact is named, so a total can
//   never hide one.
// - A second name table: the class a line prints is the class the caller
//   passed, so the dry run and the real run cannot drift apart.
// - A judgement: the rendering reports the run, it never re-decides it.
//=============================================================================//

use crate::Interface::Codegen::Emit::Emit;

/// Render one class of artefact as the lines the verb prints.
pub fn Fn(Class:&str, Emits:&[Emit]) {
	for Each in Emits {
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
