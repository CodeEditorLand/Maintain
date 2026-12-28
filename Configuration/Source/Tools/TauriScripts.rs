//! # Tools::TauriScripts: static checks for the vendored Tauri runtime scripts
//!
//! ## Contract
//!
//! - Every script embedded by the vendored `tauri` crate (`scripts/**.js` and
//!   `src/**.js`) is tracked by `crates/tauri/build.rs` through a quoted path
//!   or a `cargo:rerun-if-changed=<path>` line, and the `permissions` directory
//!   is tracked; `tauri-utils/build.rs` tracks `src/pattern/isolation.js`.
//! - `ipc-protocol.js` carries each template placeholder exactly once; after
//!   substituting `process-ipc-message-fn.js` and the template values, no
//!   `__RAW_*__`/`__TEMPLATE_*__` token remains.
//! - `ipc-protocol.js` (substituted), `core.js` and `bundle.global.js` parse
//!   through `Syntactic::TypeScript::Parse::File::Fn` (OXC); diagnostics fail
//!   the check.
//! - `Check(Root) -> Validate::Report::Report` returns one `pass`/`error` entry
//!   per named check (registered as `tauri-scripts`).
//!
//! ## Limits
//!
//! - Does not execute JavaScript. The healthy/unloading/failing/HTTPS transport
//!   lifecycle is exercised by Mountain's minimal Node test
//!   `Element/Mountain/Test/App/TauriIPCTransport.test.mjs`, which stays in JS
//!   because it genuinely runs the generated script.
//! - Writes nothing and needs no cargo or WebView.
//!
//! Because: script-tracking and template regressions are static facts; the
//! Rust gate checks them without a JS runtime.

use std::path::{Path, PathBuf};

/// The vendored Tauri workspace root.
pub const TAURI_ROOT:&str = "Dependency/Tauri/Dependency/Tauri";

/// The template placeholders `ipc-protocol.js` must carry exactly once.
pub const PLACEHOLDERS:&[&str] = &[
	"__RAW_process_ipc_message_fn__",

	"__TEMPLATE_invoke_key__",

	"__TEMPLATE_os_name__",

	"__TEMPLATE_fetch_channel_data_command__",
];

/// Check the embedded Tauri runtime scripts and return the shared report.
///
/// Registered as `tauri-scripts` by `Validate::Registry`.
pub fn Check(Root:&Path) -> crate::Validate::Report::Report {

	use crate::Validate::Report::Report;

	let mut Report = Report::New("tauri-scripts");

	let TauriRoot = Root.join(TAURI_ROOT);

	let TauriCrate = TauriRoot.join("crates").join("tauri");

	let ScriptsDir = TauriCrate.join("scripts");

	let BuildRsPath = TauriCrate.join("build.rs");

	let BuildRs = match std::fs::read_to_string(&BuildRsPath) {
		Ok(Text) => Text,

		Err(Cause) => {
			Report.Error(
				"tauri/build.rs readable",

				&format!("{}: {Cause}", BuildRsPath.display()),
			);

			return Report;
		},
	};

	let mut Embedded:Vec<String> = Vec::new();

	let mut Scripts:Vec<PathBuf> = Vec::new();

	CollectJs(&ScriptsDir, &mut Scripts);

	Scripts.sort();

	for File in Scripts {
		let Relative = File
			.strip_prefix(&ScriptsDir)
			.unwrap_or(&File)
			.to_string_lossy()
			.replace('\\', "/");

		Embedded.push(format!("scripts/{Relative}"));
	}

	let mut Sources:Vec<PathBuf> = Vec::new();

	CollectJs(&TauriCrate.join("src"), &mut Sources);

	Sources.sort();

	for File in Sources {
		let Relative = File
			.strip_prefix(&TauriCrate)
			.unwrap_or(&File)
			.to_string_lossy()
			.replace('\\', "/");

		Embedded.push(Relative);
	}

	for RelativePath in &Embedded {
		let Quoted = format!("\"{RelativePath}\"");

		let Rerun = format!("rerun-if-changed={RelativePath}");

		let Tracked = BuildRs.contains(&Quoted) || BuildRs.contains(&Rerun);

		Report.Check(&format!("build.rs tracks {RelativePath}"), Tracked, "");
	}

	Report.Check(
		"build.rs tracks the permissions directory",

		BuildRs.contains("\"permissions\""),

		"",
	);

	let UtilsBuildRsPath =
		TauriRoot.join("crates").join("tauri-utils").join("build.rs");

	match std::fs::read_to_string(&UtilsBuildRsPath) {
		Ok(UtilsBuildRs) => {
			Report.Check(
				"tauri-utils/build.rs tracks src/pattern/isolation.js",

				UtilsBuildRs
					.contains("rerun-if-changed=src/pattern/isolation.js"),

				"",
			);
		},

		Err(Cause) => {
			Report.Error(
				"tauri-utils/build.rs readable",

				&format!("{}: {Cause}", UtilsBuildRsPath.display()),
			);
		},
	}

	let ProcessPath = ScriptsDir.join("process-ipc-message-fn.js");

	let TemplatePath = ScriptsDir.join("ipc-protocol.js");

	let (ProcessFn, IPCTemplate) = match (
		std::fs::read_to_string(&ProcessPath),

		std::fs::read_to_string(&TemplatePath),
	) {
		(Ok(ProcessFn), Ok(IPCTemplate)) => (ProcessFn, IPCTemplate),

		(Process, Template) => {
			if let Err(Cause) = Process {
				Report.Error(
					"process-ipc-message-fn.js readable",

					&format!("{}: {Cause}", ProcessPath.display()),
				);
			}

			if let Err(Cause) = Template {
				Report.Error(
					"ipc-protocol.js readable",

					&format!("{}: {Cause}", TemplatePath.display()),
				);
			}

			return Report;
		},
	};

	for Token in PLACEHOLDERS {
		let Count = IPCTemplate.matches(Token).count();

		Report.Check(
			&format!("ipc-protocol.js placeholder {Token} appears once"),

			Count == 1,

			&format!("found {Count}"),
		);
	}

	let IPCSource = SubstituteIPCTemplate(&IPCTemplate, &ProcessFn);

	let Unresolved =
		Hosted::Regex::Compile::Fn(r"__(?:RAW|TEMPLATE)_[A-Za-z0-9_]+__")
			.expect("unresolved token regex is valid");

	Report.Check(
		"no unresolved template tokens after substitution",

		!Unresolved.is_match(&IPCSource),

		"",
	);

	ParseCheck(&mut Report, "ipc-protocol.js (substituted)", &IPCSource);

	if let Ok(Core) = std::fs::read_to_string(ScriptsDir.join("core.js")) {
		ParseCheck(&mut Report, "core.js", &Core);
	} else {
		Report.Error("core.js readable", "missing scripts/core.js");
	}

	if let Ok(Bundle) =
		std::fs::read_to_string(ScriptsDir.join("bundle.global.js"))

	{
		ParseCheck(&mut Report, "bundle.global.js", &Bundle);
	} else {
		Report.Error(
			"bundle.global.js readable",

			"missing scripts/bundle.global.js",
		);
	}

	Report
}

