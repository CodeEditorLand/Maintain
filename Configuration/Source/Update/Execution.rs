//! # Update::Execution: carry out, run and render an update plan
//!
//! ## Contract
//!
//! - `Schema index`: declares `Apply` (carry out a plan, in order, once),
//!   `Run` (the `Update` verb, one intent over the whole tree) and `Show`
//!   (render a plan as the lines the verb prints).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Apply;

pub mod Run;

pub mod Show;
