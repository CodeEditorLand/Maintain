//! # Tools::TauriPatchBoundary: vendored Tauri/Tao/Wry/plugin patch registry
//!
//! ## Contract
//!
//! - Every file that differs from a fork's pristine `Current` branch (tracked
//!   diff plus untracked files) is listed in the typed `FORKS` registry below
//!   (`Patched` or `Pending`); every `Patched` entry still differs; pending
//!   files that became present are reported as a warning.
//! - Land markers (`Land patch boundary`, `// Land:`, `__LAND_*`) appear only
//!   in files that differ from upstream.
//! - The extracted helper modules exist, are declared and are the only place
//!   the policy lives (CORS preflight, best-effort stderr, Wry Windows policy,
//!   log `BestEffortWriter`, localhost worker pool).
//! - The compile-time/DCE gates stay intact and Mountain's ACL agrees with its
//!   `generate_handler!` block (reusing `Tools::TauriSurface`).
//! - `Check(Root) -> ValidateModel::Report::Report` (registered as
//!   `tauri-patch-boundary`).
//!
//! ## Limits
//!
//! - The diff-based checks need `git` and the forks' upstream branches; a
//!   missing git or branch is a warning, not a failure, and skips only the
//!   diff-based checks for that fork.
//! - Writes nothing and needs no cargo/WebView.
//!
//! Because: the vendored forks are patched deliberately; an unregistered
//! ad-hoc patch must not land silently.


/// Validates one Fork row: Path is required.
pub fn Validate_Fork(Body:&Fork) -> Result<(), String> {

	if Body.Path.trim().is_empty() {
		return Err(String::from("ConfigurationFork: Path is required"));
	}

	Ok(())
}

// Canonical ConfigurationFork Container kind (`Body = Fork`).
Common::Define_Notice_Kind!(
	ForkKind,

	"ConfigurationFork",

	Fork,

	Columns = ["Path", "Upstream_Branch", "Patched", "Pending"],

	Validate = Validate_Fork
);

/// Canonical Container row for one Fork.
pub type ForkContainer = Common::Notice::Row<ForkKind>;

impl Fork {

	/// Wraps this Fork row as one canonical Container row.
	pub fn As_Container(&self) -> ForkContainer {
		ForkContainer::From_Body(format!("ConfigurationFork:{}", self.Path), self.clone())
	}
}

use std::{path::Path, process::Command};

use bbtree::unsync::BBTreeSet;

use crate::Tools::TauriSurface;

/// Pattern of the Land markers that may appear only inside registered patch
/// files.
pub const MARKER_PATTERN:&str =
	"Land patch boundary|__LAND_|// Land:|//! Land:|/// Land:|Land rewrite|Land change";

/// One vendored fork's authored patch registry row.
#[derive(Clone)]
pub struct Fork {

	/// Repository-relative fork path.
	pub Path:&'static str,

	/// Upstream branch the fork's pristine files live on.
	pub Upstream_Branch:&'static str,

	/// Files that differ from upstream and are registered as patched.
	pub Patched:&'static [&'static str],

	/// Pending patch files not yet folded into `Patched`.
	pub Pending:&'static [&'static str],
}

