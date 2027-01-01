//! # Scenario::Assertion: typed assertions and the verification outcome document
//!
//! ## Contract
//!
//! - `Assertion`: the closed typed assertion vocabulary a scenario declares
//!   under `[[Steps.Assertions]]` or passes as the `assertions` JSON argument:
//!   `equal`, `array-equal`, `multiset-equal`, `count`, `unique`,
//!   `unique-by-key`, `exists`, `absent`, `numeric-bounds` and `predicate`.
//! - `Evaluate(Actual, Assertions) -> Vec<Evidence>`: evaluates every assertion
//!   against one JSON observation and returns per-assertion evidence with the
//!   canonical `expected` and `actual` JSON values and a `pass` flag. The
//!   evaluator is the only place that decides an assertion verdict.
//! - `Evaluate_Outcome(...) -> Outcome`: wraps the evidence in one
//!   `land.verification.outcome/1` document with `scenarioId`, `stepId`,
//!   optional `observation`, `generatedAt`, `results`, `summary` and `verdict`.
//! - `Parse_List(Text) -> Result<Vec<Assertion>, String>`: parses one JSON
//!   array (or a single object) of assertions and validates every rule.
//! - `Resolve_Path`: a small read-only selector over JSON observations:
//!   dot-separated object keys, `[N]` array indexes, `[key=value]` array
//!   filters returning the matching sub-array, `[value=literal]` over primitive
//!   arrays, and JSON Pointer paths starting with `/`.
//! - `Schema_Value`, `Outcome_Schema_Value`, `JSON_Schema`: the emitted JSON
//!   Schema fragments for the scenario artifact and the standalone outcome
//!   document (`land.verification.outcome/1`).
//! - `MUST` keep `equal` an exact deep JSON equality, `array-equal` ordered,
//!   `multiset-equal` unordered with duplicate counts, and `unique` /
//!   `unique-by-key` fail on every duplicate; a missing observation never
//!   passes an assertion.
//!
//! ## Limits
//!
//! - Pure evaluation over a JSON value; it never reads a file, socket or
//!   process and never mutates the observation.
//! - Filters return arrays; use `[0]` to select the first match. Predicates are
//!   the closed operator set in `Evaluate_Predicate`; no JavaScript or
//!   regular-expression evaluation happens here.

/// Schema identifier of one verification outcome document.
pub const OUTCOME_SCHEMA: &str = "land.verification.outcome/1";

/// Schema identifier of the typed assertion vocabulary.
pub const ASSERTION_SCHEMA: &str = "land.verification.assertion/1";

/// One typed assertion over a JSON observation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Assertion {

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

impl Assertion {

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

/// One assertion's evidence row.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Evidence {

	/// Stable assertion identifier (`id` or `assertions[index]`).
	#[serde(rename = "id")]
	pub ID: String,

	/// Assertion kind.
	#[serde(rename = "kind")]
	pub Kind: String,

	/// Selected JSON path, omitted for root assertions.
	#[serde(rename = "path", default, skip_serializing_if = "Option::is_none")]
	pub Path: Option<String>,

	/// Canonical expected value.
	#[serde(rename = "expected")]
	pub Expected: Value,

	/// Canonical observed value.
	#[serde(rename = "actual")]
	pub Actual: Value,

	/// Whether the assertion passed.
	#[serde(rename = "pass")]
	pub Pass: bool,

	/// Human-readable comparison summary.
	#[serde(rename = "message")]
	pub Message: String,
}

/// Counts for one outcome document.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome_Summary {

	/// Total assertions evaluated.
	#[serde(rename = "total")]
	pub Total: usize,

	/// Assertions that passed.
	#[serde(rename = "passed")]
	pub Passed: usize,

	/// Assertions that failed.
	#[serde(rename = "failed")]
	pub Failed: usize,
}

/// One `land.verification.outcome/1` document for a single step.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Outcome {

	/// Outcome schema identifier.
	#[serde(rename = "schema")]
	pub Schema: String,

	/// Scenario identifier.
	#[serde(rename = "scenarioId")]
	pub Scenario_ID: String,

	/// Step identifier.
	#[serde(rename = "stepId")]
	pub Step_ID: String,

	/// Named observation the assertions read, when captured.
	#[serde(
		rename = "observation",
		default,
		skip_serializing_if = "Option::is_none"
	)]
	pub Observation: Option<String>,

	/// Outcome generation timestamp.
	#[serde(rename = "generatedAt")]
	pub Generated_At: String,

	/// Per-assertion evidence.
	#[serde(rename = "results")]
	pub Results: Vec<Evidence>,

	/// Assertion counts.
	#[serde(rename = "summary")]
	pub Summary: Outcome_Summary,

	/// `PASS` only when no assertion failed.
	#[serde(rename = "verdict")]
	pub Verdict: String,
}

