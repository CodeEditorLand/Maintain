//! # Scenario::Runner::Script::SCM_Command: build the SCM resource-state workbench-command expression
//!
//! ## Contract
//!
//! - `Fn`: Builds the in-page expression that resolves one SCM resource state
//!   from `__CEL_SERVICES__.SCM` and executes the real workbench command with
//!   that resource appended to the declared arguments.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Script`; the parent module owns the shared
//!   contract.

/// Builds the in-page expression that resolves one SCM resource state from
/// `__CEL_SERVICES__.SCM` and executes the real workbench command with that
/// resource appended to the declared arguments.
pub(in crate::Runner) fn Fn(
	Command: &str,

	Arguments: &[Value],

	Path_Text: &str,
) -> String {
	let Command_JSON =
		serde_json::to_string(Command).unwrap_or_else(|_| String::from("\"\""));

	let Arguments_JSON =
		serde_json::to_string(Arguments).unwrap_or_else(|_| String::from("[]"));

	let Wanted = serde_json::to_string(Path_Text)
		.unwrap_or_else(|_| String::from("\"\""));

	format!(
		r#"(async () => {{
  const services = globalThis.__CEL_SERVICES__ || {{}};
  const scm = services.SCM || services.SCMService || null;
  if (!scm) return {{ ok: false, error: 'SCM service unavailable' }};
  const repositories = [];
  try {{
    const raw = scm.repositories;
    if (raw && typeof raw[Symbol.iterator] === 'function') for (const repository of raw) repositories.push(repository);
    else if (raw) repositories.push(...Array.from(raw));
  }} catch {{}}
  const wanted = {Wanted};
  let resource = null;
  for (const repository of repositories) {{
    const provider = repository?.provider ?? repository ?? {{}};
    let groups = [];
    try {{ groups = Array.from(provider.groups ?? []); }} catch {{}}
    for (const group of groups) {{
      let resources = [];
      try {{ resources = Array.from(group?.resources ?? []); }} catch {{}}
      for (const candidate of resources) {{
        const uri = candidate?.resourceUri;
        const path = String(uri?.fsPath ?? uri?.path ?? uri ?? '').replace(/\\/g, '/');
        if (path === wanted || path.endsWith('/' + wanted)) {{ resource = candidate; break; }}
      }}
      if (resource) break;
    }}
    if (resource) break;
  }}
  if (!resource) return {{ ok: false, resourceFound: false, error: 'SCM resource not found: ' + wanted }};
  const workbench = globalThis.__CEL_WORKBENCH__;
  const command = {Command_JSON};
  const args = {Arguments_JSON};
  if (!workbench || !workbench.commands || typeof workbench.commands.executeCommand !== 'function') {{
    return {{ ok: false, resourceFound: true, error: 'workbench command facade unavailable' }};
  }}
  try {{
    const value = await workbench.commands.executeCommand(command, ...args, resource);
    return {{ ok: true, resourceFound: true, value: value === undefined ? null : value }};
  }} catch (error) {{
    return {{ ok: false, resourceFound: true, error: String(error && error.message ? error.message : error) }};
  }}
}})()"#
	)
}

use serde_json::Value;
