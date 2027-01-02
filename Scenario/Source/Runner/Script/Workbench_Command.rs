//! # Scenario::Runner::Script::Workbench_Command: build the workbench-command facade expression
//!
//! ## Contract
//!
//! - `Fn`: Builds the in-page expression that executes one workbench command
//!   through the workbench facade (the CDP fallback of `workbench-command`).
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Script`; the parent module owns the shared
//!   contract.

/// Builds the in-page expression that executes one workbench command through
/// the workbench facade (the CDP fallback of `workbench-command`).
pub(in crate::Runner) fn Fn(Command: &str, Arguments: &[Value]) -> String {
	let Command_JSON =
		serde_json::to_string(Command).unwrap_or_else(|_| String::from("\"\""));

	let Arguments_JSON =
		serde_json::to_string(Arguments).unwrap_or_else(|_| String::from("[]"));

	format!(
		r#"(async () => {{
  const workbench = globalThis.__CEL_WORKBENCH__;
  const command = {Command_JSON};
  const args = {Arguments_JSON};
  if (!workbench || !workbench.commands || typeof workbench.commands.executeCommand !== 'function') {{
    return {{ ok: false, error: 'workbench command facade unavailable' }};
  }}
  try {{
    const value = await workbench.commands.executeCommand(command, ...args);
    return {{ ok: true, value: value === undefined ? null : value }};
  }} catch (error) {{
    return {{ ok: false, error: String(error && error.message ? error.message : error) }};
  }}
}})()"#
	)
}

use serde_json::Value;