/// Parses a JSON assertion array (or one assertion object) and validates it.
pub fn Parse_List(Text: &str) -> Result<Vec<Assertion>, String> {
	let Trimmed = Text.trim();

	if Trimmed.is_empty() {
		return Ok(Vec::new());
	}

	let Parsed: Value = serde_json::from_str(Trimmed)
		.map_err(|Error| format!("assertions JSON: {Error}"))?;

	let mut Assertions: Vec<Assertion> = Vec::new();

	match Parsed {
		Value::Array(Items) => {
			for (Index, Item) in Items.into_iter().enumerate() {
				let Assertion: Assertion = serde_json::from_value(Item)
					.map_err(|Error| {
						format!("assertion {}: {Error}", Index + 1)
					})?;

				Assertion.Validate()?;

				Assertions.push(Assertion);
			}
		},

		Value::Object(_) => {
			let Assertion: Assertion = serde_json::from_value(Parsed)
				.map_err(|Error| format!("assertion: {Error}"))?;

			Assertion.Validate()?;

			Assertions.push(Assertion);
		},

		_ => {
			return Err(String::from(
				"assertions must be a JSON array or object",
			));
		},
	}

	Ok(Assertions)
}

/// Evaluates every assertion and returns one evidence row each.
pub fn Evaluate(Actual: &Value, Assertions: &[Assertion]) -> Vec<Evidence> {
	let mut Results: Vec<Evidence> = Vec::new();

	for (Index, Rule) in Assertions.iter().enumerate() {
		let ID = Rule
			.Identifier()
			.map(str::to_string)
			.unwrap_or_else(|| format!("assertions[{Index}]"));

		let (Expected, Observed, Pass, Message) = Evaluate_Rule(Actual, Rule);

		Results.push(Evidence {
			ID,

			Kind: Rule.Kind().to_string(),

			Path: Rule.Path().map(str::to_string),

			Expected,

			Actual: Observed,

			Pass,

			Message,
		});
	}

	Results
}

/// Evaluates one assertion list into a full outcome document.
pub fn Evaluate_Outcome(
	Actual: &Value,

	Assertions: &[Assertion],

	Scenario_ID: &str,

	Step_ID: &str,

	Observation: Option<&str>,
) -> Outcome {
	let Results = Evaluate(Actual, Assertions);

	let Total = Results.len();

	let Passed = Results.iter().filter(|Item| Item.Pass).count();

	let Failed = Total - Passed;

	Outcome {
		Schema: String::from(OUTCOME_SCHEMA),

		Scenario_ID: Scenario_ID.to_string(),

		Step_ID: Step_ID.to_string(),

		Observation: Observation.map(str::to_string),

		Generated_At: super::Report::Timestamp(),

		Results,

		Summary: Outcome_Summary { Total, Passed, Failed },

		Verdict: String::from(if Failed == 0 { "PASS" } else { "FAIL" }),
	}
}

/// One-line summary plus every failed assertion message.
pub fn Summary_Text(Outcome: &Outcome) -> String {
	let mut Text = format!(
		"assertions {}/{} passed",
		Outcome.Summary.Passed, Outcome.Summary.Total
	);

	for Item in &Outcome.Results {
		if !Item.Pass {
			let _ = write!(Text, "; {} failed: {}", Item.ID, Item.Message);
		}
	}

	Text
}

