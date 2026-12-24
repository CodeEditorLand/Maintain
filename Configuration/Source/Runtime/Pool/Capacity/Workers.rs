//! # Runtime::Pool::Capacity::Workers: how many workers this run may start

use super::Limit;

/// How many workers this run may start.
///
/// Public because the work-stealing walk sizes its deques from the same
/// number, so one environment variable bounds the pools.
pub fn Fn() -> usize { Limit::Fn() }
