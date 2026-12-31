//! # Knowledge::Record::Receipt::ImplCanonicalSealed: sealed canonical marker
//!
//! ## Contract
//!
//! - `impl Canonical::sealed::Sealed for Type`: marks the receipt record as
//!   canonicalisable.
//!
//! ## Limits
//!
//! - A marker implementation only.

impl Canonical::sealed::Sealed for RecordReceipt {}

use Identity::Canonical;

use super::RecordReceipt;
