//! # Knowledge::Record::Artefact::ImplCanonicalSealed: sealed canonical marker
//!
//! ## Contract
//!
//! - `impl Canonical::sealed::Sealed for Type`: marks the artefact record as
//!   canonicalisable.
//!
//! ## Limits
//!
//! - A marker implementation only.

use Identity::Canonical;

use super::Type;

impl Canonical::sealed::Sealed for Type {}
