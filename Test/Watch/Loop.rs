//! # Test::Watch::Loop: watch loop event, pump and disposal cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `LoopForwardsEventsRejectsStaleTicksAndFlushesThePlan`,
//!   `LoopPumpAgesEventsIntoReadyBatchAndDisposesClosed`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Loop/LoopForwardsEventsRejectsStaleTicksAndFlushesThePlan.rs"]
pub mod LoopForwardsEventsRejectsStaleTicksAndFlushesThePlan;

#[path = "Loop/LoopPumpAgesEventsIntoReadyBatchAndDisposesClosed.rs"]
pub mod LoopPumpAgesEventsIntoReadyBatchAndDisposesClosed;
