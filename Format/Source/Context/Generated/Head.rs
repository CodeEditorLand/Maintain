//! # Format::Context::Generated::Head: How much of a file's head is read before it is treated as hand-written.
//!
//! ## Contract
//!
//! - `Const`: How much of a file's head is read before it is treated as hand-written.
//!
//! ## Limits
//!
//! - One leaf of `Format::Context::Generated`; the parent module owns the shared contract.

/// How much of a file's head is read before it is treated as hand-written.
///
/// The generated Surface tiles and the fenced Markdown assets carry a
/// documented contract header before their stamp, which pushes the line past
/// 512 bytes (around 900 in the longest current tile); 8192 leaves room for a
/// longer header without turning the fence into a read of every file it
/// judges.
pub const Const:u64 = 8192;
