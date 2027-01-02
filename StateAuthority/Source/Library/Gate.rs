//! # StateAuthority::Gate: read-only state-authority drift gate

#[path = "Gate/Check.rs"]
pub mod Check;

#[path = "Gate/Check_Inner.rs"]
pub(crate) mod Check_Inner;
