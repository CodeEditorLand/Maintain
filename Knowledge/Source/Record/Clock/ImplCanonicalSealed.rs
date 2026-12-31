//! # Knowledge::Record::Clock::ImplCanonicalSealed: sealed canonical marker
//!
//! ## Contract
//!
//! - `impl Canonical::sealed::Sealed for Type`: marks the clock record as
//!   canonicalisable.
//!
//! ## Limits
//!
//! - A marker implementation only.

impl Canonical::sealed::Sealed for RecordClock {}

use Identity::Canonical;

use super::RecordClock;
