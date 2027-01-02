//! # Build::Coordinator::Session::Owner::Stage: stage start and stage failure transitions
//!
//! ## Contract
//!
//! - `Fail_Stage`: marks the current stage in a non-completed terminal state,
//!   skips every later pending stage and returns the skipped count.
//! - `Start_Current`: starts the current stage of the active run, or finishes the
//!   run when every stage completed.
//!
//! ## Limits
//!
//! - Stage bodies run on blocking worker threads through `Operations`; the owner
//!   only submits, records and advances.

pub mod Fail_Stage;

pub mod Start_Current;
