//! # Derive: one upstream module into the behavioural IR
//!
//! ## What this is
//!
//! The projection context: `Editor` parses a selected TypeScript module,
//! extracts the named class into owned facts, lowers each member body into
//! instructions or refuses it by name, and writes the result as a plan
//! file. `Run` is the verb body that does one projection end to end.
//!
//! ## Why it exists
//!
//! A consumer in another Element has to be rebuilt from upstream
//! behaviour without ever learning TypeScript. That is only possible if
//! something upstream of it owns the parse, the selection and the type
//! mapping, and hands over data that outlives the parse. This context is
//! that something, and it is the only place in the tree that names OXC for
//! this purpose.
//!
//! ## What it refuses
//!
//! - A borrowed fact: the projection is owned, so no arena escapes.
//! - A guessed lowering: a construct outside the vocabulary refuses with a
//!   reason, and the member keeps its place in the projection.
//! - A silent success: every projection carries counts and notes, so a reader
//!   can see how much of the module was actually realised.
//!
//! Schema index: `Derive` declares the projection context of the crate.

pub mod Channel;

pub mod Command;

pub mod Editor;

pub mod Diff;

pub mod IPC;

pub mod Registration;

pub mod Run;

pub mod Runtime;

pub mod Track;