/// Authored registry of every upstream file the vendored Tauri/Tao/Wry/plugin
/// forks are allowed to touch. Update this table in the same change that adds
/// or removes a Land patch; do not widen it silently.
pub const FORKS:&[Fork] = &[
	Fork {

		Path:"Dependency/Tauri/Dependency/Tauri",

		Upstream_Branch:"Current",

		Patched:&[
			"crates/tauri-build/src/lib.rs",

			"crates/tauri-plugin/Cargo.toml",

			"crates/tauri-plugin/src/build/mod.rs",

			"crates/tauri-runtime-wry/Cargo.toml",

			"crates/tauri-runtime-wry/src/lib.rs",

			"crates/tauri-runtime/Cargo.toml",

			"crates/tauri-runtime/src/lib.rs",

			"crates/tauri-runtime/src/webview.rs",

			"crates/tauri-utils/build.rs",

			"crates/tauri-utils/src/config.rs",

			"crates/tauri-utils/src/diagnostics.rs",

			"crates/tauri-utils/src/lib.rs",

			"crates/tauri/Cargo.toml",

			"crates/tauri/build.rs",

			"crates/tauri/scripts/core.js",

			"crates/tauri/scripts/ipc-protocol.js",

			"crates/tauri/src/app.rs",

			"crates/tauri/src/image/mod.rs",

			"crates/tauri/src/ipc/authority.rs",

			"crates/tauri/src/ipc/mod.rs",

			"crates/tauri/src/ipc/protocol.rs",

			"crates/tauri/src/ipc/protocol/preflight.rs",

			"crates/tauri/src/lib.rs",

			"crates/tauri/src/manager/mod.rs",

			"crates/tauri/src/manager/webview.rs",

			"crates/tauri/src/plugin/mobile.rs",

			"crates/tauri/src/test/mock_runtime.rs",

			"crates/tauri/src/webview/mod.rs",

			"crates/tauri/src/webview/webview_window.rs",
		],

		Pending:&[],
	},

	Fork {

		Path:"Dependency/Tauri/Dependency/Wry",

		Upstream_Branch:"Current",

		Patched:&[
			"Cargo.toml",

			"src/android/binding.rs",

			"src/android/main_pipe.rs",

			"src/android/mod.rs",

			"src/lib.rs",

			"src/util.rs",

			"src/web_context.rs",

			"src/webview2/mod.rs",

			"src/webview2/policy.rs",

			"src/wkwebview/class/wry_navigation_delegate.rs",

			"src/wkwebview/download.rs",
		],

		Pending:&[],
	},

	Fork {

		Path:"Dependency/Tauri/Dependency/Tao",

		Upstream_Branch:"Current",

		Patched:&[
			"Cargo.toml",

			"src/platform_impl/android/mod.rs",

			"src/platform_impl/android/ndk_glue.rs",

			"src/platform_impl/windows/event_loop.rs",

			"tao-macros/examples/android_fn.rs",

			"tao-macros/src/lib.rs",
		],

		Pending:&[],
	},

	Fork {

		Path:"Dependency/Tauri/Dependency/PluginsWorkspace",

		Upstream_Branch:"Current",

		Patched:&[
			"Cargo.toml",

			"plugins/localhost/src/lib.rs",

			"plugins/localhost/src/pool.rs",

			"plugins/log/src/best_effort.rs",

			"plugins/log/src/lib.rs",
		],

		Pending:&[],
	},

	Fork {

		Path:"Dependency/Tauri/Dependency/Muda",

		Upstream_Branch:"Current",

		Patched:&[],

		Pending:&[],
	},

	Fork {

		Path:"Dependency/Tauri/Dependency/TrayIcon",

		Upstream_Branch:"Current",

		Patched:&[],

		Pending:&[],
	},
];

/// The vendored Tauri crates root.
const TAURI_CRATES:&str = "Dependency/Tauri/Dependency/Tauri/crates";

/// The vendored Wry source root.
const WRY_SRC:&str = "Dependency/Tauri/Dependency/Wry/src";

/// The vendored Tauri plugin roots.
const PLUGINS_SRC:&str = "Dependency/Tauri/Dependency/PluginsWorkspace/plugins";

/// Mountain's root.
const MOUNTAIN:&str = "Element/Mountain";

