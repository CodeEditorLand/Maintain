//! # Build::Coordinator::Handle: cheap cloneable handle to one running build-stage coordinator session
//!
//! ## Contract
//!
//! - `Struct`: cheap cloneable handle to one running session; `Inner::Struct`
//!   carries the actor command port and the published view shared by clones.
//! - `Snapshot` returns the newest published session snapshot (lock-free, never
//!   awaits); `Subscribe` observes every newly published snapshot; `IsClosed`
//!   reports whether the session command port refuses new requests.
//! - `Run` runs one plan in `Run_Mode::Build`; `Run_Checked` runs one read-only
//!   check plan; `Run_In_Mode` runs one plan in an explicit mode.
//! - `Cancel` cancels one live stage operation; `Cancel_All` cancels every live
//!   stage operation; `Invalidate` supersedes the live run and returns the new
//!   session generation.
//! - `Inner::ImplDrop`: dropping the last handle sends `Shutdown` (best effort
//!   outside a Tokio runtime) so the actor drains and ends.
//!
//! ## Limits
//!
//! - `Snapshot`, `Subscribe` and `is_closed` need no runtime;
//!   `Entry::Start::Fn` requires a Tokio runtime context.

/// Cheap cloneable handle to one running build-stage coordinator session.
#[derive(Clone)]
pub struct Struct {
	pub(super) Inner: Arc<Inner::Struct>,
}

pub mod Cancel;

pub mod Cancel_All;

pub mod Invalidate;

pub mod Inner;

pub mod IsClosed;

pub mod Run;

pub mod Run_Checked;

pub mod Run_In_Mode;

pub mod Snapshot;

pub mod Subscribe;

use std::sync::Arc;
