//! # Scenario::Assertion::Rule: the closed typed assertion vocabulary and its inherent methods
//!
//! ## Contract
//!
//! - `Enum`: the typed assertion rules and the former `impl Assertion` methods (`Kind`, `Identifier`, `Path`, `Validate`) verbatim.
//!
//! ## Limits
//!
//! - Rule vocabulary only; evaluation stays in sibling leaves.

/// One typed assertion over a JSON observation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Enum {
	/// Exact deep JSON equality at `path` (or the root when absent).
	#[serde(rename = "equal")]
	Equal {
		/// Optional stable assertion identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// Optional JSON path; the root value when absent.
		#[serde(rename = "path", default)]
		Path: Option<String>,

		/// Expected JSON value.
		#[serde(rename = "expected")]
		Expected: Value,
	},

	/// Ordered array equality at `path`.
	#[serde(rename = "array-equal")]
	ArrayEqual {
		/// Optional stable assertion identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// Optional JSON path; the root value when absent.
		#[serde(rename = "path", default)]
		Path: Option<String>,

		/// Expected array elements in order.
		#[serde(rename = "expected")]
		Expected: Vec<Value>,
	},

	/// Unordered array equality at `path`, honoring duplicate counts.
	#[serde(rename = "multiset-equal")]
	MultisetEqual {
		/// Optional stable assertion identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// Optional JSON path; the root value when absent.
		#[serde(rename = "path", default)]
		Path: Option<String>,

		/// Expected array elements in any order.
		#[serde(rename = "expected")]
		Expected: Vec<Value>,
	},

	/// Exact count of an array, object or string at `path`.
	#[serde(rename = "count")]
	Count {
		/// Optional stable assertion identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// JSON path of the countable value.
		#[serde(rename = "path")]
		Path: String,

		/// Expected count.
		#[serde(rename = "expected")]
		Expected: usize,
	},

	/// Uniqueness of the values of an array at `path`.
	#[serde(rename = "unique")]
	Unique {
		/// Optional stable assertion identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// JSON path of the array.
		#[serde(rename = "path")]
		Path: String,

		/// Optional exact number of distinct values.
		#[serde(rename = "expected", default)]
		Expected: Option<usize>,
	},

	/// Uniqueness by one key of the objects in an array at `path`.
	#[serde(rename = "unique-by-key")]
	UniqueByKey {
		/// Optional stable assertion identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// JSON path of the array.
		#[serde(rename = "path")]
		Path: String,

		/// Object key whose values must be unique.
		#[serde(rename = "key")]
		Key: String,

		/// Optional exact number of distinct keys.
		#[serde(rename = "expected", default)]
		Expected: Option<usize>,

		/// Skip elements whose key is absent, null or empty.
		#[serde(rename = "allowMissing", default)]
		Allow_Missing: bool,
	},

	/// The value at `path` exists and is not null.
	#[serde(rename = "exists")]
	Exists {
		/// Optional stable assertion identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// JSON path that must resolve.
		#[serde(rename = "path")]
		Path: String,
	},

	/// The value at `path` is absent or null.
	#[serde(rename = "absent")]
	Absent {
		/// Optional stable assertion identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// JSON path that must not resolve to a value.
		#[serde(rename = "path")]
		Path: String,
	},

	/// Numeric bounds at `path`; every provided bound must hold.
	#[serde(rename = "numeric-bounds")]
	NumericBounds {
		/// Optional stable assertion identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// JSON path of the number.
		#[serde(rename = "path")]
		Path: String,

		/// Inclusive lower bound.
		#[serde(rename = "minimum", default)]
		Minimum: Option<f64>,

		/// Inclusive upper bound.
		#[serde(rename = "maximum", default)]
		Maximum: Option<f64>,

		/// Exclusive lower bound.
		#[serde(rename = "exclusiveMinimum", default)]
		Exclusive_Minimum: Option<f64>,

		/// Exclusive upper bound.
		#[serde(rename = "exclusiveMaximum", default)]
		Exclusive_Maximum: Option<f64>,
	},

	/// A closed operator predicate over the JSON value at `path`.
	#[serde(rename = "predicate")]
	Predicate {
		/// Optional stable assertion identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// Optional JSON path; the root value when absent.
		#[serde(rename = "path", default)]
		Path: Option<String>,

		/// Closed predicate operator name.
		#[serde(rename = "operator")]
		Operator: String,

		/// Operator operand; omitted for `truthy` and `falsy`.
		#[serde(rename = "operand", default)]
		Operand: Option<Value>,
	},
}

