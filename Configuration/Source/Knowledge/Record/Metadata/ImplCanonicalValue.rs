//! # Knowledge::Record::Metadata::ImplCanonicalValue: canonical value for metadata
//!
//! ## Contract
//!
//! - `impl Canonical::Value for Type`: canonicalises the metadata record in
//!   declaration order.
//!
//! ## Limits
//!
//! - Declaration order is the identity; do not reorder fields.

use Identity::Canonical;

use super::Type;

impl Canonical::Value for Type {}
