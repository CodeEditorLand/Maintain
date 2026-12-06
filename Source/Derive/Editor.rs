//! # Derive::Editor: the editor primitive projection
//!
//! ## What this is
//!
//! The four stages of one projection: `Parse` owns the OXC arena for
//! exactly one call, `Extract` walks the program into the selected type,
//! `Lower` turns each member body into instructions or refuses it, and
//! `Project` is the owned schema all three write through.
//!
//! ## Why it exists
//!
//! The stages are separate because each has one job and one refusal. A
//! single module would have to mix an arena lifetime, a symbol selection,
//! a lowering table and a wire format in one file, and the first thing to
//! be lost would be the boundary that keeps the projection owned.
//!
//! ## What it refuses
//!
//! - A `'static` program: `Parse` hands the program to a visitor and returns
//!   owned data, so no lifetime is fabricated.
//! - A fallback arm in the lowering table: every unsupported construct is named
//!   rather than approximated.
//! - A second schema: `Project` is the only description of the wire format on
//!   this side of the boundary.
//!
//! Schema index: `Editor` declares the editor projection context.

pub mod Extract;

pub mod Lower;

pub mod Parse;

pub mod Project;
