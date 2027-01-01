//! # Scenario::Schema: parse, validate and emit the scenario schema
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

/// Every declared action, in catalog order. The schema emitter and the
/// vocabulary both read this one list so adding an action cannot drift.
pub const ALL_ACTIONS: &[Action] = &[
	Action::Note,

	Action::AssertEqual,

	Action::Assert,

	Action::ConformanceAssert,

	Action::Observe,

	Action::ReplRequest,

	Action::ReplEvaluate,

	Action::CDPEvaluate,

	Action::WorkbenchCommand,

	Action::HTTPGet,

	Action::LogLocate,

	Action::LogAnalyze,

	Action::ProcessRun,

	Action::ProcessLaunch,

	Action::PackagedLaunch,

	Action::ExtensionSuite,

	Action::FixtureWorkspace,

	Action::ExtensionFixture,

	Action::GitFixture,

	Action::GitObserve,

	Action::GitStage,

	Action::GitUnstage,

	Action::PackageBinding,

	Action::Diagnostics,

	Action::ParityEnvironment,

	Action::ParityPackage,

	Action::ParityExtension,

	Action::ParityPlan,

	Action::ParityReport,
];

/// The arguments one action consumes.
pub fn Action_Arguments(Action: &Action) -> &'static [&'static str] {

	match Action {
		Action::Note => &["text"],

		Action::AssertEqual => &["left", "right"],

		Action::Assert => &["assertions", "actual", "observation", "output"],

		Action::ConformanceAssert => &["invariants", "actual", "output"],

		Action::Observe => {
			&[
				"observer",

				"name",

				"host",

				"port",

				"timeout_ms",

				"assertions",

				"output",

				"ready_path",

				"ready_when",

				"ready_timeout_ms",
			]
		},

		Action::ReplRequest => {
			&[
				"payload",

				"expect",

				"host",

				"port",

				"timeout_ms",

				"assertions",

				"output",

				"name",
			]
		},

		Action::ReplEvaluate => {
			&[
				"javascript",

				"expect",

				"host",

				"port",

				"timeout_ms",

				"assertions",

				"output",

				"name",
			]
		},

		Action::CDPEvaluate => {
			&[
				"expression",

				"expect",

				"host",

				"port",

				"timeout_ms",

				"assertions",

				"output",

				"name",
			]
		},

		Action::WorkbenchCommand => {
			&[
				"command",

				"args",

				"scm_path",

				"workspace_file",

				"timeout_ms",

				"name",

				"expect",

				"assertions",

				"output",
			]
		},

		Action::HTTPGet => {
			&[
				"url",

				"expect_status",

				"sample_bytes",

				"timeout_ms",

				"assertions",

				"output",

				"name",
			]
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

				"assertions",

				"output",

				"name",
			]
		},

		Action::ProcessRun => {
			&[
				"program",

				"arguments",

				"working_directory",

				"timeout_ms",

				"expect_code",

				"environment",

				"stdout_log",

				"stderr_log",
			]
		},

		Action::ProcessLaunch => {
			&[
				"name",

				"program",

				"arguments",

				"working_directory",

				"timeout_ms",

				"environment",

				"stdout_log",

				"stderr_log",
			]
		},

		Action::PackagedLaunch => {
			&[
				"name",

				"package_directory",

				"workspace",

				"arguments",

				"fixture",

				"extension_root",

				"extension_mode",

				"host",

				"cdp_port",

				"repl_port",

				"ready_timeout_ms",

				"grace_ms",

				"stdout_log",

				"stderr_log",

				"observation",

				"assertions",

				"output",
			]
		},

		Action::ExtensionSuite => {
			&[
				"package_directory",

				"manifest",

				"target_root",

				"suite",

				"user_data_dir",

				"timeout_ms",

				"expect_code",

				"observation",

				"assertions",

				"output",
			]
		},

		Action::FixtureWorkspace => {
			&[
				"name",

				"fixture_root",

				"modified_file",

				"untracked_file",

				"modified_content",

				"untracked_content",
			]
		},

		Action::ExtensionFixture => {
			&[
				"extension_source",

				"snapshot_root",

				"stage",

				"name",

				"observation",

				"assertions",

				"output",
			]
		},

		Action::GitFixture => {
			&[
				"name",

				"root",

				"modified_file",

				"untracked_file",

				"staged_file",

				"baseline_commit",

				"git_program",

				"baseline_content",

				"modified_content",

				"untracked_content",

				"staged_content",

				"observation",
			]
		},

		Action::GitObserve => {
			&[
				"fixture",

				"observation",

				"assertions",

				"output",

				"ready_when",

				"ready_timeout_ms",
			]
		},

		Action::GitStage => {
			&[
				"fixture",

				"paths",

				"observation",

				"assertions",

				"output",

				"ready_when",

				"ready_timeout_ms",
			]
		},

		Action::GitUnstage => {
			&[
				"fixture",

				"paths",

				"observation",

				"assertions",

				"output",

				"ready_when",

				"ready_timeout_ms",
			]
		},

		Action::PackageBinding => {
			&[
				"package_directory",

				"extension_root",

				"require_launch",

				"require_prettier",

				"expected_sha256",

				"expected_pid",

				"expected_extension_root",

				"process_id",

				"observation",

				"assertions",

				"output",
			]
		},

		Action::Diagnostics => {
			&["observation", "assertions", "output", "reset"]
		},

		Action::ParityEnvironment => {
			&[
				"workspace",

				"extension_root",

				"extension_mode",

				"expect_pass",

				"observation",
			]
		},

		Action::ParityPackage => &["directory", "observation"],

		Action::ParityExtension => &["directory", "observation"],

		Action::ParityPlan => {
			&[
				"run_directory",

				"extension_source",

				"extension_mode",

				"active_file",

				"modified_file",

				"untracked_file",

				"observation",
			]
		},

		Action::ParityReport => {
			&[
				"output",

				"extension_mode",

				"expect_sha256",

				"expect_pid",

				"process_id",

				"extension_root",

				"require_binding",

				"require_launch",

				"require_prettier",
			]
		},
	}
}