/// Check the patch boundary and return the shared report.
///
/// Registered as `tauri-patch-boundary` by `Validate::Registry`.
pub fn Check(Root:&Path) -> ::ValidateModel::Report::Report {

	use ::ValidateModel::Report::Report;

	let mut Report = Report::New("tauri-patch-boundary");

	let Read = |Relative:&str| -> String {
		Hosted::Scan::File::Text(&Root.join(Relative))
			.map(|Text| Text.to_string())
			.unwrap_or_default()
	};

	let Exists = |Relative:&str| -> bool { Root.join(Relative).exists() };

	// ---- 1. Patch-boundary registry ----
	let GitAvailable = Git(Root, ".", &["--version"]).is_some();

	if !GitAvailable {
		Report.Warn(
			"git is not available; skipped the diff-based boundary checks.",

			"",
		);
	}

	let MarkerPattern = MARKER_PATTERN;

	for Entry in FORKS {
		let Fork = Entry.Path;

		let Patched:BBTreeSet<String> =
			Entry.Patched.iter().map(|Each| (*Each).to_string()).collect();

		let Pending:BBTreeSet<String> =
			Entry.Pending.iter().map(|Each| (*Each).to_string()).collect();

		if !GitAvailable {
			continue;
		}

		let UpstreamBranch = Entry.Upstream_Branch;

		let Some(Diff) = Git(Root, Fork, &["diff", "--name-only", UpstreamBranch])

		else {
			Report.Warn(
				&format!(
					"{Fork}: upstream branch '{UpstreamBranch}' is not present; skipped boundary diff."
				),

				"",
			);

			continue;
		};

		let Status = Git(
			Root,

			Fork,

			&["status", "--porcelain", "--untracked-files=all"],
		)
		.unwrap_or_default();

		let Untracked = Status
			.lines()
			.filter(|Line| Line.starts_with("?? "))
			.map(|Line| Line[3..].trim().to_string())
			.filter(|Line| !Line.is_empty())
			.collect::<Vec<_>>();

		let Tracked = Diff
			.lines()
			.map(|Line| Line.trim().to_string())
			.filter(|Line| !Line.is_empty())
			.collect::<Vec<_>>();

		let Actual = Tracked
			.iter()
			.chain(Untracked.iter())
			.cloned()
			.collect::<BBTreeSet<_>>();

		let Unregistered = Actual
			.iter()
			.filter(|Each| {
				!Patched.contains(*Each) && !Pending.contains(*Each)
			})
			.cloned()
			.collect::<Vec<_>>();

		let Stale = Patched
			.iter()
			.filter(|Each| !Actual.contains(*Each))
			.cloned()
			.collect::<Vec<_>>();

		let PendingTouched = Actual
			.iter()
			.filter(|Each| Pending.contains(*Each) && !Patched.contains(*Each))
			.cloned()
			.collect::<Vec<_>>();

		Report.Check(
			&format!("{Fork}: every modified upstream file is registered"),

			Unregistered.is_empty(),

			&Unregistered.join(", "),
		);

		Report.Check(
			&format!("{Fork}: every registry entry still differs from upstream"),

			Stale.is_empty(),

			&Stale.join(", "),
		);

		if !PendingTouched.is_empty() {
			Report.Warn(
				&format!(
					"{Fork}: pending patch files are now present; fold them into `Patched` in Element/Maintain/Configuration/Source/Tools/TauriPatchBoundary.rs: {}",

					PendingTouched.join(", ")
				),

				"",
			);
		}

		if let Some(Grep) = Git(
			Root,

			Fork,

			&[
				"grep",

				"-l",

				"-E",

				MarkerPattern,

				"--",

				"*.rs",

				"*.js",

				"*.ts",
			],
		) {
			let Marked = Grep
				.lines()
				.map(|Line| Line.trim().to_string())
				.filter(|Line| !Line.is_empty())
				.collect::<Vec<_>>();

			let UnregisteredMarkers = Marked
				.iter()
				.filter(|Each| !Actual.contains(*Each))
				.cloned()
				.collect::<Vec<_>>();

			Report.Check(
				&format!(
					"{Fork}: Land markers stay inside registered patch files"
				),

				UnregisteredMarkers.is_empty(),

				&UnregisteredMarkers.join(", "),
			);
		}
	}

	// ---- 2. Extracted helper modules are declared and wired ----
	// Tauri: CORS preflight cache policy.
	{
		let Protocol =
			Read(&format!("{TAURI_CRATES}/tauri/src/ipc/protocol.rs"));

		Report.Check(
			"tauri: protocol.rs declares the extracted preflight module",

			Protocol.contains("mod preflight;"),

			"",
		);

		Report.Check(
			"tauri: protocol.rs calls preflight::cache_headers",

			Protocol.contains("preflight::cache_headers("),

			"",
		);

		Report.Check(
			"tauri: protocol.rs no longer hard-codes the preflight max-age",

			!Protocol.contains("ACCESS_CONTROL_MAX_AGE"),

			"",
		);

		Report.Check(
			"tauri: preflight helper exists with tests",

			Exists(&format!(
				"{TAURI_CRATES}/tauri/src/ipc/protocol/preflight.rs"
			)) && Read(&format!(
				"{TAURI_CRATES}/tauri/src/ipc/protocol/preflight.rs"
			))
			.contains("pub(crate) fn cache_headers("),

			"",
		);
	}

	// Tauri + tauri-runtime-wry: best-effort diagnostics.
	{
		Report.Check(
			"tauri-utils: diagnostics module declared",

			Read(&format!("{TAURI_CRATES}/tauri-utils/src/lib.rs"))
				.contains("pub mod diagnostics;"),

			"",
		);

		Report.Check(
			"tauri-utils: best_effort_stderr defined",

			Exists(&format!("{TAURI_CRATES}/tauri-utils/src/diagnostics.rs"))
				&& Read(&format!(
					"{TAURI_CRATES}/tauri-utils/src/diagnostics.rs"
				))
				.contains("pub fn best_effort_stderr("),

			"",
		);

		for (File, Expected) in [
			("tauri/src/app.rs", 3usize),

			("tauri/src/image/mod.rs", 1),

			("tauri/src/webview/mod.rs", 1),

			("tauri-runtime-wry/src/lib.rs", 2),
		] {
			let Source = Read(&format!("{TAURI_CRATES}/{File}"));

			let Found =
				Count(&Source, "tauri_utils::diagnostics::best_effort_stderr(");

			Report.Check(
				&format!(
					"{File}: uses the shared best-effort stderr helper ({Expected} sites)"
				),

				Found == Expected,

				&format!("found {Found}"),
			);

			Report.Check(
				&format!(
					"{File}: no inline stderr write_fmt replacement remains"
				),

				!Source.contains("::std::io::Write::write_fmt("),

				"",
			);
		}
	}

	// tauri-runtime-wry: compile-time/DCE gate for the automation env read.
	{
		let RuntimeWry =
			Read(&format!("{TAURI_CRATES}/tauri-runtime-wry/src/lib.rs"));

		Report.Check(
			"runtime-wry: TAURI_WEBVIEW_AUTOMATION is read once on gtk targets only",

			Count(&RuntimeWry, "\"TAURI_WEBVIEW_AUTOMATION\"") == 1
				&& RuntimeWry.contains("std::sync::OnceLock<bool>")
				&& RuntimeWry.contains("let automation_enabled = false;"),

			"",
		);
	}

	// Wry: Windows application-surface policy + shared WebView2 environment.
	{
		let Webview2 = Read(&format!("{WRY_SRC}/webview2/mod.rs"));

		Report.Check(
			"wry: webview2/mod.rs declares the policy module",

			Webview2.contains("mod policy;"),

			"",
		);

		Report.Check(
			"wry: background throttling delegates to policy helper",

			Webview2.contains("policy::background_throttling_switches("),

			"",
		);

		Report.Check(
			"wry: body chunk size comes from policy constant",

			Webview2.contains("policy::CUSTOM_PROTOCOL_BODY_CHUNK_SIZE"),

			"",
		);

		Report.Check(
			"wry: policy helper exists with tests",

			Exists(&format!("{WRY_SRC}/webview2/policy.rs"))
				&& Read(&format!("{WRY_SRC}/webview2/policy.rs"))
					.contains("pub(crate) fn background_throttling_switches("),

			"",
		);

		Report.Check(
			"wry: util defines best_effort_stderr",

			Read(&format!("{WRY_SRC}/util.rs"))
				.contains("pub(crate) fn best_effort_stderr("),

			"",
		);

		Report.Check(
			"wry: webview2 dispatch uses best_effort_stderr",

			Webview2.contains("crate::util::best_effort_stderr("),

			"",
		);

		Report.Check(
			"wry: wkwebview download uses best_effort_stderr",

			Read(&format!("{WRY_SRC}/wkwebview/download.rs"))
				.contains("crate::util::best_effort_stderr("),

			"",
		);

		Report.Check(
			"wry: password autosave stays disabled",

			Webview2.contains("SetIsPasswordAutosaveEnabled(false)"),

			"",
		);

		Report.Check(
			"wry: shared WebView2 environment cache still wired",

			Webview2.contains("cached_environment()")
				&& Read(&format!("{WRY_SRC}/web_context.rs"))
					.contains("pub(crate) fn cache_environment("),

			"",
		);
	}

	// Plugins: log BestEffortWriter + localhost worker pool.
	{
		let LogLib = Read(&format!("{PLUGINS_SRC}/log/src/lib.rs"));

		Report.Check(
			"plugins/log: best_effort module declared",

			LogLib.contains("mod best_effort;"),

			"",
		);

		Report.Check(
			"plugins/log: BestEffortWriter imported from the module",

			LogLib.contains("use self::best_effort::BestEffortWriter;"),

			"",
		);

		Report.Check(
			"plugins/log: inline writer removed from lib.rs",

			!LogLib.contains("struct BestEffortWriter<W>(W);"),

			"",
		);

		Report.Check(
			"plugins/log: best_effort.rs defines the writer",

			Exists(&format!("{PLUGINS_SRC}/log/src/best_effort.rs"))
				&& Read(&format!("{PLUGINS_SRC}/log/src/best_effort.rs"))
					.contains("pub(crate) struct BestEffortWriter<W>"),

			"",
		);

		let Wrapped = Count(&LogLib, "BestEffortWriter(");

		Report.Check(
			"plugins/log: every sink target is wrapped",

			Wrapped >= 4,

			&format!("found {Wrapped}"),
		);

		let LocalhostLib = Read(&format!("{PLUGINS_SRC}/localhost/src/lib.rs"));

		Report.Check(
			"plugins/localhost: pool module declared",

			LocalhostLib.contains("mod pool;"),

			"",
		);

		Report.Check(
			"plugins/localhost: accept loop delegates to pool::serve",

			LocalhostLib.contains("pool::serve("),

			"",
		);

		Report.Check(
			"plugins/localhost: sequential upstream loop removed from lib.rs",

			!LocalhostLib.contains("for req in server.incoming_requests()"),

			"",
		);

		Report.Check(
			"plugins/localhost: bind failure no longer expects/panics",

			!LocalhostLib.contains("expect(\"Unable to spawn server\")"),

			"",
		);

		Report.Check(
			"plugins/localhost: pool.rs defines serve + worker_count",

			Exists(&format!("{PLUGINS_SRC}/localhost/src/pool.rs"))
				&& Read(&format!("{PLUGINS_SRC}/localhost/src/pool.rs"))
					.contains("pub(crate) fn serve<")
				&& Read(&format!("{PLUGINS_SRC}/localhost/src/pool.rs"))
					.contains("pub(crate) fn worker_count("),

			"",
		);
	}

	// ---- 3. Mountain Tauri integration: plugins, ACL, commands ----
	let BuildRs = Read(&format!(
		"{MOUNTAIN}/Configuration/Source/Binary/Main/Entry/Window/Build.rs"
	));

	let Capability:serde_json::Value = serde_json::from_str(&Read(&format!(
		"{MOUNTAIN}/capabilities/default.json"
	)))
	.unwrap_or(serde_json::Value::Null);

	let CapabilityPermissions = Capability
		.get("permissions")
		.and_then(|Each| Each.as_array())
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(String::from))
				.collect::<BBTreeSet<_>>()
		})
		.unwrap_or_default();

	// A registered Rust plugin only needs a capability grant when an authored
	// webview source actually invokes one of its commands. `TauriSurface`
	// already derives those required permissions and rejects unused grants;
	// demanding a prefix for an unused plugin would contradict that minimality
	// invariant.
	let RequiredWebviewPermissions = TauriSurface::RenderArtifacts(Root)
		.map(|Rendered| Rendered.Required)
		.unwrap_or_default();

	for (Plugin, Registered) in [
		("dialog", BuildRs.contains("tauri_plugin_dialog::init()")),

		("fs", BuildRs.contains("tauri_plugin_fs::init()")),

		("log", BuildRs.contains("LoggingPluginFn(")),
	] {
		if !Registered {
			continue;
		}

		if !RequiredWebviewPermissions
			.keys()
			.any(|Permission| Permission.starts_with(&format!("{Plugin}:")))

		{
			Report.Pass(
				&format!(
					"mountain: capability grants at least one {Plugin}:* permission for the registered plugin"
				),

				"no authored webview source requires this plugin; no grant is needed",
			);

			continue;
		}

		let Granted = CapabilityPermissions
			.iter()
			.any(|Permission| Permission.starts_with(&format!("{Plugin}:")));

		Report.Check(
			&format!(
				"mountain: capability grants at least one {Plugin}:* permission for the registered plugin"
			),

			Granted,

			"",
		);
	}

	// Command allow-list vs `generate_handler!` (shared Rust model).
	let CommandSource = format!(
		"{MOUNTAIN}/Configuration/Source/Binary/Main/Entry/Window/Build.rs"
	);

	match TauriSurface::ResolveRegisteredCommands(Root, &[CommandSource]) {
		Ok(Commands) => {
			let Allowed = TauriSurface::ParsePermissionsTOML(&Read(&format!(
				"{MOUNTAIN}/permissions/default.toml"
			)))
			.map(|Parsed| Parsed.Allow)
			.unwrap_or_default()
			.into_iter()
			.collect::<BBTreeSet<_>>();

			let Unallowed = Commands
				.iter()
				.filter(|Handler| !Allowed.contains(&Handler.Wire))
				.map(|Handler| Handler.Wire.clone())
				.collect::<Vec<_>>();

			Report.Check(
				"mountain: every registered command is allowed by permissions/default.toml",

				!Commands.is_empty() && Unallowed.is_empty(),

				&Unallowed.join(", "),
			);

			let KnownWireNames = Commands
				.iter()
				.map(|Handler| Handler.Wire.clone())
				.collect::<BBTreeSet<_>>();

			let StaleAllow = Allowed
				.iter()
				.filter(|Name| !KnownWireNames.contains(*Name))
				.cloned()
				.collect::<Vec<_>>();

			Report.Check(
				"mountain: no stale command allow-list entry",

				StaleAllow.is_empty(),

				&StaleAllow.join(", "),
			);
		},

		Err(Cause) => {
			Report.Error("mountain: invoke_handler block found", &Cause);
		},
	}

	// ---- 4. Mountain artifact reuse: diagnostic keys are not baked ----
	{
		let BuildScript = Read(&format!("{MOUNTAIN}/Configuration/Build.rs"));

		let Banner = Read(&format!(
			"{MOUNTAIN}/Configuration/Source/Binary/Main/Entry/Parse/Run.rs"
		));

		for Key in ["Profile", "Pack", "Bundle", "Compiler"] {
			// `Build.rs` names these keys in its `DIAGNOSTIC` exclusion list,
			// so a raw quoted-literal scan flags the very code that keeps them
			// out of the binary. Require the exclusion entry and forbid a
			// literal `cargo:rustc-env=<Key>=` emission instead.
			let Diagnostic_List = BuildScript
				.split_once("const DIAGNOSTIC")
				.and_then(|(_, Rest)| Rest.split_once("];"))
				.map(|(List, _)| List)
				.unwrap_or("");

			let Excluded = Diagnostic_List.contains(&format!("\"{Key}\""));

			let Emitted =
				BuildScript.contains(&format!("cargo:rustc-env={Key}="));

			Report.Check(
				&format!(
					"mountain: {Key} is not baked as a compile-time input"
				),

				Excluded && !Emitted,

				&format!("excluded={Excluded} literalEmit={Emitted}"),
			);

			Report.Check(
				&format!(
					"mountain: startup banner reads {Key} at runtime, not via option_env!"
				),

				!Banner.contains(&format!("option_env!(\"{Key}\")"))
					&& Banner.contains(&format!(
						"Hosted::Environment::Read::String(\"{Key}\")"
					)),

				"",
			);
		}
	}

	Report
}

