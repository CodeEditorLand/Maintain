//! # Validate::Check::Test_Applicability: static check of the applicability overlay
//!
//! ## Contract
//!
//! - Reads the owner-local upstream-test applicability overlay
//!   `Element/Rest/Test/Upstream/Applicability/land.json` and validates the
//!   same structural contract as the runtime reader
//!   (`Script/Test/lib/applicability.mjs::{loadApplicabilityProfile,
//!   normalizeApplicabilityRules, normalizeRule, normalizeRequires}`):
//!   - the document is a JSON object with `schema =
//!     "land.test.applicability.v1"` and a `rules` array;
//!   - every rule is an object with a non-empty `module`, a `class` in
//!     `intentional-variant`, `intentional-branding`,
//!     `environment-prerequisite`, `known-upstream-defect`, a non-empty
//!     `reason` and `evidence`, and at least one of `title` / `titles` /
//!     `titleRegex` / `titlePatterns`;
//!   - declared titles and patterns are non-empty and unique inside one rule,
//!     every pattern compiles as a regular expression, and a missing `id`
//!     synthesizes `<module>#<index>`;
//!   - rule ids are unique across the profile;
//!   - `requires` (optional) only uses `brandProfile`, `variant`,
//!     `capabilities` and `fixture`; `brandProfile`/`variant` are a non-empty
//!     string or non-empty string array; `capabilities` maps names to booleans;
//!     `fixture` is `{ path: non-empty string, sha256: 64 hex }`.
//! - `MUST` report every violation, not stop at the first (mechanism: one
//!   `Vec<String>` of problems, one `Error` row per problem).
//! - `MUST NOT` write anything or execute any test (mechanism: read-only
//!   helpers only).
//!
//! ## Limits
//!
//! - This is a static contract check, not test execution: it proves the overlay
//!   is well-formed and consistent, never that a listed title matches a failing
//!   upstream test. The runtime reader stays the authority for applicability
//!   decisions.
//! - Regular-expression syntax is checked with Rust `regex`; a JavaScript-only
//!   construct would be rejected here even if `new RegExp` accepted it. The
//!   authored profile uses no such construct.
//! - `generatedFrom`, `profile` and `description` are informational metadata in
//!   the reader and are not required by this check.

use std::path::Path;

use crate::Validate::{Options, Report, Repository::Read_JSON};

/// Relative path of the authored upstream-test applicability profile.
pub const Profile_Relative:&str =
	"Element/Rest/Test/Upstream/Applicability/land.json";

/// Schema id accepted by the runtime applicability reader.
pub const Schema:&str = "land.test.applicability.v1";

/// Closed vocabulary of applicability classes.
pub const Classes:&[&str] = &[
	"intentional-variant",

	"intentional-branding",

	"environment-prerequisite",

	"known-upstream-defect",
];

/// Keys accepted inside a rule's `requires` block.
const Requires_Keys:&[&str] =
	&["brandProfile", "variant", "capabilities", "fixture"];

/// Counts of a structurally valid profile.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Summary {

	/// Number of rules.
	pub Rules:usize,

	/// Exact titles declared across rules.
	pub Titles:usize,

	/// Title patterns declared across rules.
	pub Patterns:usize,

	/// Rules carrying a non-empty `requires` block.
	pub Conditional:usize,
}

fn Non_Empty_String(Value:Option<&serde_json::Value>) -> bool {

	Value
		.and_then(serde_json::Value::as_str)
		.map(|Text| !Text.is_empty())
		.unwrap_or(false)
}

fn Non_Empty_Trimmed(Value:Option<&serde_json::Value>) -> bool {

	Value
		.and_then(serde_json::Value::as_str)
		.map(|Text| !Text.trim().is_empty())
		.unwrap_or(false)
}

fn String_Or_List(Value:&serde_json::Value) -> bool {

	match Value {
		serde_json::Value::String(Text) => !Text.is_empty(),

		serde_json::Value::Array(Items) => {
			!Items.is_empty()

				&& Items.iter().all(|Each| Non_Empty_String(Some(Each)))
		},

		_ => false,
	}
}

