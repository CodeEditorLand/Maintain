//! # Scenario::Assertion::Evaluate_Predicate: one helper leaf of the assertion evaluator
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Evaluate_Predicate` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Evaluates one closed predicate operator.
pub(super) fn Fn(
	Operator: &str,

	Actual: &Value,

	Operand: &Option<Value>,
) -> Result<(bool, String), String> {
	match Operator {
		"equals" => {
			let Expected = Operand.clone().unwrap_or(Value::Null);

			let Pass = Actual == &Expected;

			Ok((Pass, format!("equals {Expected}")))
		},

		"not-equals" => {
			let Expected = Operand.clone().unwrap_or(Value::Null);

			let Pass = Actual != &Expected;

			Ok((Pass, format!("not-equals {Expected}")))
		},

		"contains" => {
			let Pass = Contains_Value(Actual, Operand);

			Ok((Pass, format!("contains {Actual}")))
		},

		"not-contains" => {
			let Pass = !Contains_Value(Actual, Operand);

			Ok((Pass, format!("not-contains {Actual}")))
		},

		"occurs-once" => {
			let Needle = Operand_Text(Operand).ok_or_else(|| {
				String::from("occurs-once needs a string operand")
			})?;

			let Pass = match Actual {
				Value::String(Text) => {
					!Needle.is_empty() && Text.matches(&Needle).count() == 1
				},

				_ => false,
			};

			Ok((Pass, format!("occurs-once `{Needle}`")))
		},

		"any-contains" => {
			let Needle = Operand_Text(Operand).ok_or_else(|| {
				String::from("any-contains needs a string operand")
			})?;

			let Pass = match Actual {
				Value::Array(Items) => {
					Items.iter().any(|Item| Match_Contains(Item, &Needle))
				},

				_ => false,
			};

			Ok((Pass, format!("any element contains `{Needle}`")))
		},

		"none-contains" => {
			let Needle = Operand_Text(Operand).ok_or_else(|| {
				String::from("none-contains needs a string operand")
			})?;

			let Pass = match Actual {
				Value::Array(Items) => {
					!Items.iter().any(|Item| Match_Contains(Item, &Needle))
				},

				_ => false,
			};

			Ok((Pass, format!("no element contains `{Needle}`")))
		},

		"starts-with" => {
			let Needle = Operand_Text(Operand).ok_or_else(|| {
				String::from("starts-with needs a string operand")
			})?;

			let Pass = matches!(Actual, Value::String(Text) if Text.starts_with(&Needle));

			Ok((Pass, format!("starts-with `{Needle}`")))
		},

		"ends-with" => {
			let Needle = Operand_Text(Operand).ok_or_else(|| {
				String::from("ends-with needs a string operand")
			})?;

			let Pass = matches!(Actual, Value::String(Text) if Text.ends_with(&Needle));

			Ok((Pass, format!("ends-with `{Needle}`")))
		},

		"in" => {
			let Pass = match Operand {
				Some(Value::Array(Items)) => {
					Items.iter().any(|Item| Item == Actual)
				},

				_ => false,
			};

			Ok((Pass, String::from("in operand list")))
		},

		"not-in" => {
			let Pass = match Operand {
				Some(Value::Array(Items)) => {
					!Items.iter().any(|Item| Item == Actual)
				},

				_ => false,
			};

			Ok((Pass, String::from("not in operand list")))
		},

		"greater-than" | "greater-or-equal" | "less-than" | "less-or-equal" => {
			let Right =
				Operand.as_ref().and_then(Value::as_f64).ok_or_else(|| {
					format!("predicate `{Operator}` needs a numeric operand")
				})?;

			let Left = Actual.as_f64().ok_or_else(|| {
				format!("actual value is not a number: {Actual}")
			})?;

			let Pass = match Operator {
				"greater-than" => Left > Right,

				"greater-or-equal" => Left >= Right,

				"less-than" => Left < Right,

				_ => Left <= Right,
			};

			Ok((Pass, format!("{Left} {Operator} {Right}")))
		},

		"type-is" => {
			let Expected_Type = Operand_Text(Operand).ok_or_else(|| {
				String::from("type-is needs a string operand")
			})?;

			let Actual_Type = Type_Name(Actual);

			let Pass = Actual_Type == Expected_Type;

			Ok((Pass, format!("type {Actual_Type}, expected {Expected_Type}")))
		},

		"truthy" => Ok((Truthy(Actual), String::from("truthy"))),

		"falsy" => Ok((!Truthy(Actual), String::from("falsy"))),

		"has-key" => {
			let Key = Operand_Text(Operand).ok_or_else(|| {
				String::from("has-key needs a string operand")
			})?;

			let Pass =
				matches!(Actual, Value::Object(Map) if Map.contains_key(&Key));

			Ok((Pass, format!("has key `{Key}`")))
		},

		"lacks-key" => {
			let Key = Operand_Text(Operand).ok_or_else(|| {
				String::from("lacks-key needs a string operand")
			})?;

			let Pass = match Actual {
				Value::Object(Map) => !Map.contains_key(&Key),

				_ => true,
			};

			Ok((Pass, format!("lacks key `{Key}`")))
		},

		Other => Err(format!("unknown predicate operator `{Other}`")),
	}
}


use serde_json::Value;

use super::Contains_Value::Fn as Contains_Value;
use super::Match_Contains::Fn as Match_Contains;
use super::Truthy::Fn as Truthy;
use super::Type_Name::Fn as Type_Name;
use super::Operand_Text::Fn as Operand_Text;
