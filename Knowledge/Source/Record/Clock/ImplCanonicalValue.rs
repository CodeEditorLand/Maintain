//! # Knowledge::Record::Clock::ImplCanonicalValue: canonical value for clock records
//!
//! ## Contract
//!
//! - `impl Canonical::Value for Type`: canonicalises the clock record in
//!   declaration order.
//!
//! ## Limits
//!
//! - Declaration order is the identity; do not reorder fields.

impl Canonical::Value for RecordClock {}

use Identity::Canonical;

use super::RecordClock;
