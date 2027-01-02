//! # Scenario::Assertion::Evaluate_Rule: one helper leaf of the assertion evaluator
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Evaluate_Rule` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Evaluates one assertion rule against the observation.
pub(super) fn Fn(
	Actual: &Value,
	Rule: &Assertion,
) -> (Value, Value, bool, String) {
	match Rule {
		Assertion::Equal { Path, Expected, .. } => {
			let Observed = Resolve_Optional(Actual, Path.as_deref());

			let Pass = Observed
				.as_ref()
				.map(|Value| Value == Expected)
				.unwrap_or(false);

			let Observed_Value = Observed.clone().unwrap_or(Value::Null);

			let Message = if Pass {
				format!("equal at {}", Path.as_deref().unwrap_or("$"))
			} else if Observed.is_none() {
				format!(
					"path `{}` not resolved",
					Path.as_deref().unwrap_or("$")
				)
			} else {
				format!("expected {} but observed {}", Expected, Observed_Value)
			};

			(Expected.clone(), Observed_Value, Pass, Message)
		},

		Assertion::ArrayEqual { Path, Expected, .. } => {
			let Observed = Resolve_Optional(Actual, Path.as_deref());

			let Pass = matches!(
				&Observed,
				Some(Value::Array(Items)) if Items == Expected
			);

			let Expected_Value = Value::Array(Expected.clone());

			let Message = if Pass {
				format!(
					"array equal at {} ({} items)",
					Path.as_deref().unwrap_or("$"),
					Expected.len()
				)
			} else if Observed.is_none() {
				format!(
					"path `{}` not resolved",
					Path.as_deref().unwrap_or("$")
				)
			} else {
				String::from("array differs in order or content")
			};

			(
				Expected_Value,
				Observed.clone().unwrap_or(Value::Null),
				Pass,
				Message,
			)
		},

		Assertion::MultisetEqual { Path, Expected, .. } => {
			let Observed = Resolve_Optional(Actual, Path.as_deref());

			let Pass = match &Observed {
				Some(Value::Array(Items)) => Multiset_Equal(Items, Expected),

				_ => false,
			};

			let Expected_Value = Value::Array(Expected.clone());

			let Message = if Pass {
				format!(
					"multiset equal at {} ({} items)",
					Path.as_deref().unwrap_or("$"),
					Expected.len()
				)
			} else if Observed.is_none() {
				format!(
					"path `{}` not resolved",
					Path.as_deref().unwrap_or("$")
				)
			} else {
				String::from("array differs in elements or duplicate counts")
			};

			(
				Expected_Value,
				Observed.clone().unwrap_or(Value::Null),
				Pass,
				Message,
			)
		},

		Assertion::Count { Path, Expected, .. } => {
			match Resolve_Path(Actual, Path) {
				Some(Value::Array(Items)) => {
					let Count = Items.len();

					(
						json!(Expected),
						json!(Count),
						Count == *Expected,
						format!("count {Count}, expected {Expected}"),
					)
				},

				Some(Value::Object(Map)) => {
					let Count = Map.len();

					(
						json!(Expected),
						json!(Count),
						Count == *Expected,
						format!("count {Count}, expected {Expected}"),
					)
				},

				Some(Value::String(Text)) => {
					let Count = Text.chars().count();

					(
						json!(Expected),
						json!(Count),
						Count == *Expected,
						format!("count {Count}, expected {Expected}"),
					)
				},

				Some(Other) => {
					(
						json!(Expected),
						Other.clone(),
						false,
						format!("path `{Path}` is not countable"),
					)
				},

				None => {
					(
						json!(Expected),
						Value::Null,
						false,
						format!("path `{Path}` not resolved"),
					)
				},
			}
		},

		Assertion::Unique { Path, Expected, .. } => {
			match Resolve_Path(Actual, Path) {
				Some(Value::Array(Items)) => {
					let mut Seen: BBTreeMap<String, usize> = BBTreeMap::new();

					for Item in &Items {
						*Seen.entry(Canonical(Item)).or_insert(0) += 1;
					}

					let Distinct = Seen.len();

					let Duplicates: Vec<Value> = Seen
						.iter()
						.filter(|(_, Count)| **Count > 1)
						.map(|(Key, _)| Parse_Canonical(Key))
						.collect();

					let Pass = Duplicates.is_empty()
						&& Expected
							.map(|Count| Count == Distinct)
							.unwrap_or(true);

					let Expected_Value = match Expected {
						Some(Count) => {
							json!({"expected": Count, "unique": true})
						},

						None => json!({"unique": true}),
					};

					let Observed_Value = json!({
						"count": Items.len(),
						"distinct": Distinct,
						"duplicates": Duplicates,
					});

					let Message = if Pass {
						format!("unique ({Distinct} distinct)")
					} else if !Duplicates.is_empty() {
						format!(
							"duplicate values: {}",
							serde_json::to_string(&Duplicates)
								.unwrap_or_default()
						)
					} else {
						format!(
							"distinct count {Distinct}, expected {}",
							Expected.unwrap_or(0)
						)
					};

					(Expected_Value, Observed_Value, Pass, Message)
				},

				Some(Other) => {
					(
						json!({"unique": true}),
						Other.clone(),
						false,
						format!("path `{Path}` is not an array"),
					)
				},

				None => {
					(
						json!({"unique": true}),
						Value::Null,
						false,
						format!("path `{Path}` not resolved"),
					)
				},
			}
		},

		Assertion::UniqueByKey {
			Path, Key, Expected, Allow_Missing, ..
		} => {
			let Observed = Resolve_Path(Actual, Path);

			match Observed {
				Some(Value::Array(Items)) => {
					let mut Seen: BBTreeMap<String, usize> = BBTreeMap::new();

					let mut Missing = 0usize;

					let mut Included = 0usize;

					for Item in &Items {
						let Candidate: Option<String> = match Item {
							Value::Object(Map) => {
								match Map.get(Key) {
									Some(Value::String(Text))
										if !Text.is_empty() =>
									{
										Some(Text.clone())
									},

									Some(Value::Number(Number)) => {
										Some(Number.to_string())
									},

									Some(Value::Bool(Flag)) => {
										Some(Flag.to_string())
									},

									_ => None,
								}
							},

							_ => None,
						};

						let Some(Candidate) = Candidate else {
							Missing += 1;

							continue;
						};

						Included += 1;

						*Seen.entry(Candidate).or_insert(0) += 1;
					}

					let Distinct = Seen.len();

					let Duplicates: Vec<Value> = Seen
						.iter()
						.filter(|(_, Count)| **Count > 1)
						.map(|(Key, _)| Value::String(Key.clone()))
						.collect();

					let Pass = (*Allow_Missing || Missing == 0)
						&& Duplicates.is_empty()
						&& Expected
							.map(|Count| Count == Distinct)
							.unwrap_or(true);

					let Expected_Value = json!({
						"allowMissing": Allow_Missing,
						"expected": Expected,
						"key": Key,
						"unique": true,
					});

					let Observed_Value = json!({
						"count": Included,
						"distinct": Distinct,
						"duplicates": Duplicates,
						"missing": Missing,
					});

					let Message = if Pass {
						format!("unique by `{Key}` ({Distinct} distinct)")
					} else if !Allow_Missing && Missing > 0 {
						format!("{Missing} element(s) missing key `{Key}`")
					} else if !Duplicates.is_empty() {
						format!(
							"duplicate `{Key}` values: {}",
							serde_json::to_string(&Duplicates)
								.unwrap_or_default()
						)
					} else {
						format!(
							"distinct `{Key}` count {Distinct}, expected {}",
							Expected.unwrap_or(0)
						)
					};

					(Expected_Value, Observed_Value, Pass, Message)
				},

				Some(Other) => {
					(
						json!({"key": Key, "unique": true}),
						Other.clone(),
						false,
						format!("path `{Path}` is not an array"),
					)
				},

				None => {
					(
						json!({"key": Key, "unique": true}),
						Value::Null,
						false,
						format!("path `{Path}` not resolved"),
					)
				},
			}
		},

		Assertion::Exists { Path, .. } => {
			let Exists = Resolve_Path(Actual, Path)
				.map(|Value| !Value.is_null())
				.unwrap_or(false);

			(
				Value::Bool(true),
				Value::Bool(Exists),
				Exists,
				if Exists {
					format!("`{Path}` exists")
				} else {
					format!("`{Path}` is absent")
				},
			)
		},

		Assertion::Absent { Path, .. } => {
			let Exists = Resolve_Path(Actual, Path)
				.map(|Value| !Value.is_null())
				.unwrap_or(false);

			(
				Value::Bool(false),
				Value::Bool(Exists),
				!Exists,
				if Exists {
					format!("`{Path}` exists")
				} else {
					format!("`{Path}` is absent")
				},
			)
		},

		Assertion::NumericBounds {
			Path,
			Minimum,
			Maximum,
			Exclusive_Minimum,
			Exclusive_Maximum,
			..
		} => {
			let mut Bounds = serde_json::Map::new();

			if let Some(Number) = Minimum {
				Bounds.insert(String::from("minimum"), json!(Number));
			}

			if let Some(Number) = Maximum {
				Bounds.insert(String::from("maximum"), json!(Number));
			}

			if let Some(Number) = Exclusive_Minimum {
				Bounds.insert(String::from("exclusiveMinimum"), json!(Number));
			}

			if let Some(Number) = Exclusive_Maximum {
				Bounds.insert(String::from("exclusiveMaximum"), json!(Number));
			}

			let Expected_Value = Value::Object(Bounds);

			let Observed = Resolve_Path(Actual, Path);

			match Observed {
				Some(Value::Number(Number)) => {
					let Some(Observed_Number) = Number.as_f64() else {
						return (
							Expected_Value,
							Value::Null,
							false,
							format!("`{Path}` is not a finite number"),
						);
					};

					let mut Pass = true;

					let mut Failures: Vec<String> = Vec::new();

					if let Some(Bound) = Minimum {
						if Observed_Number < *Bound {
							Pass = false;

							Failures.push(format!(
								"{Observed_Number} < minimum {Bound}"
							));
						}
					}

					if let Some(Bound) = Maximum {
						if Observed_Number > *Bound {
							Pass = false;

							Failures.push(format!(
								"{Observed_Number} > maximum {Bound}"
							));
						}
					}

					if let Some(Bound) = Exclusive_Minimum {
						if Observed_Number <= *Bound {
							Pass = false;

							Failures.push(format!(
								"{Observed_Number} <= exclusiveMinimum {Bound}"
							));
						}
					}

					if let Some(Bound) = Exclusive_Maximum {
						if Observed_Number >= *Bound {
							Pass = false;

							Failures.push(format!(
								"{Observed_Number} >= exclusiveMaximum {Bound}"
							));
						}
					}

					let Message = if Pass {
						format!("{Observed_Number} within bounds")
					} else {
						Failures.join("; ")
					};

					(Expected_Value, json!(Observed_Number), Pass, Message)
				},

				Some(Other) => {
					(
						Expected_Value,
						Other.clone(),
						false,
						format!("`{Path}` is not a number"),
					)
				},

				None => {
					(
						Expected_Value,
						Value::Null,
						false,
						format!("path `{Path}` not resolved"),
					)
				},
			}
		},

		Assertion::Predicate { Path, Operator, Operand, .. } => {
			let Expected_Value = json!({
				"operand": Operand,
				"operator": Operator,
			});

			let Observed = Resolve_Optional(Actual, Path.as_deref());

			match Observed {
				Some(Observed_Value) => {
					match Evaluate_Predicate(Operator, &Observed_Value, Operand)
					{
						Ok((Pass, Message)) => {
							(Expected_Value, Observed_Value, Pass, Message)
						},

						Err(Text) => {
							(Expected_Value, Observed_Value, false, Text)
						},
					}
				},

				None => {
					(
						Expected_Value,
						Value::Null,
						false,
						format!(
							"path `{}` not resolved",
							Path.as_deref().unwrap_or("$")
						),
					)
				},
			}
		},
	}
}


use bbtree::unsync::BBTreeMap;

use serde_json::{Value, json};

use super::Evaluate_Predicate::Fn as Evaluate_Predicate;
use super::Resolve_Optional::Fn as Resolve_Optional;
use super::Resolve_Path::Fn as Resolve_Path;
use super::Canonical::Fn as Canonical;
use super::Parse_Canonical::Fn as Parse_Canonical;
use super::Multiset_Equal::Fn as Multiset_Equal;
use super::Rule::Enum as Assertion;
