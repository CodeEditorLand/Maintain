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

impl Canonical::sealed::Sealed for RecordArtefact {}

use Identity::Canonical;

use super::RecordArtefact;
