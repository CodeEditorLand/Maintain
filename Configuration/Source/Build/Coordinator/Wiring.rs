//! # Build::Coordinator::Wiring: real export hook and legacy profile sequences through one session
//!
//! ## Contract
//!
//! - `Run_Export::Fn`: runs the real export hook plan (`resolve`, `derive`,
//!   `compile`, `stage`, `build`, `package`, `verify`, `settle`) through one
//!   session and folds each hook through `Store::Workflow::Procedure::Advance`
//!   exactly like `Build::Driver::Procedure::Run`.
//! - `Run_Legacy::Fn`: runs the real legacy profile sequence
//!   `Prepare -> Execute -> Size -> Package` through one session; the package stage
//!   is a no-op unless `Request.Requested` is true.
//! - Both return `None` when already inside a Tokio runtime or when the
//!   current-thread runtime cannot be built, so the caller falls back to the
//!   synchronous path.
//!
//! ## Limits
//!
//! - `Run_Export` and `Run_Legacy` build a current-thread runtime per call and
//!   are single-flight owners only for callers that share one `Handle`. A
//!   long-lived consumer should keep one `Handle` and call `Handle::Run`.
//! - `Run_Legacy` preserves the original typed
//!   `Generator::Runtime::Error::Enum` of a failing `Prepare`/`Execute` stage
//!   through a private error slot; only coordinator-generated refusals (cancel,
//!   timeout, invalidation, admission) surface as `Enum::Refused`. `Run_Export`
//!   already returns `String` errors, so its error text is unchanged.

pub mod Run_Export;

pub mod Run_Legacy;
