//! # Test::Scenario::Schema: parse, validate and emit the scenario schema
//!
//! ## Contract
//!
//! - `Parse(Text) -> Result<Definition, String>`: parses one TOML scenario
//!   document into the typed `Model::Definition`, validates it and fills the
//!   normalized titles.
//! - `Validate(&Definition) -> Result<(), String>`: refuses a wrong `Schema`,
//!   an empty `ID` or `Adapter`, an empty step list, an empty step `ID`, a
//!   duplicate step `ID`, an unknown `Expect`, or an argument an action does
//!   not consume.
//! - `JSON() -> String`: emits the typed scenario JSON Schema artifact
//!   (`land.scenario-runner.schema/1`) describing every key and every action.
//! - `Action_Arguments(Action) -> &'static [&'static str]`: the closed argument
//!   vocabulary of one action; the validator and the emitted schema both read
//!   this one table.
//! - `MUST` derive the accepted action list from `Model::Action`; adding an
//!   action means extending the `Action` enum and this one argument table.
//!
//! ## Limits
//!
//! - Validates shape and vocabulary only; it does not inspect the files or
//!   endpoints an action will touch.

/// The arguments one action consumes.
pub fn Action_Arguments(Action:&Action) -> &'static [&'static str] {
	match Action {
		Action::Note => &["text"],

		Action::AssertEqual => &["left", "right"],

		Action::ReplRequest => {
			&["payload", "expect", "host", "port", "timeout_ms"]
		},

		Action::ReplEvaluate => {
			&["javascript", "expect", "host", "port", "timeout_ms"]
		},

		Action::CDPEvaluate => {
			&["expression", "expect", "host", "port", "timeout_ms"]
		},

		Action::HTTPGet => {
			&["url", "expect_status", "sample_bytes", "timeout_ms"]
		},

		Action::LogLocate => &["explicit_path", "logs_directory"],

		Action::LogAnalyze => {
			&[
				"explicit_path",
				"logs_directory",
				"expect_present",
				"expect_error_lines",
				"expect_failed_activations",
				"expect_git_errors",
			]
		},

		Action::ProcessRun => {
			&[
				"program",
				"arguments",
				"working_directory",
				"timeout_ms",
				"expect_code",
			]
		},

		Action::ProcessLaunch => {
			&["name", "program", "arguments", "working_directory", "timeout_ms"]
		},

		Action::FixtureWorkspace => {
			&["name", "modified_file", "untracked_file"]
		},

		Action::ParityEnvironment => {
			&["workspace", "extension_root", "extension_mode", "expect_pass"]
		},

		Action::ParityPackage => &["directory"],

		Action::ParityExtension => &["directory"],

		Action::ParityPlan => {
			&[
				"run_directory",
				"extension_source",
				"extension_mode",
				"active_file",
				"modified_file",
				"untracked_file",
			]
		},

		Action::ParityReport => &["output"],
	}
}

/// Parses, validates and normalizes one TOML scenario document.
pub fn Parse(Text:&str) -> Result<Definition, String> {
	let Parsed = toml::from_str::<Definition>(Text)
		.map_err(|Cause| format!("scenario TOML: {Cause}"))?;

	Validate(&Parsed)?;

	Ok(Normalize(Parsed))
}

/// Validates one typed scenario definition.
pub fn Validate(Value:&Definition) -> Result<(), String> {
	if Value.Schema != SCENARIO_SCHEMA {
		return Err(format!(
			"scenario Schema must be `{SCENARIO_SCHEMA}`, found `{}`",
			Value.Schema
		));
	}

	if Value.ID.trim().is_empty() {
		return Err(String::from("scenario ID is required"));
	}

	if Value.Adapter.trim().is_empty() {
		return Err(format!("scenario {} needs an Adapter", Value.ID));
	}

	if Value.Steps.is_empty() {
		return Err(format!("scenario {} needs at least one step", Value.ID));
	}

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for (Index, Step) in Value.Steps.iter().enumerate() {
		if Step.ID.trim().is_empty() {
			return Err(format!(
				"scenario {} step {} needs an ID",
				Value.ID,
				Index + 1
			));
		}

		if !Seen.insert(Step.ID.clone()) {
			return Err(format!(
				"scenario {} has duplicate step ID {}",
				Value.ID, Step.ID
			));
		}

		if let Some(Expect) = Step.Expect.as_deref() {
			if !matches!(Expect, "pass" | "fail" | "skip") {
				return Err(format!(
					"scenario {} step {} has unknown Expect `{Expect}`",
					Value.ID, Step.ID
				));
			}
		}

		let Allowed = Action_Arguments(&Step.Action);

		for Key in Step.Arguments.keys() {
			if !Allowed.contains(&Key.as_str()) {
				return Err(format!(
					"scenario {} step {} action {} does not consume argument `{Key}`",
					Value.ID,
					Step.ID,
					Step.Action.Label()
				));
			}
		}
	}

	Ok(())
}

