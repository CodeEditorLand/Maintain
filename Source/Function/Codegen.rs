//=============================================================================//
// File Path: Element/Maintain/Source/Function/Codegen.rs
//=============================================================================//
// Module: Codegen
//
// Brief Description: The behaviour behind each code-generation verb.
//
// WHY THIS EXISTS:
// ================
//
// A generator is a decision about one tree, and every one of them needs the
// same two things: the root, and the answer to whether this run may write.
// Putting the dispatch in one place means `--dry-run` is honoured once for
// every generator instead of being re-implemented per generator, and a new
// generator is one arm the compiler insists on rather than a second entry
// point.
//
// WHAT IT REFUSES:
// ================
//
// - Its own root: the caller resolves it, so every generator reads the same
//   one.
// - A dry run that writes: every arm that would write returns before the
//   write when the flag is set.
// - A second spawn site: every program below reaches `Function::Command`.
//
// Schema index: this file declares its children and holds no definition.
//=============================================================================//

/// Emit the typed identity and fan the product document out.
pub mod Identity;

/// Merge the `Product*` variables into `product.json`.
pub mod Product;

/// Emit the three-tier route manifest and its coverage report.
pub mod RouteManifest;

/// The `codegen` verb: one generator over the whole tree.
pub mod Run;

/// Render the artefacts a generator wrote, or would write.
pub mod Show;

/// Emit the handler registry and the Sky channel mirror.
pub mod Sync;
