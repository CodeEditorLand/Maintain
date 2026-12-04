//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Manifest.rs
//=============================================================================//
// Module: Manifest
//
// Brief Description: One declared dependency file and the entries it holds.
//
// WHY THIS EXISTS:
// ================
//
// The update pass works on three files that mean the same thing in three
// vocabularies: a `Cargo.toml` dependency section, a `package.json`
// dependency block and a `pyproject.toml`. Discovery answers where those
// files are; this subtree answers what one of them is once it is found.
// Keeping the shapes here means the scanner, the writer and the report all
// speak one type instead of passing raw lines and parsed JSON around.
//
// WHAT IT REFUSES:
// ================
//
// - Behaviour: reading, scanning and writing live under `Function`, so no
//   value here touches the disk.
// - A resolved version: an entry carries what the file says, not what a
//   registry or the policy would prefer.
// - A fourth kind: the enum names every ecosystem the pass understands, so
//   a file it cannot classify never becomes a manifest.
//
// Schema index: this file declares its children and holds no definition.
//=============================================================================//

/// Which ecosystem owns one manifest.
pub mod Kind;

/// One manifest the policy lets the pass see.
pub mod Manifest;

/// One dependency declaration of a `Cargo.toml`.
pub mod CargoEntry;

/// One dependency declaration of a `package.json`.
pub mod NPMEntry;

/// A `Cargo.toml` split into lines and the entries found in them.
pub mod CargoFile;

/// A `package.json` as text and as parsed data.
pub mod NPMFile;
