//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Codegen.rs
//=============================================================================//
// Module: Codegen
//
// Brief Description: The values the code generators read and write.
//
// WHY THIS EXISTS:
// ================
//
// A generator has one input and two outputs, and both are values: the
// product document it reads and rewrites, the typed identity it derives
// from that document, the routes it collects, and the files it emits.
// Naming them here means a generator prints the same list it would write,
// so `--dry-run` and the run it describes can never disagree.
//
// WHAT IT REFUSES:
// ================
//
// - Behaviour: no read, no write and no process spawn lives here.
// - A path spelling: an emit carries the file the generator resolved, so
//   no generator re-derives a location from the root.
// - A count: the values are the list, and the renderer counts it.
//
// Schema index: this file declares its children and holds no definition.
//=============================================================================//

/// The product document a generator reads and rewrites.
pub mod Product;

/// The typed identity constants the identity generator emits.
pub mod Identity;

/// One route the route-manifest generator collects.
pub mod Route;

/// One artefact a generator wrote, or would write.
pub mod Emit;

/// The closed set of code-generation operations.
pub mod Verb;
