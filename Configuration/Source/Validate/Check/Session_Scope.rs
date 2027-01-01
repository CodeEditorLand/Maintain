//! # Validate::Check::Session_Scope: module-level bridge/relay maps require registered session state
//!
//! ## Contract
//!
//! - Module-level mutable maps and sets in extension-host bridge and relay
//!   paths MUST either use the shared session-scope owner
//!   (`Hosted::SessionScope` in Rust, `CreateSessionScope` in TypeScript) or be
//!   registered in `Legacy_Files` with the exact recorded hit count and the
//!   reason the state is reset elsewhere or is intentionally process-lifetime.
//! - Scanned TypeScript roots: Cocoon
//!   `Protocol/{Relay,Server,EditorFlow,Ownership}`, Wind
//!   `Function/MessagePort` and `FileSystem/Implementation`, and Sky
//!   `Function/Sky/Bridge`.
//! - Scanned Rust roots: Mountain `Environment/Runtime/TerminalProvider`,
//!   `Environment/Transport/StorageProvider`,
//!   `ApplicationState/State/ExtensionState` and
//!   `ProcessManagement/CocoonManagement`.
//! - A top-level `const`/`let` initialized with `new Map`/`new Set`/ `new
//!   WeakMap`/`new WeakSet` (literal-array `Set` constants and `readonly`
//!   declarations excluded), a top-level empty mutable array (`= []`), and `new
//!   Map`/`new Set` fields of a top-level `const State` object are hits. Rust
//!   hits are module-level `static` maps behind
//!   `OnceLock<Mutex<HashSet|HashMap|BTreeMap|BBTreeMap>>` or
//!   `Mutex<HashSet|HashMap|BTreeMap|BBTreeMap>`.
//! - `Scope_Files` is the positive registry: every file that owns session state
//!   through the shared scope MUST keep its `Hosted::SessionScope`/
//!   `CreateSessionScope` usage; losing it is an `Error`.
//! - A hit beyond a recorded legacy count is an `Error` naming path and line; a
//!   row whose file now has fewer hits is an `Info` row so the recorded count
//!   is lowered. Shrinking the allowlist is progress; migrating a listed file
//!   deletes its row. Do not add rows to hide new session state.
//! - `MUST` report every new hit, not stop at the first.
//! - `MUST` be registered in `Validate::Registry::All` (name `session-scope`),
//!   which makes it run in `Maintain Validate` and in `Maintain Gate` through
//!   `Gate::Derivation::ValidationHarnessCheck`.
//!
//! ## Limits
//!
//! - Line-oriented scan, not a TypeScript/Rust AST: a declaration wrapped over
//!   several lines is seen only through its first line, and a map created in a
//!   factory function or a class field is instance state, not module state, and
//!   is not reported.
//! - Only `Map`/`Set`/`WeakMap`/`WeakSet` and empty-array declarations are
//!   inventoried; module-level scalar flags and counters are covered by the
//!   session-scope owners that replaced them, not by this inventory.

