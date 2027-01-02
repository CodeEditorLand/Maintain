//! # Build::Coordinator::Plan: ordered plan, stage rows, cancellation token and invocation context
//!
//! ## Contract
//!
//! - `Struct`: ordered coordinator lifecycle plan with its `New`, `Single`,
//!   `Key` and `First_Writing_Stage` method leaves. The caller supplies the
//!   order (`Build::Order::Stages` for Legacy, the export procedure plan for
//!   Export); this type only fingerprints the stage/name/timeout rows.
//! - `Stage_Spec::Struct` with `New` and `With_Timeout`: one stage row of a
//!   `Plan` with its kind, display name and optional per-stage deadline.
//! - `Cancel_Token::Struct` with `New`, `Cancel` and `Is_Cancelled`: the
//!   cooperative cancellation flag owned by one run and handed to each stage
//!   body through `Invocation::Struct::Token`.
//! - `Invocation::Struct`: one stage invocation handed to the runner on its
//!   blocking worker thread.
//! - `Runner::Type`: the caller-supplied stage body
//!   `Fn(&Invocation) -> Result<String, String>`; the coordinator never
//!   implements a build step itself.
//!
//! ## Limits
//!
//! - Pure request vocabulary; plan ordering stays with `Build::Order` and the
//!   export procedure plan.

/// An ordered coordinator lifecycle plan. The caller supplies the order
/// (`Build::Order::Stages` for Legacy, the export procedure plan for Export);
/// this type only fingerprints the `Stage_Kind`/name/timeout rows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Struct {
	pub Stages: Vec<Stage_Spec>,
}

pub mod Cancel_Token;

pub mod First_Writing_Stage;

pub mod Invocation;

pub mod Key;

pub mod New;

pub mod Runner;

pub mod Single;

pub mod Stage_Spec;
