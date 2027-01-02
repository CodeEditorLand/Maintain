//! # FeatureCore::Registry::Feature::Features: every declared feature, once
//!
//! ## Contract
//!
//! - `Fn`: the feature table accessor.
//!
//! ## Limits
//!
//! - Pure lookup over the canonical feature table.

/// Every declared feature, once.
pub fn Fn() -> &'static [FeatureRow] { super::Table::List::Const }

use crate::Model::FeatureRow;