/// Legacy session-state files, each paired with its recorded hit count, its
/// disposition and the explicit reason it is not yet on the shared scope.
const Legacy_Files:&[(&str, usize, &str, &str)] = &[
	(
		"Element/Cocoon/Source/Protocol/Relay/Function/Flow/Shared.ts",

		1,

		"legacy",

		"Schedulers keyed by URL is process-lifetime relay scheduling state; an abandoned queued call can still stall the next session. It is not a plain set/map session scope (each scheduler owns a bounded queue and timer), so draining or timing it out needs the relay scheduler owner.",
	),

	(
		"Element/Cocoon/Source/Protocol/Relay/Function/Transport/AcquireSession.ts",

		2,

		"intentional",

		"Sessions and SessionErrorWatchers are HTTP/2 session reuse across extension-host restarts, evicted on error/close/goaway; they are not extension-host session state.",
	),

	(
		"Element/Cocoon/Source/Protocol/Relay/Value/State.ts",

		5,

		"reset",

		"Relay capture maps are cleared by ResetRelayState, which also resets Counter, ShowTextDocumentResolver and the LiveEditorFlows session scope; called on StartHost, Close and from DetachExtHost (mountain-reply-routing task-197).",
	),

	(
		"Element/Cocoon/Source/Protocol/Server/Function/ExtHost/DocumentRelayReadiness.ts",

		3,

		"reset",

		"Delivered, Removed and Waiters are reset by ResetDocumentRelayReadiness, called from DetachExtHost and AttachExtHost.",
	),

	(
		"Element/Cocoon/Source/Protocol/Server/Value/State.ts",

		2,

		"legacy",

		"PendingRequests and Sessions belong to the extension-host relay session; their DetachExtHost/AttachExtHost reset is owned by mountain-reply-routing (task-197) alongside ResetReplyRouting.",
	),

	(
		"Element/Wind/Source/FileSystem/Implementation/WatchRegistry.ts",

		1,

		"cache",

		"GlobCache is a bounded pure parse cache (pattern plus ignoreCase to matcher); the watch registrations themselves live in the shared ExtensionHostSessions scope (ExtensionHostSession.ts) cleared with the port session on every AcquireExtensionHostPort.",
	),

	(
		"Element/Sky/Source/Function/Sky/Bridge/InstallComments.ts",

		1,

		"reset",

		"Controllers is unregistered from ICommentService and cleared by ResetCommentsSession, registered through RegisterCleanup (or a one-shot pagehide fallback) on bridge teardown.",
	),

	(
		"Element/Sky/Source/Function/Sky/Bridge/InstallNotebooks.ts",

		7,

		"reset",

		"Notebook, kernel, selection and model-binding maps are disposed and cleared by ResetNotebooksSession, registered through RegisterCleanup (or a one-shot pagehide fallback) on bridge teardown.",
	),

	(
		"Element/Sky/Source/Function/Sky/Bridge/InstallTests.ts",

		8,

		"reset",

		"Test controller/adapter/run/profile/event maps are disposed and cleared by ResetTestsSession, which advances the poll generation fence and is registered through RegisterCleanup (or a one-shot pagehide fallback) on bridge teardown.",
	),

	(
		"Element/Sky/Source/Function/Sky/Bridge/ServiceReadiness.ts",

		1,

		"reset",

		"ActiveGates is cleared by DisposeServiceGates, called from bridge cleanup and the one-shot pagehide listener, which re-arms itself after the reset.",
	),

	(
		"Element/Sky/Source/Function/Sky/Bridge/Function/InstallSkyBridge.ts",

		3,

		"reset",

		"TreeViewDropFiles is cleared and RegisteredOutputChannels/OutputChannels are cleared and reassigned by the bridge cleanup; InstallTests, InstallComments and InstallNotebooks receive RegisterCleanup through the same cleanup list.",
	),
];

/// Files that own session state through the shared scope and MUST keep it.
const Scope_Files:&[(&str, &str)] = &[
	("Substrate/Hosted/Source/SessionScope.rs", "SessionScope<"),

	(
		"Element/Common/TypeScript/Function/SessionScope.ts",

		"CreateSessionScope",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Transport/StorageProvider/WatchExtensionStorage.rs",

		"Hosted::SessionScope",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Transport/StorageProvider/Sync/SyncKeyRegistry.rs",

		"Hosted::SessionScope",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider/Extensions/ExtHostTerminalOwners.rs",

		"Hosted::SessionScope",
	),

	(
		"Element/Cocoon/Source/Protocol/EditorFlow/State/Value/LiveEditorFlows.ts",

		"CreateSessionScope",
	),

	(
		"Element/Cocoon/Source/Protocol/Ownership/ExtHostFrameOwnership.ts",

		"CreateSessionScope",
	),

	(
		"Element/Wind/Source/Function/MessagePort/AcquireExtensionHostPort.ts",

		"ExtensionHostSessions",
	),

	(
		"Element/Wind/Source/Function/MessagePort/ExtensionHostSession.ts",

		"CreateSessionScope",
	),

	(
		"Element/Wind/Source/FileSystem/Implementation/WatchRegistry.ts",

		"ExtensionHostSession",
	),
];

/// TypeScript bridge/relay roots scanned for module-level mutable maps/sets.
const TS_Roots:&[&str] = &[
	"Element/Cocoon/Source/Protocol/Relay",

	"Element/Cocoon/Source/Protocol/Server",

	"Element/Cocoon/Source/Protocol/EditorFlow",

	"Element/Cocoon/Source/Protocol/Ownership",

	"Element/Wind/Source/Function/MessagePort",

	"Element/Wind/Source/FileSystem/Implementation",

	"Element/Sky/Source/Function/Sky/Bridge",
];

/// Rust extension-host state roots scanned for static mutable maps/sets.
const Rust_Roots:&[&str] = &[
	"Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider",

	"Element/Mountain/Configuration/Source/Environment/Transport/StorageProvider",

	"Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState",

	"Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement",
];

/// Rust static-map tokens that must be replaced by `Hosted::SessionScope`.
const Rust_Tokens:&[&str] = &[
	"OnceLock<Mutex<HashSet",

	"OnceLock<Mutex<HashMap",

	"OnceLock<Mutex<BTreeMap",

	"OnceLock<Mutex<BBTreeMap",

	"Mutex<HashSet",

	"Mutex<HashMap",

	"Mutex<BTreeMap",

	"Mutex<BBTreeMap",
];

