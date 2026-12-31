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

impl Canonical::Value for RecordMetadata {}

use Identity::Canonical;

use super::RecordMetadata;
