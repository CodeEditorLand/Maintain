//! # Knowledge::Record::Receipt::ImplCanonicalValue: canonical value for receipts
//!
//! ## Contract
//!
//! - `impl Canonical::Value for Type`: canonicalises the receipt record in
//!   declaration order.
//!
//! ## Limits
//!
//! - Declaration order is the identity; do not reorder fields.

use Identity::Canonical;

use super::Type;

impl Canonical::Value for Type {}