/// Directory names never descended into while scanning roots.
const Ignore_Directories:&[&str] = &[
	"node_modules",

	"Target",

	"target",

	"Generated",

	"generated",

	"Documentation",

	"Test",

	"tests",

	"dist",

	".git",
];

/// Report unregistered module-level session maps and ratchet legacy ones.
pub fn Run(Options:&Options::ValidateModelOptionsRow) -> Report::Report {

	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("session-scope");

	let mut New_Hits:Vec<String> = Vec::new();

	let mut Legacy_Counts:Vec<usize> = vec![0; Legacy_Files.len()];

	let mut Scanned:usize = 0;

	for (Path, Token) in Scope_Files {
		match Hosted::Scan::File::Text(&Root.join(Path)) {
			Ok(Text) => {
				if !Text.contains(Token) {
					Out.Error(
						"session-scope-registration-missing",

						&format!(
							"{Path}: registered session-scope owner no longer contains `{Token}`; restore the shared scope usage instead of a raw module-level map"
						),
					);
				}
			},

			Err(_) => {
				Out.Error(
					"session-scope-registration-missing",

					&format!(
						"{Path}: registered session-scope owner file is missing"
					),
				);
			},
		}
	}

	let Walk_Options = Walk_Options {
		Extensions:Some(&[".ts"]),

		Ignore_Directories,

		Ignore_File:None,

		Max_Bytes:None,
	};

	let mut TS_Candidates:Vec<(String, std::path::PathBuf)> = Vec::new();

	for Base in TS_Roots {
		for File in Walk(&Root.join(Base), &Walk_Options) {
			TS_Candidates.push((Relative_To(&Root, &File), File));
		}
	}

	// Each TypeScript bridge/relay file is scanned independently; scan
	// concurrently on the shared Maintain pool and fold in walk order below so
	// scanned counts, legacy ratchets and new-hit rows keep the sequential order.
	let TS_Scans:Vec<Option<(Vec<String>, Option<(usize, usize)>)>> =
		::Runtime::Pool::Ordered::Fn::Fn(&TS_Candidates, |(Relative, File)| {
			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(Collect_TS(
				File, Relative,
			))
		})
		.unwrap_or_else(|_| {
			TS_Candidates
				.iter()
				.map(|(Relative, File)| Collect_TS(File, Relative))
				.collect()
		});

	for Scan in TS_Scans {
		let Some((Hits, Legacy)) = Scan else {
			continue;
		};

		Scanned += 1;

		New_Hits.extend(Hits);

		if let Some((Row, Count)) = Legacy {
			Legacy_Counts[Row] += Count;
		}
	}

	let Rust_Walk_Options = Walk_Options {
		Extensions:Some(&[".rs"]),

		Ignore_Directories,

		Ignore_File:None,

		Max_Bytes:None,
	};

	let mut Rust_Candidates:Vec<(String, std::path::PathBuf)> = Vec::new();

	for Base in Rust_Roots {
		for File in Walk(&Root.join(Base), &Rust_Walk_Options) {
			Rust_Candidates.push((Relative_To(&Root, &File), File));
		}
	}

	// Each Rust bridge/relay file is scanned independently; scan concurrently
	// on the shared Maintain pool and fold in walk order below.
	let Rust_Scans:Vec<Option<Vec<String>>> =
		::Runtime::Pool::Ordered::Fn::Fn(&Rust_Candidates, |(Relative, File)| {
			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(Collect_Rust(
				File, Relative,
			))
		})
		.unwrap_or_else(|_| {
			Rust_Candidates
				.iter()
				.map(|(Relative, File)| Collect_Rust(File, Relative))
				.collect()
		});

	for Scan in Rust_Scans {
		let Some(Hits) = Scan else {
			continue;
		};

		Scanned += 1;

		New_Hits.extend(Hits);
	}

	let Legacy_Hits:usize = Legacy_Counts.iter().sum();

	let Active_Legacy_Files:usize =
		Legacy_Counts.iter().filter(|Count| **Count > 0).count();

	if New_Hits.is_empty() {
		Out.Pass(
			"no-unregistered-session-maps",

			&format!(
				"{Scanned} bridge/relay file(s) scanned; 0 unregistered module-level mutable maps ({Legacy_Hits} legacy ratcheted in {Active_Legacy_Files} file(s))"
			),
		);
	} else {
		for Hit in &New_Hits {
			Out.Error("no-unregistered-session-maps", Hit);
		}
	}

	if Legacy_Hits > 0 {
		Out.Info(
			"legacy-session-maps",

			&format!(
				"{Legacy_Hits} legacy module-level mutable map(s) remain in {Active_Legacy_Files} bridge/relay file(s); migrate each to Hosted::SessionScope/CreateSessionScope and delete its Legacy_Files row"
			),
		);
	}

	for (Index, (Path, Expected, Disposition, _)) in
		Legacy_Files.iter().enumerate()

	{
		let Actual = Legacy_Counts[Index];

		if Actual < *Expected {
			Out.Info(
				"legacy-session-maps-stale",

				&format!(
					"{Path}: {Actual} hit(s) remain, below the recorded ratchet {Expected} ({Disposition}); lower the recorded count to {Actual}"
				),
			);
		}
	}

	Out
}

