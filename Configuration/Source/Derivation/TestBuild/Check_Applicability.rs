//! # Derivation::TestBuild::Check_Applicability: one helper leaf of the test-build contract
//!
//! ## Contract
//!
//! - `Fn`: the former `TestBuild::Check_Applicability` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Derivation::TestBuild` router; contract behavior is unchanged.

/// Validate the declarative applicability overlay's authored shape.
pub(super) fn Fn(
	Source: &str,

	Problems: &mut Vec<String>,
) -> (usize, usize) {
	let JSON: serde_json::Value = match serde_json::from_str(Source) {
		Ok(Value) => Value,

		Err(Why) => {
			Problems.push(format!(
				"applicability-invalid-json: overlay is not valid JSON: {Why}"
			));

			return (0, 0);
		},
	};

	match JSON.get("schema").and_then(serde_json::Value::as_str) {
		Some(Schema) if Schema == Applicability_Schema => {},

		Some(Other) => {
			Problems.push(format!(
				"applicability-schema: schema `{Other}` is not \
			 `{Applicability_Schema}`"
			))
		},

		None => {
			Problems.push(String::from(
				"applicability-schema: overlay has no `schema` string",
			))
		},
	}

	for Field in ["profile", "description"] {
		if JSON
			.get(Field)
			.and_then(serde_json::Value::as_str)
			.map(str::trim)
			.unwrap_or("")
			.is_empty()
		{
			Problems.push(format!(
				"applicability-field: `{Field}` must be a non-empty string"
			));
		}
	}

	match JSON.get("generatedFrom").and_then(serde_json::Value::as_array) {
		Some(Items)
			if !Items.is_empty()
				&& Items.iter().all(|Each| {
					Each.as_str().is_some_and(|Text| !Text.trim().is_empty())
				}) => {},

		_ => {
			Problems.push(String::from(
				"applicability-field: `generatedFrom` must be a non-empty array \
			 of non-empty strings",
			))
		},
	}

	let Rules = match JSON.get("rules").and_then(serde_json::Value::as_array) {
		Some(Rules) if !Rules.is_empty() => Rules,

		_ => {
			Problems.push(String::from(
				"applicability-rules: `rules` must be a non-empty array",
			));

			return (0, 0);
		},
	};

	let mut Seen_IDs: BBTreeSet<String> = BBTreeSet::new();

	let mut Seen_Titles: BBTreeSet<(String, String)> = BBTreeSet::new();

	let mut Titles = 0usize;

	for (Index, Rule) in Rules.iter().enumerate() {
		let Label = Rule
			.get("id")
			.and_then(serde_json::Value::as_str)
			.map(str::to_string)
			.unwrap_or_else(|| format!("rules[{Index}]"));

		let ID = Rule
			.get("id")
			.and_then(serde_json::Value::as_str)
			.unwrap_or("")
			.trim();

		if ID.is_empty() {
			Problems.push(format!(
				"applicability-rule: {Label}: `id` must be a non-empty string"
			));
		} else if !Seen_IDs.insert(ID.to_string()) {
			Problems.push(format!("applicability-rule: duplicate id `{ID}`"));
		}

		let Module = Rule
			.get("module")
			.and_then(serde_json::Value::as_str)
			.unwrap_or("");

		if !(Module.starts_with("vs/")
			&& Module.ends_with(".test")
			&& !Module.contains('\\')
			&& !Module.contains(".."))
		{
			Problems.push(format!(
				"applicability-rule: {Label}: `module` `{Module}` must be a \
				 relative `vs/.../*.test` upstream module id"
			));
		}

		match Rule.get("class").and_then(serde_json::Value::as_str) {
			Some(Class) if APPLICABILITY_CLASSES.contains(&Class) => {},

			Some(Class) => {
				Problems.push(format!(
					"applicability-rule: {Label}: class `{Class}` is not one of {}",
					APPLICABILITY_CLASSES.join(", ")
				))
			},

			None => {
				Problems.push(format!(
					"applicability-rule: {Label}: `class` is required"
				))
			},
		}

		for Field in ["reason", "evidence"] {
			if Rule
				.get(Field)
				.and_then(serde_json::Value::as_str)
				.map(str::trim)
				.unwrap_or("")
				.is_empty()
			{
				Problems.push(format!(
					"applicability-rule: {Label}: `{Field}` must be a \
					 non-empty string"
				));
			}
		}

		let mut Rule_Titles: Vec<String> = Vec::new();

		if let Some(Value) = Rule.get("title") {
			match Value.as_str() {
				Some(Title) if !Title.is_empty() => {
					Rule_Titles.push(Title.to_string())
				},

				_ => {
					Problems.push(format!(
						"applicability-rule: {Label}: `title` must be a non-empty \
					 string"
					))
				},
			}
		}

		if let Some(Value) = Rule.get("titles") {
			match Value.as_array() {
				Some(Items) => {
					for Item in Items {
						match Item.as_str() {
							Some(Title) if !Title.is_empty() => {
								if Rule_Titles.iter().any(|Seen| Seen == Title)
								{
									Problems.push(format!(
										"applicability-rule: {Label}: \
										 duplicate title `{Title}`"
									));
								} else {
									Rule_Titles.push(Title.to_string());
								}
							},

							_ => {
								Problems.push(format!(
									"applicability-rule: {Label}: every `titles` \
								 entry must be a non-empty string"
								))
							},
						}
					}
				},

				None => {
					Problems.push(format!(
						"applicability-rule: {Label}: `titles` must be an array \
					 of exact test titles"
					))
				},
			}
		}

		let mut Patterns = 0usize;

		for Field in ["titleRegex", "titlePatterns"] {
			if let Some(Value) = Rule.get(Field) {
				match Value {
					serde_json::Value::String(Pattern)
						if !Pattern.is_empty() =>
					{
						Patterns += 1;
					},

					serde_json::Value::Array(Items) => {
						for Item in Items {
							match Item.as_str() {
								Some(Pattern) if !Pattern.is_empty() => {
									Patterns += 1;
								},

								_ => {
									Problems.push(format!(
										"applicability-rule: {Label}: every \
									 `{Field}` entry must be a non-empty regex \
									 source"
									))
								},
							}
						}
					},

					_ => {
						Problems.push(format!(
							"applicability-rule: {Label}: `{Field}` must be a \
						 regex source or array of sources"
						))
					},
				}
			}
		}

		if Rule_Titles.is_empty() && Patterns == 0 {
			Problems.push(format!(
				"applicability-rule: {Label}: declares no \
				 title/titles/titleRegex/titlePatterns"
			));
		}

		for Title in &Rule_Titles {
			if !Seen_Titles.insert((Module.to_string(), Title.clone())) {
				Problems.push(format!(
					"applicability-rule: {Label}: title `{Title}` is already \
					 claimed for module `{Module}`"
				));
			}
		}

		Titles += Rule_Titles.len();

		if let Some(Requires) = Rule.get("requires") {
			match Requires.as_object() {
				Some(Map) => {
					for (Key, Value) in Map {
						match Key.as_str() {
							"brandProfile" | "variant" => {
								if !(match Value {
									serde_json::Value::String(Text) => {
										!Text.trim().is_empty()
									},

									serde_json::Value::Array(Items) => {
										!Items.is_empty()
											&& Items.iter().all(|Item| {
												Item.as_str().is_some_and(
													|Text| {
														!Text.trim().is_empty()
													},
												)
											})
									},

									_ => false,
								}) {
									Problems.push(format!(
										"applicability-rule: {Label}: \
										 requires.{Key} must be a non-empty \
										 string or array of strings"
									));
								}
							},

							"capabilities" => {
								if !Value.as_object().is_some_and(
									|Capabilities| {
										!Capabilities.is_empty()
											&& Capabilities.values().all(
												serde_json::Value::is_boolean,
											)
									},
								) {
									Problems.push(format!(
										"applicability-rule: {Label}: \
										 requires.capabilities must map \
										 capability names to booleans"
									));
								}
							},

							"fixture" => {
								if !Value.as_object().is_some_and(|Fixture| {
									Fixture
										.get("path")
										.and_then(serde_json::Value::as_str)
										.is_some_and(|Path| {
											!Path.trim().is_empty()
										})
										&& Fixture
											.get("sha256")
											.and_then(serde_json::Value::as_str)
											.is_some_and(|SHA| {
												SHA.len() == 64
													&& SHA.chars().all(|Each| {
														Each.is_ascii_hexdigit()
															&& !Each
																.is_ascii_uppercase(
																)
													})
											})
								}) {
									Problems.push(format!(
										"applicability-rule: {Label}: \
										 requires.fixture must be {{ path, \
										 sha256 }} with a 64-character \
										 lowercase hex digest"
									));
								}
							},

							Other => {
								Problems.push(format!(
									"applicability-rule: {Label}: unknown requires \
								 key `{Other}` (allowed: {})",
									REQUIRES_KEYS.join(", ")
								))
							},
						}
					}
				},

				None => {
					Problems.push(format!(
						"applicability-rule: {Label}: `requires` must be an object"
					))
				},
			}
		}
	}

	(Rules.len(), Titles)
}


use super::Applicability_Schema::Const as Applicability_Schema;
use super::Applicability_Classes::Const as APPLICABILITY_CLASSES;
use super::Requires_Keys::Const as REQUIRES_KEYS;

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Hosted::{
	Certificate::Invariant,
	Derivation::{
		Artifact,
		Certificate,
		Context,
		Domain as DerivationDomain,
		Error,
		Finding,
		Fingerprint,
		Machine,
		Severity,
	},
};
