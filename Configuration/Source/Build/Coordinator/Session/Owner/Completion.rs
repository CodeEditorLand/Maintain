//! # Build::Coordinator::Session::Owner::Completion: folding settled Operations outcomes into the live stage
//!
//! ## Contract
//!
//! - `On_Completed`: applies one `Operations` settlement to the live stage; stale
//!   completions (wrong key or wrong generation) are recorded and never applied.
//!
//! ## Limits
//!
//! - Late completions for superseded work are recorded as stale, never applied.

pub mod On_Completed;