fn Validate_Requires(
	Requires:&serde_json::Value,

	Label:&str,

	Problems:&mut Vec<String>,
) -> bool {

	match Requires {
		serde_json::Value::Null => return false,

		serde_json::Value::Object(Table) => {
			for Key in Table.keys() {
				if !Requires_Keys.contains(&Key.as_str()) {
					Problems.push(format!(
						"applicability rule {Label}: unknown requires key {Key:?} (allowed: {})",

						Requires_Keys.join(", ")
					));
				}
			}

			if let Some(Brand) = Table.get("brandProfile") {
				if !String_Or_List(Brand) {
					Problems.push(format!(
						"applicability rule {Label}: requires.brandProfile must be a non-empty string or non-empty string array"
					));
				}
			}

			if let Some(Variant) = Table.get("variant") {
				if !String_Or_List(Variant) {
					Problems.push(format!(
						"applicability rule {Label}: requires.variant must be a non-empty string or non-empty string array"
					));
				}
			}

			if let Some(Capabilities) = Table.get("capabilities") {
				match Capabilities {
					serde_json::Value::Object(Entries) => {
						for (Name, Expected) in Entries {
							if !Expected.is_boolean() {
								Problems.push(format!(
									"applicability rule {Label}: requires.capabilities.{Name} must be a boolean"
								));
							}
						}
					},

					_ => Problems.push(format!(
						"applicability rule {Label}: requires.capabilities must be an object mapping capability names to booleans"
					)),
				}
			}

			if let Some(Fixture) = Table.get("fixture") {
				match Fixture {
					serde_json::Value::Object(Fields) => {
						if !Non_Empty_String(Fields.get("path")) {
							Problems.push(format!(
								"applicability rule {Label}: requires.fixture.path must be a non-empty string"
							));
						}

						let Sha_Ok = Fields
							.get("sha256")
							.and_then(serde_json::Value::as_str)
							.map(Hosted::Digest::Is_Valid::Fn)
							.unwrap_or(false);

						if !Sha_Ok {
							Problems.push(format!(
								"applicability rule {Label}: requires.fixture.sha256 must be a 64-character hex SHA-256"
							));
						}
					},

					_ => {
						Problems.push(format!(
							"applicability rule {Label}: requires.fixture must be {{ path, sha256 }}"
						))
					},
				}
			}

			!Table.is_empty()
		},

		_ => {
			Problems.push(format!(
				"applicability rule {Label}: requires must be an object"
			));

			false
		},
	}
}

fn Validate_Rule(
	Rule:&serde_json::Value,

	Index:usize,

	Problems:&mut Vec<String>,

	Summary:&mut Summary,
) -> Option<String> {

	let Table = match Rule.as_object() {
		Some(Table) => Table,

		None => {
			Problems.push(format!(
				"applicability rule at index {Index} must be an object"
			));

			return None;
		},
	};

	let Module = Table.get("module").and_then(serde_json::Value::as_str);

	if Module.map(|Text| Text.is_empty()).unwrap_or(true) {
		Problems.push(format!(
			"applicability rule at index {Index}: module must be a non-empty string"
		));
	}

	let Module_Text = Module.unwrap_or("");

	let ID = match Table.get("id").and_then(serde_json::Value::as_str) {
		Some(Text) if !Text.is_empty() => Text.to_string(),

		_ => format!("{Module_Text}#{Index}"),
	};

	let Label = format!("{ID:?}");

	let Class_Ok = Table
		.get("class")
		.and_then(serde_json::Value::as_str)
		.map(|Class| Classes.contains(&Class))
		.unwrap_or(false);

	if !Class_Ok {
		Problems.push(format!(
			"applicability rule {Label}: class must be one of {}",

			Classes.join(", ")
		));
	}

	if !Non_Empty_Trimmed(Table.get("reason")) {
		Problems.push(format!(
			"applicability rule {Label}: reason must be a non-empty string"
		));
	}

	if !Non_Empty_Trimmed(Table.get("evidence")) {
		Problems.push(format!(
			"applicability rule {Label}: evidence must be a non-empty string"
		));
	}

	let mut Titles:Vec<String> = Vec::new();

	let mut Patterns:Vec<String> = Vec::new();

	let mut Add_Title = |Title:Option<&serde_json::Value>,

	                     Titles:&mut Vec<String>,

	                     Problems:&mut Vec<String>| {
		match Title {
		Some(serde_json::Value::String(Text)) if !Text.is_empty() => {
			if Titles.contains(Text) {
				Problems.push(format!(
					"applicability rule {Label}: duplicate title {Text:?}"
				));
			} else {
				Titles.push(Text.clone());
			}
		},

		_ => Problems.push(format!(
			"applicability rule {Label}: every declared title must be a non-empty string"
		)),
	}
	};

	if let Some(Title) = Table.get("title") {
		Add_Title(Some(Title), &mut Titles, Problems);
	}

	if let Some(Value) = Table.get("titles") {
		match Value.as_array() {
			Some(Items) => {
				for Each in Items {
					Add_Title(Some(Each), &mut Titles, Problems);
				}
			},

			None => {
				Problems.push(format!(
					"applicability rule {Label}: titles must be an array of exact test titles"
				))
			},
		}
	}

	let mut Add_Pattern =
		|Pattern:Option<&serde_json::Value>,

		 Patterns:&mut Vec<String>,

		 Problems:&mut Vec<String>| {
			match Pattern {
		Some(serde_json::Value::String(Text)) if !Text.is_empty() => {
			if Patterns.contains(Text) {
				Problems.push(format!(
					"applicability rule {Label}: duplicate title pattern {Text:?}"
				));
			} else {
				Patterns.push(Text.clone());
			}
		},

		_ => Problems.push(format!(
			"applicability rule {Label}: every title pattern must be a non-empty regex source"
		)),
	}
		};

	if let Some(Pattern) = Table.get("titleRegex") {
		Add_Pattern(Some(Pattern), &mut Patterns, Problems);
	}

	if let Some(Value) = Table.get("titlePatterns") {
		match Value.as_array() {
			Some(Items) => {
				for Each in Items {
					Add_Pattern(Some(Each), &mut Patterns, Problems);
				}
			},

			None => Problems.push(format!(
				"applicability rule {Label}: titlePatterns must be an array of regex sources"
			)),
		}
	}

	if Titles.is_empty() && Patterns.is_empty() {
		Problems.push(format!(
			"applicability rule {Label}: declares no title/titles/titleRegex/titlePatterns"
		));
	}

	for Source in &Patterns {
		if let Err(Error) = Hosted::Regex::Compile::Fn(Source) {
			Problems.push(format!(
				"applicability rule {Label}: invalid title pattern {Source:?}: {Error}"
			));
		}
	}

	let Conditional = match Table.get("requires") {
		Some(Requires) => Validate_Requires(Requires, &Label, Problems),

		None => false,
	};

	Summary.Rules += 1;

	Summary.Titles += Titles.len();

	Summary.Patterns += Patterns.len();

	if Conditional {
		Summary.Conditional += 1;
	}

	Some(ID)
}

