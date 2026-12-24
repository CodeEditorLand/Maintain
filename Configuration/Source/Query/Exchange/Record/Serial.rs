//! # Query::Exchange::Record::Serial: the staging directory counter

/// Counter for unique staging directory names within this process.
pub(in crate::Query::Exchange) static Static:AtomicU64 = AtomicU64::new(0);

use std::sync::atomic::AtomicU64;