/// Parses, validates and normalizes one TOML scenario document.
pub fn Parse(Text: &str) -> Result<Definition, String> {

	let Parsed = toml::from_str::<Definition>(Text)
		.map_err(|Cause| format!("scenario TOML: {Cause}"))?;

	Validate(&Parsed)?;

	Ok(Normalize(Parsed))
}

/// Validates one typed scenario definition.
pub fn Validate(Value: &Definition) -> Result<(), String> {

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

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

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

		if let Some(Text) = Step.Arguments.get("assertions") {
			if !Text.trim().is_empty() {
				super::Assertion::Parse_List(Text).map_err(|Error| {
					format!(
						"scenario {} step {} assertions: {Error}",

						Value.ID, Step.ID
					)
				})?;
			}
		}

		if matches!(Step.Action, Action::Assert) {
			if !Step
				.Arguments
				.get("assertions")
				.map(|Text| !Text.trim().is_empty())
				.unwrap_or(false)

			{
				return Err(format!(
					"scenario {} step {} action assert needs an assertions argument",

					Value.ID, Step.ID
				));
			}
		}

		if let Some(Text) = Step.Arguments.get("invariants") {
			if !Text.trim().is_empty() {
				super::Conformance::Parse_List(Text).map_err(|Error| {
					format!(
						"scenario {} step {} invariants: {Error}",

						Value.ID, Step.ID
					)
				})?;
			}
		}

		if matches!(Step.Action, Action::ConformanceAssert) {
			if !Step
				.Arguments
				.get("invariants")
				.map(|Text| !Text.trim().is_empty())
				.unwrap_or(false)

			{
				return Err(format!(
					"scenario {} step {} action conformance-assert needs an invariants argument",

					Value.ID, Step.ID
				));
			}
		}

		if matches!(Step.Action, Action::Observe) {
			if super::Observer::Expression(
				Step.Arguments
					.get("observer")
					.map(String::as_str)
					.unwrap_or(""),
			)
			.is_none()

			{
				return Err(format!(
					"scenario {} step {} observe needs a known observer: {}",

					Value.ID,

					Step.ID,

					super::Observer::Identifiers().join(", ")
				));
			}
		}
	}

	Ok(())
}

/// Emits the scenario JSON Schema artifact.
pub fn JSON() -> String {

	let Actions: Vec<&str> = ALL_ACTIONS.iter().map(Action::Label).collect();

	let Schema = serde_json::json!({
		"$id": SCHEMA_ARTIFACT,
		"$schema": "https://json-schema.org/draft/2020-12/schema",
		"additionalProperties": false,
		"description": "Declarative TOML scenario consumed by Maintain Test --Scenario.",
		"properties": {
			"Adapter": {
				"minLength": 1,
				"type": "string"
			},
			"Description": {
				"type": "string"
			},
			"ID": {
				"minLength": 1,
				"type": "string"
			},
			"Metadata": {
				"additionalProperties": {
					"type": "string"
				},
				"type": "object"
			},
			"Schema": {
				"const": SCENARIO_SCHEMA,
				"type": "string"
			},
			"Steps": {
				"items": {
					"additionalProperties": false,
					"properties": {
						"Action": {
							"enum": Actions,
							"type": "string"
						},
						"Area": {
							"type": "string"
						},
						"Arguments": {
							"additionalProperties": {
								"type": "string"
							},
							"type": "object"
						},
						"Expect": {
							"enum": ["pass", "fail", "skip"],
							"type": "string"
						},
						"ID": {
							"minLength": 1,
							"type": "string"
						},
						"Title": {
							"type": "string"
						}
					},
					"required": ["ID"],
					"type": "object"
				},
				"minItems": 1,
				"type": "array"
			},
			"Title": {
				"type": "string"
			}
		},
		"required": ["ID", "Steps"],
		"title": "Land scenario definition",
		"type": "object"
	});

	let mut Text = serde_json::to_string_pretty(&Schema)
		.unwrap_or_else(|_| String::from("{}"));

	Text.push('\n');

	Text
}

/// The argument vocabulary of every action, for callers that render docs.
pub fn Vocabulary() -> Vec<(&'static str, &'static [&'static str])> {

	let mut Rows = Vec::new();

	for Action in ALL_ACTIONS {
		Rows.push((Action.Label(), Action_Arguments(Action)));
	}

	Rows
}

use bbtree::unsync::BBTreeSet;

use super::Model::{
	Action,
	Definition,
	Normalize,
	SCENARIO_SCHEMA,
	SCHEMA_ARTIFACT,
};
