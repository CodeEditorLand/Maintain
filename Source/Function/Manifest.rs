//=============================================================================//
// File Path: Element/Maintain/Source/Function/Manifest.rs
//=============================================================================//
// Module: Manifest
//
// Brief Description: Read and rewrite the versions a manifest declares.
//
// WHY THIS EXISTS:
// ================
//
// Three file formats, one rule: a write touches the version string and
// nothing else. A `Cargo.toml` is edited line by line so comments, key
// order, tabs and the features list beside a version survive byte for byte;
// a `package.json` is parsed and serialised again with the indentation the
// repository already uses. Anything the editor cannot prove it understands
// is reported, never guessed at, so a pass that changed nothing never hides
// an entry it could not see.
//
// The lock file and the bare-version reader sit beside those two because
// they answer the same kind of question about the same tree: what actually
// resolved, and what plain version a requirement names.
//
// WHAT IT REFUSES:
// ================
//
// - A TOML round-trip: re-serialising a manifest would reorder and
//   reformat it, which is the one thing a version write may not do.
// - A lenient JSON parse: a JSON5 manifest is a refusal, not a rewrite.
// - A guess at a continuation line: a version that does not sit on the line
//   the scanner recorded is refused rather than searched for.
//
// Schema index: this file declares its children and holds no definition.
//=============================================================================//

/// The plain version a requirement names.
pub mod Bare;

/// Scan and rewrite the entries of a `Cargo.toml`.
pub mod Cargo;

/// Read what a `Cargo.lock` resolved, one version per name.
pub mod Lock;

/// Parse and rewrite the entries of a `package.json`.
pub mod NPM;