/// Scan one TypeScript file for module-level mutable maps/sets.
///
/// Returns `None` when the file cannot be read; otherwise the new hit rows and
/// an optional `(legacy row index, hit count)` for the caller's ordered fold.
fn Collect_TS(
	Path:&std::path::Path,

	Relative:&str,
) -> Option<(Vec<String>, Option<(usize, usize)>)> {

	let Text = match Hosted::Scan::File::Text(Path) {
		Ok(Text) => Text,

		Err(_) => return None,
	};

	let Has_State_Object =
		Text.lines().any(|Line| Line.starts_with("const State"));

	let mut Hits:Vec<usize> = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		let Trim = Line.trim_start();

		let mut Hit = false;

		if match Line.chars().next() {
			Some(Character) => !Character.is_whitespace(),

			None => false,
		} && (Line.starts_with("const ") || Line.starts_with("let "))

		{
			if [
				"new Map<",

				"new Map(",

				"new WeakMap<",

				"new WeakMap(",

				"new Set<",

				"new Set(",

				"new WeakSet<",

				"new WeakSet(",
			]
			.iter()
			.any(|Token| Line.contains(*Token))

			{
				if !(Line.contains("new Set([")
					|| Line.contains("ReadonlySet")
					|| Line.contains("ReadonlyMap")
					|| Line.contains("readonly"))

				{
					Hit = true;
				}
			} else {
				let Tail = Line.trim_end();

				if Tail.ends_with("= [];") || Tail.ends_with("= []") {
					Hit = true;
				}
			}
		} else if Has_State_Object
			&& (Trim.contains(": new Map(")
				|| Trim.contains(": new Set(")
				|| Trim.contains(": new WeakMap(")
				|| Trim.contains(": new WeakSet("))

		{
			Hit = true;
		}

		if Hit {
			Hits.push(Index + 1);
		}
	}

	if Hits.is_empty() {
		return Some((Vec::new(), None));
	}

	let mut New_Hits:Vec<String> = Vec::new();

	if let Some(Row) =
		Legacy_Files.iter().position(|(Path, ..)| *Path == Relative)

	{
		let Expected = Legacy_Files[Row].1;

		for Line in Hits.iter().skip(Expected) {
			New_Hits.push(format!(
				"{Relative}:{Line}: module-level mutable map/set exceeds the recorded legacy ratchet of {Expected} hit(s); migrate it to Hosted::SessionScope/CreateSessionScope and reset it on detach/restart"
			));
		}

		return Some((New_Hits, Some((Row, Hits.len()))));
	}

	for Line in Hits {
		New_Hits.push(format!(
			"{Relative}:{Line}: module-level mutable map/set in a bridge/relay path is not registered session state; migrate it to Hosted::SessionScope/CreateSessionScope (or add a justified Legacy_Files row with the exact count)"
		));
	}

	Some((New_Hits, None))
}

/// Scan one Rust file for static mutable maps/sets.
///
/// Returns `None` when the file cannot be read; otherwise its new hit rows.
fn Collect_Rust(
	Path:&std::path::Path,

	Relative:&str,
) -> Option<Vec<String>> {

	let Text = match Hosted::Scan::File::Text(Path) {
		Ok(Text) => Text,

		Err(_) => return None,
	};

	let mut New_Hits:Vec<String> = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		if !Line.trim_start().contains("static ") {
			continue;
		}

		if Rust_Tokens.iter().any(|Token| Line.contains(*Token)) {
			New_Hits.push(format!(
				"{Relative}:{}: module-level static mutable map/set must use Hosted::SessionScope instead of OnceLock<Mutex<...>> or Mutex<...>; reset it on extension-host detach/restart",

				Index + 1
			));
		}
	}

	Some(New_Hits)
}

use ::ValidateModel::{
	Options,
	Report,
	Repository::{Relative_To, Walk, Walk_Options},
};