/// Count non-overlapping occurrences of `Needle` in `Text`.
fn Count(Text:&str, Needle:&str) -> usize { Text.matches(Needle).count() }

/// Run one git command in `Fork` below `Root`; `None` when git fails.
fn Git(Root:&Path, Fork:&str, Args:&[&str]) -> Option<String> {

	let mut Command = Command::new("git");

	Command.arg("-C").arg(Root.join(Fork)).args(Args);

	#[cfg(windows)]
	{
		use std::os::windows::process::CommandExt;

		Command.creation_flags(0x0800_0000);
	}

	let Output = Command.output().ok()?;

	match Output.status.success() {
		true => Some(String::from_utf8_lossy(&Output.stdout).into_owned()),

		false => None,
	}
}

/// Print the standalone `Tools TauriPatchBoundary` report and return its exit
/// code.
pub fn Run(Root:&Path) -> i32 {

	let Report = Check(Root);

	let mut Passed = 0usize;

	let mut Failed = 0usize;

	let mut Warnings = 0usize;

	for Result in &Report.Results {
		match Result.Level {
			::ValidateModel::Report::Level::Pass => {
				Passed += 1;

				println!("PASS {}", Result.Check);
			},

			::ValidateModel::Report::Level::Warning => {
				Warnings += 1;
			},

			_ => {},
		}
	}

	for Result in &Report.Results {
		if Result.Level == ::ValidateModel::Report::Level::Warning {
			println!("WARN {}", Result.Check);
		}
	}

	for Result in &Report.Results {
		if Result.Level == ::ValidateModel::Report::Level::Error {
			Failed += 1;

			if Result.Detail.is_empty() {
				println!("FAIL {}", Result.Check);
			} else {
				println!("FAIL {} :: {}", Result.Check, Result.Detail);
			}
		}
	}

	println!("\n{Passed} passed, {Failed} failed, {Warnings} warnings");

	match Failed {
		0 => 0,

		_ => 1,
	}
}

#[cfg(test)]
#[path = "TauriPatchBoundary/Tests.rs"]
mod Tests;
