//! # Knowledge::Record::Metadata::ImplCanonicalSealed: sealed canonical marker
//!
//! ## Contract
//!
//! - `impl Canonical::sealed::Sealed for Type`: marks the metadata record as
//!   canonicalisable.
//!
//! ## Limits
//!
//! - A marker implementation only.

impl Canonical::sealed::Sealed for RecordMetadata {}

use Identity::Canonical;

use super::RecordMetadata;
