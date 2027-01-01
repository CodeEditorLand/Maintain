//! # Verify::Replay::Cap: the divergence cap
//!
//! ## Contract
//!
//! - `Const:usize`: how many divergences are recorded before the report stops
//!   collecting them.
//!
//! ## Limits
//!
//! - A constant; `Fn::Fn` breaks at it and sets `Truncated`.

/// How many divergences are recorded before the report stops collecting
/// them.
pub const Const: usize = 50;
