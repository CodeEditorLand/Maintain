//! # ToolsCore::BuildConfig::ContainsKey: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::ContainsKey` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Whether `Value` has a table key `Key` anywhere below it.
pub(super) fn Fn(Value: &toml::Value, Key: &str) -> bool {
	match Value {
		toml::Value::Table(Table) => {
			Table.iter().any(|(Name, Child)| {
				Name.as_str() == Key || ContainsKey(Child, Key)
			})
		},

		toml::Value::Array(Items) => {
			Items.iter().any(|Child| ContainsKey(Child, Key))
		},

		_ => false,
	}
}


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
