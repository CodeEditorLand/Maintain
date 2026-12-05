//=============================================================================//
// File Path: Element/Maintain/Source/Function/List.rs
//=============================================================================//
// Module: List
//
// Brief Description: The inventory of every manifest the policy lets see.
//
// WHY THIS EXISTS:
// ================
//
// Discovery already answers where the manifests are, and each manifest
// answers what it calls itself. The inventory is those two answers joined
// into one table, so a maintainer reads the whole tree's names and versions
// without opening a file, and a count can never disagree with the rows.
//
// WHAT IT REFUSES:
// ================
//
// - A second walk: the manifests come from `Scope`, so the inventory sees
//   exactly what the update pass sees.
// - A second scanner: the entries of a manifest belong to `Manifest`; this
//   family reads only the two keys a package declares about itself.
// - A write: the inventory reads and prints.
//
// Schema index: this file declares its children and holds no definition.
//=============================================================================//

/// Every crate and package, with the name and version it declares.
pub mod Manifests;
