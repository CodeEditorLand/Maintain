//! # Debug: the facts a maintainer asks for when a pass misbehaves
//!
//! ## What this is
//!
//! The dump: the resolved policy, the root it resolved, the repositories of
//! the tree with the submodules each declares, and the manifest count of
//! every ecosystem.
//!
//! ## Why it exists
//!
//! Every verb reads the same four things: the resolved policy, the root it
//! resolved, the repositories of the tree and the manifests the policy lets
//! see. When one verb behaves differently from another, the first question
//! is whether those four agree with what the reader expected, and answering
//! it should not require four commands.
//!
//! ## What it refuses
//!
//! - A write: the dump reads and prints, and nothing else.
//! - A second reader: the policy comes from the policy context, the
//!   repositories from the repository context and the manifests from the
//!   policy's scope, so the dump reports what the verbs themselves see.
//! - A secret: only paths, counts and policy words are printed.
//!
//! Schema index: this file declares its children and holds no definition.

pub mod Dump;
