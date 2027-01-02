//! # Build::Coordinator::Session: single-owner actor state, operation forwarding and completion folding
//!
//! ## Contract
//!
//! - `Run_State::Struct` and `Run_State::View::Fn`: state of one active run owned
//!   by the session actor and its immutable `Run_View::Struct` projection.
//! - `Actor_Slot::Type` and `Slot_Lock::Fn`: the shared actor-handle slot and its
//!   poison-tolerant lock used by startup and shutdown.
//! - `Mark_Skipped::Fn`: marks every still-pending stage from an index onward
//!   `Skipped` and returns how many were marked.
//! - `Forward::Struct` and `Forward::ImplProactor`: the
//!   `Reactor::Actor::Proactor` that forwards `Operations` completions into the
//!   session actor's bounded mailbox.
//! - `Owner::Struct`: the single owner of build-stage session state; its leaves
//!   hold the published view and ledger (`View`), command admission and
//!   cancellation (`Command`), stage start/failure (`Stage`), run settlement
//!   (`Settlement`), completion folding (`Completion`) and the reactor trait
//!   implementation (`ImplReactor`).
//!
//! ## Limits
//!
//! - One owner mutates all session state; readers only see the published snapshot.
//!   Stage bodies run on blocking worker threads through `Operations`, never on
//!   the actor task.

pub mod Actor_Slot;

pub mod Forward;

pub mod Mark_Skipped;

pub mod Owner;

pub mod Run_State;

pub mod Slot_Lock;
