//! # Eliminate::Transform: the inlining pipeline
//!
//! ## What this is
//!
//! Two entry points for the same decision. `Run` parses with `syn`, runs the
//! `VisitMut` rewriter and renders the canonical file with `prettyplease`.
//! `Preserve` finds the same bindings and applies span-located byte edits
//! instead, which is the default and keeps every byte outside the affected
//! ranges.
//!
//! ## Why it exists
//!
//! A binding is eligible when four independent predicates agree: it is a
//! plain identifier, it is read once, its initialiser is small and safe, and
//! no free variable it reads is moved before the use site. `Eligible` states
//! that decision once so both entry points inline the same set, and `Find`
//! and `Rewrite` walk the same shapes - paths, macro token streams,
//! shadowing blocks and closure parameters - so the two paths agree on where
//! the read sits.
//!
//! ## What it refuses
//!
//! - A reordered pass: the order is the contract.
//! - A lost comment: the preserve path edits only the affected ranges.
//! - A guess: `Ok(None)` means nothing was inlined, never "already clean".
//!
//! Schema index: `Transform` declares the inlining pipeline.

pub mod Candidate;

pub mod Collect;

pub mod Count;

pub mod Edit;

pub mod Eligible;

pub mod Find;

pub mod Live;

pub mod Paren;

pub mod Preserve;

pub mod PreservePass;

pub mod Rewrite;

pub mod Run;

pub mod Safe;

pub mod Site;

pub mod Span;

#[cfg(test)]
pub mod Test;