/// Validate one parsed applicability profile; returns every structural problem.
pub fn Validate_Profile(
	Value:&serde_json::Value,
) -> Result<Summary, Vec<String>> {

	let mut Problems:Vec<String> = Vec::new();

	let mut Summary = Summary::default();

	let Table = match Value.as_object() {
		Some(Table) => Table,

		None => {
			return Err(vec![String::from(
				"applicability profile must be a JSON object",
			)]);
		},
	};

	match Table.get("schema").and_then(serde_json::Value::as_str) {
		Some(Schema_Value) if Schema_Value == Schema => {},

		Other => {
			Problems.push(format!(
				"applicability profile has schema {:?}; expected {:?}",

				Other.unwrap_or("<missing>"),

				Schema
			))
		},
	}

	let Rules = match Table.get("rules").and_then(serde_json::Value::as_array) {
		Some(Rules) => Rules,

		None => {
			Problems.push(String::from(
				"applicability profile must be a rules array or an object with a rules array",
			));

			return Err(Problems);
		},
	};

	let mut IDs:Vec<String> = Vec::new();

	for (Index, Rule) in Rules.iter().enumerate() {
		if let Some(ID) =
			Validate_Rule(Rule, Index, &mut Problems, &mut Summary)

		{
			if IDs.contains(&ID) {
				Problems.push(format!(
					"applicability profile has duplicate rule id {ID:?}"
				));
			} else {
				IDs.push(ID);
			}
		}
	}

	match Problems.is_empty() {
		true => Ok(Summary),

		false => Err(Problems),
	}
}

/// Validate one applicability profile file; returns every structural problem.
pub fn Validate_File(Path:&Path) -> Result<Summary, Vec<String>> {

	let Value = Read_JSON(Path).map_err(|Error| vec![Error])?;

	Validate_Profile(&Value)
}

/// Run the test-applicability static check; returns a report.
pub fn Run(Options:&Options::Struct) -> Report::Report {

	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("test-applicability");

	let Profile_Path = Root.join(Profile_Relative);

	match Validate_File(&Profile_Path) {
		Ok(Summary) => {
			Report.Pass(
				"applicability profile",

				&format!(
					"{} rule(s), {} exact title(s), {} title pattern(s), {} conditional rule(s)",

					Summary.Rules,

					Summary.Titles,

					Summary.Patterns,

					Summary.Conditional
				),
			);
		},

		Err(Problems) => {
			for Problem in Problems {
				Report.Error("applicability profile", &Problem);
			}
		},
	}

	Report
}
