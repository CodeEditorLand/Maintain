//! # Build::Coordinator::Protocol: typed session commands and transition events
//!
//! ## Contract
//!
//! - `Event::Enum`: typed transition vocabulary emitted through the actor outbox
//!   (`Run_Started`, `Stage_Started`, `Stage_Settled`, `Run_Settled`,
//!   `Coalesced`, `Rejected`, `Stale`, `Invalidated`, `Shutdown`) in
//!   transition order.
//! - `Command::Enum`: typed commands accepted by the session actor (`Run`,
//!   `Cancel`, `Cancel_All`, `Invalidate`, the internal `Completed`
//!   completion and `Shutdown`); each caller request carries its typed oneshot
//!   reply.
//!
//! ## Limits
//!
//! - The actor loop never blocks; every command is handled synchronously and
//!   stage bodies run on blocking worker threads through `Operations`.

pub mod Command;

pub mod Event;
