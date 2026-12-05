//=============================================================================//
// File Path: Element/Maintain/Source/Function/Debug.rs
//=============================================================================//
// Module: Debug
//
// Brief Description: The facts a maintainer asks for when a pass misbehaves.
//
// WHY THIS EXISTS:
// ================
//
// Every verb reads the same four things: the resolved policy, the root it
// resolved, the repositories of the tree and the manifests the policy lets
// see. When one verb behaves differently from another, the first question
// is whether those four agree with what the reader expected, and answering
// it should not require four commands.
//
// WHAT IT REFUSES:
// ================
//
// - A write: the dump reads and prints, and nothing else.
// - A second reader: the policy comes from `Policy`, the repositories from
//   `Git::Tree` and the manifests from `Scope`, so the dump reports what
//   the verbs themselves see.
// - A secret: only paths, counts and policy words are printed.
//
// Schema index: this file declares its children and holds no definition.
//=============================================================================//

/// Print the policy, the root, the repositories and the manifest counts.
pub mod Dump;