/// Emits the scenario JSON Schema artifact.
pub fn JSON() -> String {
	let Actions:Vec<&str> = vec![
		Action::Note.Label(),
		Action::AssertEqual.Label(),
		Action::ReplRequest.Label(),
		Action::ReplEvaluate.Label(),
		Action::CDPEvaluate.Label(),
		Action::HTTPGet.Label(),
		Action::LogLocate.Label(),
		Action::LogAnalyze.Label(),
		Action::ProcessRun.Label(),
		Action::ProcessLaunch.Label(),
		Action::FixtureWorkspace.Label(),
		Action::ParityEnvironment.Label(),
		Action::ParityPackage.Label(),
		Action::ParityExtension.Label(),
		Action::ParityPlan.Label(),
		Action::ParityReport.Label(),
	];

	let Schema = serde_json::json!({
		"$schema": "https://json-schema.org/draft/2020-12/schema",
		"$id": SCHEMA_ARTIFACT,
		"title": "Land scenario definition",
		"description": "Declarative TOML scenario consumed by Maintain Test --Scenario.",
		"type": "object",
		"additionalProperties": false,
		"required": ["ID", "Steps"],
		"properties": {
			"Schema": {
				"type": "string",
				"const": SCENARIO_SCHEMA
			},
			"ID": {
				"type": "string",
				"minLength": 1
			},
			"Title": {
				"type": "string"
			},
			"Adapter": {
				"type": "string",
				"minLength": 1
			},
			"Description": {
				"type": "string"
			},
			"Metadata": {
				"type": "object",
				"additionalProperties": {
					"type": "string"
				}
			},
			"Steps": {
				"type": "array",
				"minItems": 1,
				"items": {
					"type": "object",
					"additionalProperties": false,
					"required": ["ID"],
					"properties": {
						"ID": {
							"type": "string",
							"minLength": 1
						},
						"Area": {
							"type": "string"
						},
						"Title": {
							"type": "string"
						},
						"Action": {
							"type": "string",
							"enum": Actions
						},
						"Arguments": {
							"type": "object",
							"additionalProperties": {
								"type": "string"
							}
						},
						"Expect": {
							"type": "string",
							"enum": ["pass", "fail", "skip"]
						}
					}
				}
			}
		}
	});

	let mut Text = serde_json::to_string_pretty(&Schema)
		.unwrap_or_else(|_| String::from("{}"));

	Text.push('\n');

	Text
}

/// The argument vocabulary of every action, for callers that render docs.
pub fn Vocabulary() -> Vec<(&'static str, &'static [&'static str])> {
	let mut Rows = Vec::new();

	for Action in [
		Action::Note,
		Action::AssertEqual,
		Action::ReplRequest,
		Action::ReplEvaluate,
		Action::CDPEvaluate,
		Action::HTTPGet,
		Action::LogLocate,
		Action::LogAnalyze,
		Action::ProcessRun,
		Action::ProcessLaunch,
		Action::FixtureWorkspace,
		Action::ParityEnvironment,
		Action::ParityPackage,
		Action::ParityExtension,
		Action::ParityPlan,
		Action::ParityReport,
	] {
		Rows.push((Action.Label(), Action_Arguments(&Action)));
	}

	Rows
}

use std::collections::BTreeSet;

use super::Model::{
	Action,
	Definition,
	Normalize,
	SCENARIO_SCHEMA,
	SCHEMA_ARTIFACT,
};
