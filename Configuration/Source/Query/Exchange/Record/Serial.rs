//! # Query::Exchange::Record::Serial: the staging directory counter

use std::sync::atomic::AtomicU64;

/// Counter for unique staging directory names within this process.
pub(in crate::Query::Exchange) static Static:AtomicU64 = AtomicU64::new(0);
