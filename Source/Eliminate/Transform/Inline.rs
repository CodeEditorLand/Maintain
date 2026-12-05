//! # Eliminate::Transform::Inline: the AST rewriter
//!
//! ## What this is
//!
//! The `VisitMut` transformer that removes single-use bindings from the tree
//! in place, the substitution visitor it drives, and the test battery that
//! pins what it produces.
//!
//! ## Why it exists
//!
//! Rewriting the tree is the only way to reach a binding inside a nested
//! block without parsing the source twice. The splice path then diffs the
//! result against a second parse of the original text.
//!
//! ## What it refuses
//!
//! - A bottom-up reversal: inner blocks are processed first.
//! - A second substitute: the visitor stops after its first replacement.
//! - A renamed test: the battery's names are discovery identity.
//!
//! Schema index: `Inline` declares the AST rewriter.

pub mod Eliminator;

pub mod Site;

pub mod Substitute;

pub mod Substitutor;

#[cfg(test)]
pub mod Test;