impl Enum {
	/// The wire spelling of this assertion kind.
	pub fn Kind(&self) -> &'static str {
		match self {
			Self::Equal { .. } => "equal",

			Self::ArrayEqual { .. } => "array-equal",

			Self::MultisetEqual { .. } => "multiset-equal",

			Self::Count { .. } => "count",

			Self::Unique { .. } => "unique",

			Self::UniqueByKey { .. } => "unique-by-key",

			Self::Exists { .. } => "exists",

			Self::Absent { .. } => "absent",

			Self::NumericBounds { .. } => "numeric-bounds",

			Self::Predicate { .. } => "predicate",
		}
	}

	/// The stable assertion identifier when declared.
	pub fn Identifier(&self) -> Option<&str> {
		match self {
			Self::Equal { ID, .. } => ID.as_deref(),

			Self::ArrayEqual { ID, .. } => ID.as_deref(),

			Self::MultisetEqual { ID, .. } => ID.as_deref(),

			Self::Count { ID, .. } => ID.as_deref(),

			Self::Unique { ID, .. } => ID.as_deref(),

			Self::UniqueByKey { ID, .. } => ID.as_deref(),

			Self::Exists { ID, .. } => ID.as_deref(),

			Self::Absent { ID, .. } => ID.as_deref(),

			Self::NumericBounds { ID, .. } => ID.as_deref(),

			Self::Predicate { ID, .. } => ID.as_deref(),
		}
	}

	/// The selected JSON path when the assertion names one.
	pub fn Path(&self) -> Option<&str> {
		match self {
			Self::Equal { Path, .. } => Path.as_deref(),

			Self::ArrayEqual { Path, .. } => Path.as_deref(),

			Self::MultisetEqual { Path, .. } => Path.as_deref(),

			Self::Count { Path, .. } => Some(Path.as_str()),

			Self::Unique { Path, .. } => Some(Path.as_str()),

			Self::UniqueByKey { Path, .. } => Some(Path.as_str()),

			Self::Exists { Path, .. } => Some(Path.as_str()),

			Self::Absent { Path, .. } => Some(Path.as_str()),

			Self::NumericBounds { Path, .. } => Some(Path.as_str()),

			Self::Predicate { Path, .. } => Path.as_deref(),
		}
	}

	/// Refuses a malformed assertion rule before the scenario runs.
	pub fn Validate(&self) -> Result<(), String> {
		match self {
			Self::Equal { .. }
			| Self::ArrayEqual { .. }
			| Self::MultisetEqual { .. } => Ok(()),

			Self::Count { Path, .. } => Require_Path("count", Path),

			Self::Unique { Path, .. } => Require_Path("unique", Path),

			Self::UniqueByKey { Path, Key, .. } => {
				Require_Path("unique-by-key", Path)?;

				if Key.trim().is_empty() {
					return Err(String::from(
						"assertion unique-by-key needs a key",
					));
				}

				Ok(())
			},

			Self::Exists { Path, .. } => Require_Path("exists", Path),

			Self::Absent { Path, .. } => Require_Path("absent", Path),

			Self::NumericBounds {
				Path,

				Minimum,

				Maximum,

				Exclusive_Minimum,

				Exclusive_Maximum,
				..
			} => {
				Require_Path("numeric-bounds", Path)?;

				let mut Any = false;

				for (Name, Bound) in [
					("minimum", Minimum),
					("maximum", Maximum),
					("exclusiveMinimum", Exclusive_Minimum),
					("exclusiveMaximum", Exclusive_Maximum),
				] {
					if let Some(Number) = Bound {
						Any = true;

						if !Number.is_finite() {
							return Err(format!(
								"assertion numeric-bounds {Name} must be finite"
							));
						}
					}
				}

				if !Any {
					return Err(String::from(
						"assertion numeric-bounds needs at least one bound",
					));
				}

				Ok(())
			},

			Self::Predicate { Operator, Operand, .. } => {
				Validate_Predicate(Operator, Operand)
			},
		}
	}
}


use serde::{Deserialize, Serialize};

use serde_json::Value;

use super::Validate_Predicate::Fn as Validate_Predicate;
use super::Require_Path::Fn as Require_Path;
