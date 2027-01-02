//! # Scenario::Runner::Execute::Adapter::WorkbenchCommand: execute one workbench command through the REPL, SCM resource-state script or CDP facade
//!
//! ## Contract
//!
//! - `Fn`: Builds the argv (including an optional `workspace_file` URI),
//!   executes the command through the REPL workbench facade, the SCM
//!   resource-state expression when `scm_path` is named, or the CDP facade
//!   fallback, records the observation and applies the optional typed
//!   assertions.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Adapter`; the parent module owns
//!   the shared contract.

/// Execute one workbench command through the REPL, SCM resource-state script or CDP facade.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	if Context.DryRun {
		return Skip(String::from(
			"dry run: workbench command suppressed",
		));
	}

	let Command = Arg_Or(Step, Context, "command", "");

	if Command.is_empty() {
		return Error(String::from(
			"workbench-command needs a command",
		));
	}

	let Name = Arg_Or(Step, Context, "name", &Step.ID);

	let Timeout = Millis(Step, Context, "timeout_ms", 30000);

	let mut Arguments: Vec<Value> = match Arg(Step, Context, "args") {
		Some(Text) if !Text.trim().is_empty() => {
			match serde_json::from_str::<Value>(&Text) {
				Ok(Value::Array(Items)) => Items,

				Ok(Other) => vec![Other],

				Err(Parse_Error) => {
					return Error(format!(
						"workbench-command args JSON: {Parse_Error}"
					));
				},
			}
		},

		_ => Vec::new(),
	};

	let Host = Arg_Or(Step, Context, "host", &Context.Host());

	let REPL_Port = Context.Port(
		"repl_port",
		Endpoint::MountainDebugREPLProbe_DefaultPort,
	);

	let CDP_Port =
		Context.Port("cdp_port", Endpoint::WebView2CDP_DefaultPort);

	if let Some(Relative) = Arg(Step, Context, "workspace_file") {
		let Root = if let Some(Launched) = State.Launched.as_ref() {
			Launched.Workspace.clone()
		} else if let Some(Workspace) = State.Fixtures.last() {
			Workspace.Path().to_path_buf()
		} else if let Some(Repository) = State.Git_Fixtures.last() {
			Repository.Path().to_path_buf()
		} else {
			return Error(String::from(
				"workbench-command workspace_file needs a launched workspace or fixture",
			));
		};

		let Full = Root.join(&Relative);

		let Text = Full.display().to_string().replace('\\', "/");

		Arguments.push(Value::String(format!("file:///{Text}")));
	}

	let SCM_Path = Arg(Step, Context, "scm_path");

	let mut Observation = Value::Null;

	let mut Executed = false;

	let mut Last_Error =
		String::from("no adapter executed the command");

	if let Some(Path_Text) = &SCM_Path {
		let Script =
			SCM_Command_Script(&Command, &Arguments, Path_Text);

		let mut Answered = false;

		if State.Repl.is_none() {
			let mut Client =
				Adapter::REPL::Client::New(&Host, REPL_Port);

			if Client.Connect(Duration::from_millis(5000)).is_ok() {
				State.Repl = Some(Client);
			}
		}

		if let Some(Client) = State.Repl.as_mut() {
			match Client.Evaluate(&Script, Timeout) {
				Ok(Reply) if Reply.OK => {
					Answered = true;

					let Value = Reply.Value.unwrap_or(Value::Null);

					if Value.get("ok").and_then(Value::as_bool)
						== Some(true)
					{
						Observation = serde_json::json!({
							"command": Command,
							"expectMatched": true,
							"ok": true,
							"resourcePath": Path_Text,
							"scmResourceFound": Value.get("resourceFound").cloned().unwrap_or(Value::Bool(true)),
							"value": Value.get("value").cloned().unwrap_or(Value::Null),
							"via": "repl-eval",
						});

						Executed = true;
					} else {
						Last_Error = Value
							.get("error")
							.and_then(Value::as_str)
							.unwrap_or("SCM command failed")
							.to_string();
					}
				},

				Ok(Reply) => {
					Answered = true;

					Last_Error = Reply
						.Error
						.map(|Error| Error.to_string())
						.unwrap_or_else(|| {
							String::from(
								"SCM command evaluation failed",
							)
						});
				},

				Err(Text) => Last_Error = Text,
			}
		}

		if !Executed && !Answered {
			if State.CDP.is_none() {
				match Adapter::CDP::Client::Connect(
					CDP_Port,
					&Host,
					Duration::from_millis(15000),
					Duration::from_millis(20000),
					2000,
					false,
				) {
					Ok(Client) => State.CDP = Some(Client),

					Err(Text) => Last_Error = Text,
				}
			}

			if let Some(Client) = State.CDP.as_mut() {
				match Client.Evaluate(&Script, Timeout) {
					Ok(Evaluation) if Evaluation.OK => {
						let Value = Evaluation.Value;

						if Value.get("ok").and_then(Value::as_bool)
							== Some(true)
						{
							Observation = serde_json::json!({
								"command": Command,
								"expectMatched": true,
								"ok": true,
								"resourcePath": Path_Text,
								"scmResourceFound": Value.get("resourceFound").cloned().unwrap_or(Value::Bool(true)),
								"value": Value.get("value").cloned().unwrap_or(Value::Null),
								"via": "cdp-eval",
							});

							Executed = true;
						} else {
							Last_Error = Value
								.get("error")
								.and_then(Value::as_str)
								.unwrap_or("SCM command failed")
								.to_string();
						}
					},

					Ok(Evaluation) => {
						Last_Error =
							Evaluation.Error.unwrap_or_else(|| {
								String::from(
									"SCM command evaluation failed",
								)
							});
					},

					Err(Text) => Last_Error = Text,
				}
			}
		}
	} else {
		let mut REPL_Answered = false;

		if State.Repl.is_none() {
			let mut Client =
				Adapter::REPL::Client::New(&Host, REPL_Port);

			if Client.Connect(Duration::from_millis(5000)).is_ok() {
				State.Repl = Some(Client);
			}
		}

		if let Some(Client) = State.Repl.as_mut() {
			match Client
				.Invoke_Workbench_Command(&Command, &Arguments, Timeout)
			{
				Ok(Reply) => {
					REPL_Answered = true;

					if Reply.OK {
						let Value_Text = Reply
							.Value
							.as_ref()
							.map(|Item| Item.to_string())
							.unwrap_or_default();

						let Matched = Arg(Step, Context, "expect")
							.map(|Expected| {
								Value_Text.contains(&Expected)
							})
							.unwrap_or(true);

						Observation = serde_json::json!({
							"command": Command,
							"error": &Reply.Error,
							"expectMatched": Matched,
							"note": &Reply.Note,
							"ok": true,
							"raw": &Reply.Raw,
							"serialized": &Reply.Serialized,
							"value": &Reply.Value,
							"via": "repl",
						});

						Executed = true;
					} else {
						Last_Error = Reply
							.Error
							.map(|Error| Error.to_string())
							.unwrap_or_else(|| {
								String::from("workbench command failed")
							});
					}
				},

				Err(Text) => Last_Error = Text,
			}
		}

		if !Executed && !REPL_Answered {
			if State.CDP.is_none() {
				match Adapter::CDP::Client::Connect(
					CDP_Port,
					&Host,
					Duration::from_millis(15000),
					Duration::from_millis(20000),
					2000,
					false,
				) {
					Ok(Client) => State.CDP = Some(Client),

					Err(Text) => Last_Error = Text,
				}
			}

			if let Some(Client) = State.CDP.as_mut() {
				let Script =
					Workbench_Command_Script(&Command, &Arguments);

				match Client.Evaluate(&Script, Timeout) {
					Ok(Evaluation) if Evaluation.OK => {
						let Value = Evaluation.Value;

						if Value.get("ok").and_then(Value::as_bool)
							== Some(true)
						{
							let Result_Value = Value
								.get("value")
								.cloned()
								.unwrap_or(Value::Null);

							let Value_Text = Result_Value.to_string();

							let Matched = Arg(Step, Context, "expect")
								.map(|Expected| {
									Value_Text.contains(&Expected)
								})
								.unwrap_or(true);

							Observation = serde_json::json!({
								"command": Command,
								"error": Value.get("error"),
								"expectMatched": Matched,
								"ok": true,
								"value": Result_Value,
								"via": "cdp",
							});

							Executed = true;
						} else {
							Last_Error = Value
								.get("error")
								.and_then(Value::as_str)
								.unwrap_or("workbench command failed")
								.to_string();
						}
					},

					Ok(Evaluation) => {
						Last_Error =
							Evaluation.Error.unwrap_or_else(|| {
								String::from(
									"workbench command evaluation failed",
								)
							});
					},

					Err(Text) => Last_Error = Text,
				}
			}
		}
	}

	if !Executed {
		return Error(format!(
			"workbench-command `{Command}` failed: {Last_Error}"
		));
	}

	State.Observations.insert(Name.clone(), Observation.clone());

	let Detail = Truncate_Text(&Observation.to_string(), 600);

	let Matched = Observation
		.get("expectMatched")
		.and_then(Value::as_bool)
		.unwrap_or(true);

	Apply_Assertions(
		Step,
		Context,
		State,
		&Observation,
		Some(&Name),
		Matched,
		&Detail,
	)
}

use std::time::Duration;

use Common::Generated::Endpoint;
use serde_json::Value;

use crate::Adapter;
use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Error::Fn as Error;
use crate::Runner::Outcome::Skip::Fn as Skip;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::Script::SCM_Command::Fn as SCM_Command_Script;
use crate::Runner::Script::Workbench_Command::Fn as Workbench_Command_Script;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Assertion::Apply::Fn as Apply_Assertions;
use crate::Runner::Step::Input::Argument::Fn as Arg;
use crate::Runner::Step::Input::Argument_Or::Fn as Arg_Or;
use crate::Runner::Step::Input::Milliseconds::Fn as Millis;
use crate::Runner::Step::Truncate_Text::Fn as Truncate_Text;
