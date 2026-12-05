//! # Eliminate::Transform: the AST inlining pipeline
//!
//! ## What this is
//!
//! Two entry points for the same decision. `Run` parses with `syn`, runs the
//! `VisitMut` eliminator, then splices only the changed byte ranges; it falls
//! back to `prettyplease` when span data is unavailable. `RunPreserve` finds
//! the same bindings and applies targeted text substitutions instead, which
//! is the default and keeps every byte outside the affected lines.
//!
//! ## Why it exists
//!
//! A binding is eligible when four independent predicates agree: it is a
//! plain identifier, it is read once, its initialiser is small and safe, and
//! no free variable it reads is moved before the use site. Each predicate is
//! its own file so a reader can check one rule at a time.
//!
//! ## What it refuses
//!
//! - A reordered pass: the order is the contract.
//! - A lost comment: the preserve path rewrites only the affected lines.
//! - A guess: `Ok(None)` means nothing was inlined, never "already clean".
//!
//! Schema index: `Transform` declares the inlining pipeline.

pub mod Candidate;

pub mod Collect;

pub mod CollectBlockPatches;

pub mod CollectInnerBlockPatches;

pub mod Count;

pub mod Inline;

pub mod Live;

pub mod Patch;

pub mod PreservePass;

pub mod Run;

pub mod RunPreserve;

pub mod Safe;

pub mod StmtNestedBlock;

pub mod StmtToText;

pub mod StmtTokensMatch;

pub mod TryBlockPreserve;

pub mod TryItemPreserve;

pub mod TryPatchSource;
