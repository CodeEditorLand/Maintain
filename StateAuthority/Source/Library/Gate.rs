//! # StateAuthority::Gate: read-only state-authority drift gate

pub mod Check;

pub(crate) mod Check_Inner;

use crate::Gate::Check::Fn as Check;
use crate::Gate::Check_Inner::Fn as Check_Inner;