/// Substitute `process-ipc-message-fn.js` and the template values into the
/// `ipc-protocol.js` template.
pub fn SubstituteIPCTemplate(Template:&str, ProcessFn:&str) -> String {

	Template
		.replacen("__RAW_process_ipc_message_fn__", ProcessFn, 1)
		.replacen("__TEMPLATE_invoke_key__", "\"invoke-key\"", 1)
		.replacen("__TEMPLATE_os_name__", "\"windows\"", 1)
		.replacen(
			"__TEMPLATE_fetch_channel_data_command__",

			"\"plugin:__TAURI_CHANNEL__|fetch\"",

			1,
		)
}

/// Parse one JavaScript source with the shared OXC boundary and record the
/// `parses: <Name>` check.
fn ParseCheck(
	Report:&mut crate::Validate::Report::Report,

	Name:&str,

	Source:&str,
) {

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Returned =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, Source, Name);

	let Diagnostics = Syntactic::TypeScript::Parse::Report::Fn(&Returned);

	let Detail = Diagnostics
		.iter()
		.map(|Each| format!("{}:{}: {}", Each.Start, Each.End, Each.Message))
		.collect::<Vec<_>>()
		.join("; ");

	Report.Check(&format!("parses: {Name}"), Diagnostics.is_empty(), &Detail);
}

/// Collect every `.js` file below `Directory` in deterministic order.
fn CollectJs(Directory:&Path, Found:&mut Vec<PathBuf>) {

	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	let mut Entries = Entries.filter_map(|Each| Each.ok()).collect::<Vec<_>>();

	Entries.sort_by_key(|Each| Each.file_name());

	for Entry in Entries {
		let Full = Entry.path();

		if Full.is_dir() {
			CollectJs(&Full, Found);
		} else if Full
			.extension()
			.and_then(|Each| Each.to_str())
			.map(|Each| Each == "js")
			.unwrap_or(false)

		{
			Found.push(Full);
		}
	}
}

/// Print the standalone `Tools TauriScripts` report and return its exit code.
pub fn Run(Root:&Path) -> i32 {

	let Report = Check(Root);

	let mut Passed = 0usize;

	let mut Failed = 0usize;

	for Result in &Report.Results {
		match Result.Level {
			crate::Validate::Report::Level::Pass => {
				Passed += 1;

				println!("PASS {}", Result.Check);
			},

			crate::Validate::Report::Level::Error => {
				Failed += 1;

				if Result.Detail.is_empty() {
					println!("FAIL {}", Result.Check);
				} else {
					println!("FAIL {} :: {}", Result.Check, Result.Detail);
				}
			},

			_ => {},
		}
	}

	println!("\n{Passed} passed, {Failed} failed");

	match Failed {
		0 => 0,

		_ => 1,
	}
}

#[cfg(test)]
#[path = "TauriScripts/Tests.rs"]
mod Tests;
