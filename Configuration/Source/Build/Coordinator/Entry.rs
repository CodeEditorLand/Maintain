//! # Build::Coordinator::Entry: session startup and environment opt-in gate
//!
//! ## Contract
//!
//! - `Start::Fn`: spawns one build-stage coordinator session over the system clock
//!   and a caller-supplied runner; `Sink` receives typed transition events in
//!   outbox order.
//! - `Start_With_Clock::Fn`: the same session over an injected
//!   `Hosted::Time::Clock::Clock`; every run and stage duration is a monotonic uptime
//!   delta on that clock (tests pass a `Manual_Clock`).
//! - `Gate_Env::Const`: the `LAND_REACTOR_BUILD_STAGES` environment switch for the
//!   opt-in build-stage coordinator.
//! - `Requested::Fn`: whether the opt-in coordinator is requested
//!   (`LAND_REACTOR_BUILD_STAGES` truthy: `1`, `true`, `on`, `yes` or
//!   `enabled`). Off by default, so the synchronous build pipeline stays the
//!   default path.
//! - `Launch::Fn`: private startup shared by `Start` and `Start_With_Clock`.
//!
//! ## Limits
//!
//! - `Start` requires a Tokio runtime context (it spawns the actor and the
//!   forwarding proactor), exactly like `Actor::spawn`.

pub mod Gate_Env;

pub mod Launch;

pub mod Requested;

pub mod Start;

pub mod Start_With_Clock;
