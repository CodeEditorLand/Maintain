//! # Knowledge::Record::Artefact::ImplCanonicalValue: canonical value for artefacts
//!
//! ## Contract
//!
//! - `impl Canonical::Value for Type`: canonicalises the artefact record in
//!   declaration order.
//!
//! ## Limits
//!
//! - Declaration order is the identity; do not reorder fields.

impl Canonical::Value for Type {}

use Identity::Canonical;

use super::Type;