/// Evaluates one assertion rule against the observation.
fn Evaluate_Rule(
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

/// Validates one predicate's operator and operand shape.
fn Validate_Predicate(
	Operator: &str,

	Operand: &Option<Value>,
) -> Result<(), String> {
	let Needs_Operand = !matches!(Operator, "truthy" | "falsy");

	if Needs_Operand && Operand.is_none() {
		return Err(format!(
			"assertion predicate `{Operator}` needs an operand"
		));
	}

	match Operator {
		"equals" | "not-equals" | "contains" | "not-contains"
		| "occurs-once" | "any-contains" | "none-contains" | "starts-with"
		| "ends-with" | "type-is" | "has-key" | "lacks-key" | "in"
		| "not-in" | "greater-than" | "greater-or-equal" | "less-than"
		| "less-or-equal" | "truthy" | "falsy" => {},
		Other => {
			return Err(format!(
				"assertion predicate has unknown operator `{Other}`"
			));
		},
	}

	match Operator {
		"any-contains" | "none-contains" | "starts-with" | "ends-with"
		| "type-is" | "has-key" | "lacks-key" | "occurs-once" => {
			if Operand.as_ref().and_then(Value::as_str).is_none() {
				return Err(format!(
					"assertion predicate `{Operator}` needs a string operand"
				));
			}
		},

		"greater-than" | "greater-or-equal" | "less-than" | "less-or-equal" => {
			if Operand.as_ref().and_then(Value::as_f64).is_none() {
				return Err(format!(
					"assertion predicate `{Operator}` needs a numeric operand"
				));
			}
		},

		"in" | "not-in" => {
			if !matches!(Operand, Some(Value::Array(_))) {
				return Err(format!(
					"assertion predicate `{Operator}` needs an array operand"
				));
			}
		},

		_ => {},
	}

	Ok(())
}

/// Evaluates one closed predicate operator.
fn Evaluate_Predicate(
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

/// Resolves an optional path, returning the root value when absent.
fn Resolve_Optional(Actual: &Value, Path: Option<&str>) -> Option<Value> {
	match Path {
		Some(Text) => Resolve_Path(Actual, Text),

		None => Some(Actual.clone()),
	}
}

/// Resolves one JSON path to an owned value.
pub fn Resolve_Path(Root: &Value, Path: &str) -> Option<Value> {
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

/// One bracket selector in a JSON path.
enum Selector {
	/// Numeric array index.
	Index(usize),

	/// Array filter returning the matching sub-array.
	Filter {
		/// Object key or `value` for primitive elements.
		Key: String,

		/// Expected scalar spelling.
		Expected: String,
	},
}

/// Splits a path on dots outside brackets.
fn Split_Path(Text: &str) -> Vec<String> {
	let mut Segments: Vec<String> = Vec::new();

	let mut Current = String::new();

	let mut Depth = 0usize;

	for Character in Text.chars() {
		match Character {
			'[' => {
				Depth += 1;

				Current.push(Character);
			},

			']' => {
				Depth = Depth.saturating_sub(1);

				Current.push(Character);
			},

			'.' if Depth == 0 => {
				if !Current.is_empty() {
					Segments.push(std::mem::take(&mut Current));
				}
			},

			_ => Current.push(Character),
		}
	}

	if !Current.is_empty() {
		Segments.push(Current);
	}

	Segments
}

/// Parses one path segment into its property name and selectors.
fn Parse_Segment(Segment: &str) -> Option<(String, Vec<Selector>)> {
	let mut Name = String::new();

	let mut Selectors: Vec<Selector> = Vec::new();

	let mut Characters = Segment.chars();

	while let Some(Character) = Characters.next() {
		if Character == '[' {
			let mut Inside = String::new();

			let mut Closed = false;

			for Next in Characters.by_ref() {
				if Next == ']' {
					Closed = true;

					break;
				}

				Inside.push(Next);
			}

			if !Closed {
				return None;
			}

			Selectors.push(Parse_Selector(&Inside)?);
		} else {
			Name.push(Character);
		}
	}

	Some((Name, Selectors))
}

/// Parses one bracket selector.
fn Parse_Selector(Text: &str) -> Option<Selector> {
	let Trimmed = Text.trim();

	if let Ok(Index) = Trimmed.parse::<usize>() {
		return Some(Selector::Index(Index));
	}

	let (Key, Value) = Trimmed.split_once('=')?;

	Some(Selector::Filter {
		Key: Key.trim().to_string(),

		Expected: Unquote(Value.trim()),
	})
}

/// Strips matching quotes from a filter literal.
fn Unquote(Text: &str) -> String {
	let Bytes = Text.as_bytes();

	if Bytes.len() >= 2
		&& ((Bytes[0] == b'"' && Bytes[Bytes.len() - 1] == b'"')
			|| (Bytes[0] == b'\'' && Bytes[Bytes.len() - 1] == b'\''))
	{
		return Text[1..Text.len() - 1].to_string();
	}

	Text.to_string()
}

/// Whether one array element matches a filter.
fn Match_Selector(Item: &Value, Key: &str, Expected: &str) -> bool {
	let Candidate: Option<String> = match Item {
		Value::Object(Map) => {
			match Map.get(Key) {
				Some(Value::String(Text)) => Some(Text.clone()),

				Some(Value::Number(Number)) => Some(Number.to_string()),

				Some(Value::Bool(Flag)) => Some(Flag.to_string()),

				Some(Value::Null) | None => None,

				Some(Other) => Some(Other.to_string()),
			}
		},

		Value::String(Text) if Key == "value" || Key.is_empty() => {
			Some(Text.clone())
		},

		Value::Number(Number) if Key == "value" || Key.is_empty() => {
			Some(Number.to_string())
		},

		Value::Bool(Flag) if Key == "value" || Key.is_empty() => {
			Some(Flag.to_string())
		},

		_ => None,
	};

	Candidate.as_deref() == Some(Expected)
}

/// Whether an array/object/string contains the operand.
fn Contains_Value(Actual: &Value, Operand: &Option<Value>) -> bool {
	let Some(Expected) = Operand else {
		return false;
	};

	match Actual {
		Value::String(Text) => {
			Expected
				.as_str()
				.map(|Needle| Text.contains(Needle))
				.unwrap_or(false)
		},

		Value::Array(Items) => {
			Items.iter().any(|Item| {
				Item == Expected
					|| Expected
						.as_str()
						.map(|Needle| Match_Contains(Item, Needle))
						.unwrap_or(false)
			})
		},

		Value::Object(Map) => {
			Expected.as_str().map(|Key| Map.contains_key(Key)).unwrap_or(false)
		},

		_ => Actual == Expected,
	}
}

/// Whether one element's string form contains `Needle`.
fn Match_Contains(Item: &Value, Needle: &str) -> bool {
	match Item {
		Value::String(Text) => Text.contains(Needle),

		Other => Canonical(Other).contains(Needle),
	}
}

/// JSON truthiness used by the `truthy` / `falsy` predicates.
fn Truthy(Value: &Value) -> bool {
	match Value {
		Value::Null => false,

		Value::Bool(Flag) => *Flag,

		Value::Number(Number) => {
			Number.as_f64().map(|Number| Number != 0.0).unwrap_or(false)
		},

		Value::String(Text) => !Text.is_empty(),

		Value::Array(Items) => !Items.is_empty(),

		Value::Object(Map) => !Map.is_empty(),
	}
}

/// JSON type name used by `type-is`.
fn Type_Name(Value: &Value) -> &'static str {
	match Value {
		Value::Null => "null",

		Value::Bool(_) => "boolean",

		Value::Number(_) => "number",

		Value::String(_) => "string",

		Value::Array(_) => "array",

		Value::Object(_) => "object",
	}
}

/// The operand as text when it is a string.
fn Operand_Text(Operand: &Option<Value>) -> Option<String> {
	Operand.as_ref().and_then(Value::as_str).map(str::to_string)
}

/// Canonical serialization used for multiset and uniqueness keys.
fn Canonical(Value: &Value) -> String {
	serde_json::to_string(Value).unwrap_or_else(|_| String::from("null"))
}

/// Parses a canonical key back into a JSON value for evidence.
fn Parse_Canonical(Text: &str) -> Value {
	serde_json::from_str::<Value>(Text)
		.unwrap_or_else(|_| Value::String(Text.to_string()))
}

/// Ordered-insensitive equality honoring duplicate counts.
fn Multiset_Equal(Left: &[Value], Right: &[Value]) -> bool {
	if Left.len() != Right.len() {
		return false;
	}

	let mut Left_Keys: Vec<String> = Left.iter().map(Canonical).collect();

	let mut Right_Keys: Vec<String> = Right.iter().map(Canonical).collect();

	Left_Keys.sort();

	Right_Keys.sort();

	Left_Keys == Right_Keys
}

/// Refuses an empty required path.
fn Require_Path(Kind: &str, Path: &str) -> Result<(), String> {
	if Path.trim().is_empty() {
		return Err(format!("assertion {Kind} needs a path"));
	}

	Ok(())
}

/// Emits the JSON Schema of one assertion.
pub fn Schema_Value() -> Value {
	json!({
		"$id": ASSERTION_SCHEMA,
		"oneOf": [
			{
				"additionalProperties": false,
				"properties": {
					"expected": {},
					"id": {"type": "string"},
					"kind": {"const": "equal"},
					"path": {"type": "string"}
				},
				"required": ["kind", "expected"],
				"type": "object"
			},
			{
				"additionalProperties": false,
				"properties": {
					"expected": {"type": "array"},
					"id": {"type": "string"},
					"kind": {"const": "array-equal"},
					"path": {"type": "string"}
				},
				"required": ["kind", "expected"],
				"type": "object"
			},
			{
				"additionalProperties": false,
				"properties": {
					"expected": {"type": "array"},
					"id": {"type": "string"},
					"kind": {"const": "multiset-equal"},
					"path": {"type": "string"}
				},
				"required": ["kind", "expected"],
				"type": "object"
			},
			{
				"additionalProperties": false,
				"properties": {
					"expected": {"minimum": 0, "type": "integer"},
					"id": {"type": "string"},
					"kind": {"const": "count"},
					"path": {"type": "string"}
				},
				"required": ["kind", "path", "expected"],
				"type": "object"
			},
			{
				"additionalProperties": false,
				"properties": {
					"expected": {"minimum": 0, "type": "integer"},
					"id": {"type": "string"},
					"kind": {"const": "unique"},
					"path": {"type": "string"}
				},
				"required": ["kind", "path"],
				"type": "object"
			},
			{
				"additionalProperties": false,
				"properties": {
					"allowMissing": {"type": "boolean"},
					"expected": {"minimum": 0, "type": "integer"},
					"id": {"type": "string"},
					"key": {"type": "string"},
					"kind": {"const": "unique-by-key"},
					"path": {"type": "string"}
				},
				"required": ["kind", "path", "key"],
				"type": "object"
			},
			{
				"additionalProperties": false,
				"properties": {
					"id": {"type": "string"},
					"kind": {"const": "exists"},
					"path": {"type": "string"}
				},
				"required": ["kind", "path"],
				"type": "object"
			},
			{
				"additionalProperties": false,
				"properties": {
					"id": {"type": "string"},
					"kind": {"const": "absent"},
					"path": {"type": "string"}
				},
				"required": ["kind", "path"],
				"type": "object"
			},
			{
				"additionalProperties": false,
				"properties": {
					"exclusiveMaximum": {"type": "number"},
					"exclusiveMinimum": {"type": "number"},
					"id": {"type": "string"},
					"kind": {"const": "numeric-bounds"},
					"maximum": {"type": "number"},
					"minimum": {"type": "number"},
					"path": {"type": "string"}
				},
				"required": ["kind", "path"],
				"type": "object"
			},
			{
				"additionalProperties": false,
				"properties": {
					"id": {"type": "string"},
					"kind": {"const": "predicate"},
					"operand": {},
					"operator": {
						"enum": [
							"equals",
							"not-equals",
							"contains",
							"not-contains",
							"occurs-once",
							"any-contains",
							"none-contains",
							"starts-with",
							"ends-with",
							"in",
							"not-in",
							"greater-than",
							"greater-or-equal",
							"less-than",
							"less-or-equal",
							"type-is",
							"truthy",
							"falsy",
							"has-key",
							"lacks-key"
						]
					},
					"path": {"type": "string"}
				},
				"required": ["kind", "operator"],
				"type": "object"
			}
		],
		"title": "Land typed verification assertion"
	})
}

/// Emits the JSON Schema of one `land.verification.outcome/1` document.
pub fn Outcome_Schema_Value() -> Value {

	json!({
		"$id": OUTCOME_SCHEMA,
		"additionalProperties": false,
		"properties": {
			"generatedAt": {"type": "string"},
			"observation": {"type": "string"},
			"results": {
				"items": {
					"additionalProperties": false,
					"properties": {
						"actual": {},
						"expected": {},
						"id": {"type": "string"},
						"kind": {"type": "string"},
						"message": {"type": "string"},
						"pass": {"type": "boolean"},
						"path": {"type": "string"}
					},
					"required": [
						"id",
						"kind",
						"expected",
						"actual",
						"pass",
						"message"
					],
					"type": "object"
				},
				"type": "array"
			},
			"scenarioId": {"type": "string"},
			"schema": {"const": OUTCOME_SCHEMA},
			"stepId": {"type": "string"},
			"summary": {
				"additionalProperties": false,
				"properties": {
					"failed": {"minimum": 0, "type": "integer"},
					"passed": {"minimum": 0, "type": "integer"},
					"total": {"minimum": 0, "type": "integer"}
				},
				"required": ["total", "passed", "failed"],
				"type": "object"
			},
			"verdict": {"enum": ["PASS", "FAIL"]}
		},
		"required": [
			"schema",
			"scenarioId",
			"stepId",
			"generatedAt",
			"results",
			"summary",
			"verdict"
		],
		"title": "Land verification outcome",
		"type": "object"
	})
}

/// Emits the standalone outcome JSON Schema artifact.
pub fn JSON_Schema() -> String {

	let Schema = json!({
		"$defs": {
			"Assertion": Schema_Value(),
			"Outcome": Outcome_Schema_Value()
		},
		"$id": OUTCOME_SCHEMA,
		"$ref": "#/$defs/Outcome",
		"$schema": "https://json-schema.org/draft/2020-12/schema",
		"description": "Typed assertion evidence emitted by Maintain Test --Scenario.",
		"title": "Land verification outcome"
	});

	let mut Text = serde_json::to_string_pretty(&Schema)
		.unwrap_or_else(|_| String::from("{}"));

	Text.push('\n');

	Text
}

/// Validates one Evidence row: ID is required.
pub fn Validate_Evidence(Body: &Evidence) -> Result<(), String> {

	if Body.ID.trim().is_empty() {
		return Err(String::from("ScenarioEvidence: ID is required"));
	}

	Ok(())
}

// Canonical ScenarioEvidence Container kind (`Body = Evidence`).
Carrier::Define_Container_Kind!(
	EvidenceKind,

	"ScenarioEvidence",

	Evidence,

	Columns = ["ID", "Kind", "Path", "Expected", "Actual", "Pass", "Message"],

	Validate = Validate_Evidence
);

/// Canonical Container row for one Evidence.
pub type EvidenceContainer = Carrier::Row<EvidenceKind>;

impl Evidence {

	/// Wraps this Evidence row as one canonical Container row.
	pub fn As_Container(&self) -> EvidenceContainer {
		EvidenceContainer::From_Body(
			format!("ScenarioEvidence:{}", self.ID),

			self.clone(),
		)
	}
}

// Canonical ScenarioOutcome_Summary Container kind (`Body = Outcome_Summary`).
Carrier::Define_Container_Kind!(
	Outcome_SummaryKind,

	"ScenarioOutcome_Summary",

	Outcome_Summary,

	Columns = ["Total", "Passed", "Failed"]
);

/// Canonical Container row for one Outcome_Summary.
pub type Outcome_SummaryContainer = Carrier::Row<Outcome_SummaryKind>;

impl Outcome_Summary {

	/// Wraps this Outcome_Summary row as one canonical Container row.
	pub fn As_Container(&self) -> Outcome_SummaryContainer {
		Outcome_SummaryContainer::From_Body(
			format!("ScenarioOutcome_Summary:{}", self.Total),

			self.clone(),
		)
	}
}

/// Validates one Outcome row: Schema is required.
pub fn Validate_Outcome(Body: &Outcome) -> Result<(), String> {

	if Body.Schema.trim().is_empty() {
		return Err(String::from("ScenarioOutcome: Schema is required"));
	}

	Ok(())
}

// Canonical ScenarioOutcome Container kind (`Body = Outcome`).
Carrier::Define_Container_Kind!(
	OutcomeKind,

	"ScenarioOutcome",

	Outcome,

	Columns = [
		"Schema",

		"Scenario_ID",

		"Step_ID",

		"Observation",

		"Generated_At",

		"Results",

		"Summary",

		"Verdict"
	],

	Validate = Validate_Outcome
);

/// Canonical Container row for one Outcome.
pub type OutcomeContainer = Carrier::Row<OutcomeKind>;

impl Outcome {

	/// Wraps this Outcome row as one canonical Container row.
	pub fn As_Container(&self) -> OutcomeContainer {
		OutcomeContainer::From_Body(
			format!("ScenarioOutcome:{}", self.Schema),

			self.clone(),
		)
	}
}

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};
