//! # Scenario::Assertion::Resolve_Path: one public assertion leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Resolve_Path` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Resolves one JSON path to an owned value.
pub fn Fn(Root: &Value, Path: &str) -> Option<Value> {
	let Trimmed = Path.trim();

	if Trimmed.is_empty() || Trimmed == "$" {
		return Some(Root.clone());
	}

	if Trimmed.starts_with('/') {
		return Root.pointer(Trimmed).cloned();
	}

	let Body = Trimmed
		.strip_prefix("$.")
		.or_else(|| Trimmed.strip_prefix('$'))
		.unwrap_or(Trimmed);

	let mut Current = Root.clone();

	for Segment in Split_Path(Body) {
		if Segment.is_empty() {
			continue;
		}

		let (Name, Selectors) = Parse_Segment(&Segment)?;

		if !Name.is_empty() {
			let Value::Object(Map) = &Current else {
				return None;
			};

			Current = Map.get(&Name)?.clone();
		}

		for Selector in Selectors {
			match Selector {
				Selector::Index(Index) => {
					let Value::Array(Items) = &Current else {
						return None;
					};

					Current = Items.get(Index)?.clone();
				},

				Selector::Filter { Key, Expected } => {
					let Value::Array(Items) = &Current else {
						return None;
					};

					let Matches: Vec<Value> = Items
						.iter()
						.filter(|Item| Match_Selector(Item, &Key, &Expected))
						.cloned()
						.collect();

					Current = Value::Array(Matches);
				},
			}
		}
	}

	Some(Current)
}


use serde_json::Value;

use super::Split_Path::Fn as Split_Path;
use super::Parse_Segment::Fn as Parse_Segment;
use super::Match_Selector::Fn as Match_Selector;
use super::Selector::Enum as Selector;
