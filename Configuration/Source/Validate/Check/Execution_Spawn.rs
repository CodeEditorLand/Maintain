//! # Validate::Check::Execution_Spawn: raw spawn, runtime, pool and process construction live in Hosted::Execution
//!
//! ## Contract
//!
//! - First-party Rust source outside `Substrate/Hosted/Source` MUST NOT
//!   construct or drive raw execution primitives directly; it goes through the
//!   one typed owner `Hosted::Execution`.
//! - Banned AST calls (qualified paths, syn-parsed): `tokio::spawn`,
//!   `tokio::task::spawn`, `tokio::task::spawn_blocking`,
//!   `tokio::runtime::Builder::new_multi_thread`,
//!   `tokio::runtime::Builder::new_current_thread`,
//!   `tokio::runtime::Runtime::new`, `tokio::runtime::Handle::try_current`,
//!   `tauri::async_runtime::spawn`, `tauri::async_runtime::spawn_blocking`,
//!   `tauri::async_runtime::block_on`, `tauri::async_runtime::handle`,
//!   `std::thread::spawn`, `std::thread::Builder::new`, `thread::Builder::new`,
//!   `rayon::ThreadPoolBuilder::new`, `std::process::Command::new`,
//!   `tokio::process::Command::new`, `process::Command::new`.
//! - Banned runtime method calls: `.spawn(...)`, `.spawn_blocking(...)` and
//!   `.block_on(...)` whose receiver is a runtime-like value (`Handle`,
//!   `Runtime`, `RunTime`, `handle`, `runtime`, `run_time`, a field of one of
//!   those names, or a `Handle::try_current`/`Runtime::new`/builder call).
//! - `MUST` skip items and impl items carrying `#[cfg(test)]` (including
//!   `cfg(all(..., test, ...))`), test files and test directories; tests may
//!   build their own runtimes. The one Tauri registration call
//!   `tauri::async_runtime::set` is not banned: Mountain passes it
//!   `Hosted::Execution::Runtime::Tauri_Handle_Of`.
//! - The owner home `Substrate/Hosted/Source` (including `Execution/**`,
//!   `Process/**` and `Platform/Process/**`) and this validator are excluded.
//! - Scanned roots: `Element` and `Substrate` Rust sources. Generated output,
//!   documentation, build outputs, fixtures and vendored code are excluded.
//! - Removal-only baseline: `Legacy` rows are `(Path, Max_Hits,
//!   Justification)`.
//!   - A current hit in a file absent from `Legacy` is an `Error`.
//!   - A file with more current hits than its row's `Max_Hits` is an `Error`
//!     for every hit beyond the allowance.
//!   - A file with fewer hits than its row is `Info` debt reduction; a row with
//!     no current hit is `Info` to delete. Shrinking is progress; never add
//!     rows to hide new construction.
//! - `MUST` report every new hit, not stop at the first.
//! - `MUST` be registered in `Validate::Registry::All`, which makes it run in
//!   `Maintain Validate` and in `Maintain Gate` through
//!   `Gate::Derivation::Validation_HarnessCheck`.
//!
//! ## Limits
//!
//! - Path matching is exact after joining segments: a bare imported alias (`use
//!   tokio::spawn as Go; Go(...)`) or a re-exported short name is not resolved
//!   by name alone; such sites remain visible to review and the baseline scan.
//!   Macro bodies are not expressions and are not inspected.
//! - The runtime method heuristic is name-based (no type information): a
//!   non-runtime receiver named `Handle`/`Runtime` is reported, and a runtime
//!   hidden behind an unrelated variable name is not.
//! - `Legacy` allowances were seeded from a superset lexical count so every
//!   existing AST hit fits; an allowance may exceed the current AST count and
//!   then reports shrink debt rather than an error.
//! - A file that cannot be parsed is a `Warning` and is skipped, never silently
//!   treated as clean.

/// First-party roots scanned for raw execution construction.
const Roots:&[&str] = &["Element", "Substrate"];

/// Source suffix scanned.
const Extensions:&[&str] = &[".rs"];

/// Owner home and this validator are allowed to name the raw primitives.
const Owner_Prefixes:&[&str] = &[
	"Substrate/Hosted/Source/",

	"Element/Maintain/Configuration/Source/Validate/Check/Execution_Spawn.rs",
];

/// Directory names never descended into while scanning.
const Ignore_Dirs:&[&str] = &[
	"Target",

	"target",

	"node_modules",

	"Generated",

	"generated",

	"Documentation",

	"Test",

	"Tests",

	"tests",

	"test",

	"fixtures",

	"fixture",

	"testdata",

	"vendor",

	"vendored",

	"third_party",

	"dist",

	"coverage",

	".git",

	".turbo",

	"Dependency",
];

/// Banned qualified call paths, matched exactly after joining segments.
const Path_Patterns:&[&str] = &[
	"tokio::spawn",

	"tokio::task::spawn",

	"tokio::task::spawn_blocking",

	"tokio::runtime::Builder::new_multi_thread",

	"tokio::runtime::Builder::new_current_thread",

	"tokio::runtime::Runtime::new",

	"tokio::runtime::Handle::try_current",

	"tauri::async_runtime::spawn",

	"tauri::async_runtime::spawn_blocking",

	"tauri::async_runtime::block_on",

	"tauri::async_runtime::handle",

	"std::thread::spawn",

	"std::thread::Builder::new",

	"thread::Builder::new",

	"rayon::ThreadPoolBuilder::new",

	"std::process::Command::new",

	"tokio::process::Command::new",

	"process::Command::new",
];

/// Existing raw construction files that are not migrated yet, each with the
/// maximum allowed hit count and the explicit reason it remains. Removal-only:
/// shrink or delete rows as files migrate; never add a row for a new site.
const Legacy:&[(&str, usize, &str)] = &[
	(
		"Element/Air/Configuration/Source/Authentication/AuthenticationService/Save/StartBackgroundTasks.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Binary/Support/Daemon/RunDaemon.rs",

		6,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Configuration/ConfigurationManager/Load.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Configuration/HotReload/Config/ConfigHotReload/New/EnableFileWatching.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Configuration/HotReload/Config/ConfigHotReload/New/StartReloadProcessor.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Daemon/DaemonManager/Generate/Generate2/InstallSystemdService.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Daemon/DaemonManager/Install/Uninstall/UninstallLaunchdService.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Daemon/DaemonManager/Install/Uninstall/UninstallSystemdService.rs",

		6,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Downloader/DownloadManager/Methods/Queue/ProcessQueue.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Downloader/DownloadManager/Methods/Queue/StartBackgroundTasks.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Downloader/DownloadManager/Methods/Set/DownloadFileWithChunks.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Indexing/Background/Max/StartBackgroundTasks.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Indexing/Background/Max/StartDebounceProcessor.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Indexing/Background/ReactorIndexer.rs",

		10,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Indexing/FileIndexer/FileIndexer/New/IndexDirectory.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Indexing/Scan/ScanDirectory/Matches/ScanDirectoriesParallel.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Indexing/Scan/ScanDirectory/Scan/CheckDirectoryPermissions.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Indexing/Scan/ScanDirectory/Scan/ScanDirectory.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Indexing/Scan/ScanFile/Read/GetFileSize.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Indexing/Scan/ScanFile/Read/ValidateFileAccess.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Indexing/Store/UpdateIndex/Watcher/RebuildIndex.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Plugins/Runtime/PluginLoader/CaptureStream.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Plugins/Runtime/PluginLoader/LoadedPlugin/Spawn.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Plugins/Runtime/PluginSandbox/Prepare.rs",

		10,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Security/RateLimiter/RateLimiterStruct/Get/StartCleanupTask.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Security/SecureStorage/SecureStorageStruct/New/New.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Tracing/TraceGenerator/Methods/Query/CleanupOldSpans.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Live/StartBackgroundTasks.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify2/ApplyLinuxDebUpdate.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify2/ApplyLinuxRpmUpdate.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify2/ApplyMacOSUpdate.rs",

		12,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify2/ApplyWindowsUpdate.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Air/Configuration/Source/Vine/Server/AirVinegRPCService/New/ImplAirService.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Cache/Configuration/Source/PathCanon/SpawnDiagnosticLogger.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Echo/Configuration/Source/Scheduler/Builder/Build.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Echo/Configuration/Source/Scheduler/Methods/Create.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/API/VSCode/CommandSurface/CommandNamespace/Methods/Registry/Notify.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/API/VSCode/CommandSurface/DebugNamespace.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/API/VSCode/CommandSurface/DebugNamespace/Methods/Transport/Forward.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/API/VSCode/CommandSurface/DiagnosticCollection/Fire.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/API/VSCode/Contract/Registration.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/API/VSCode/Contract/Registration/Send.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/API/VSCode/LanguageSurface/LanguageNamespace/Methods/Languages/SetTextDocumentLanguage.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/API/VSCode/LanguageSurface/LanguageNamespace/Methods/Registration/Register_With_Trigger.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/API/VSCode/WindowSurface/OutputChannel/Output/Notify.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/API/VSCode/WindowSurface/TerminalNamespace/Methods/Registration/CreateTerminal.rs",

		4,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/API/VSCode/WindowSurface/WebviewNamespace/Methods/Registration/CreateWebviewPanel.rs",

		4,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/API/VSCode/WindowSurface/Window/Methods/Core/Transport/Send.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/API/VSCode/WorkspaceSurface/TasksNamespace/Methods/Operations/ExecuteTask.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/API/VSCode/WorkspaceSurface/Workspace/Methods/Events/Subscribe/Notify.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/API/VSCode/WorkspaceSurface/WorkspaceConfiguration/Methods/Transport/Update.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/Binary/Build/ServiceRegister/Methods/StartHeartbeatLoop.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/Host/Runtime/Activation/Engine/ActivationEngine/Methods/Activation/PerformActivation.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/WASM/Bridge/EventDispatcher/Methods/Dispatch/DispatchEvent.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/WASM/Bridge/EventDispatcher/Methods/Provider/CallGuest.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/WASM/Engine/ModuleLoader/Methods/Loading/Load_With_Options.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Grove/Configuration/Source/WASM/Engine/Runtime/Methods/Construction/NewWithLimits.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Build/Coordinator.rs",

		24,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Build/Driver/CLI/Compile/Compile_Cocoon.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Build/Driver/CLI/Compile/Compile_Wind.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Build/Driver/Infer/Support/Upstream_Revision.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Tauri/Asset_Proactor.rs",

		16,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/CLI/Run/Generate/Derivations.rs",

		4,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/CLI/Run/Generate/Facts.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Console/Support/Rest_Reducer.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Derivation/Session.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Facts/Proactor.rs",

		14,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Facts/Rest.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Gate/Check/Surface/Water_Check.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Gate/Check/Surface/Water_Emit_Check.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Knowledge/Dispatch/Fn.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Run/Lifecycle/Process/Orchestrate/Launch/Execute.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Run/Lifecycle/Process/Orchestrate/Launch/Watcher.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Runtime/Command/Resolve.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Runtime/Command/Stream.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Runtime/Pool/Blocking/Within.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Runtime/Walk/Fn.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Template/Render.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Validate/Proactor.rs",

		18,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Viewer/Document.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Maintain/Configuration/Source/Watch/Run.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mist/Configuration/Source/Function/Start.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mist/Configuration/Source/WebSocket/Client/SpawnReader.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mist/Configuration/Source/WebSocket/Serve.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Build/Reactor/Lane.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/ApplicationState/Internal/ExtensionScanner/ScanAndPopulateExtensions.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/ApplicationState/Internal/Recovery/RecoverState/SafeStateOperationWithTimeout.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ProviderRegistration/Detached.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Core/Reactor/Handle.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Build/Builder/Scheme/Entry/LandSchemeHandlerAsync.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Build/Builder/Scheme/ForwardHTTPRequest.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Host/Debug/WebKitServer.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Host/Debug/WebKitServer/StartServer.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Host/DebugREPL/Forms/Alert.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Host/DebugREPL/Forms/Call.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Host/DebugREPL/Install.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Host/SingleInstance/Deliver/Start.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Host/SingleInstance/Listen/Start.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/IPC/Workspace/VineSubscribeCommand/VineSubscribeNotifications.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Close/Intercept.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Dirs/Resolve.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/MementoWorkSpace.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/PostSetup.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Registrations.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Window.rs",

		4,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Main/Entry/Boot.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run/RuntimeConfig.rs",

		5,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Main/Entry/Run.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Main/Entry/Setup.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Binary/Main/Entry/Window/Build.rs",

		5,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Core/Utility/EnhanceShellEnvironment/Launch/Begin.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Interface/UserInterfaceProvider.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Interface/UserInterfaceProvider/Dialogs/ShowOpenDialogNative.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Interface/UserInterfaceProvider/Dialogs/ShowSaveDialogNative.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Interface/WebviewProvider/Messaging/Listener/SetupWebviewMessageListenerImpl.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Interface/WebviewProvider/Runtime/StartVisibilityMonitor.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Language/EmbeddingProviderRefresh.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/FeatureMethods/Dispatch/InvokeProvider/Dispatch/ForwardCancellable.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/FeatureMethods/Dispatch/InvokeProviderMethod.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Runtime/DebugProvider/ConnectPipeServerAdapter.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Runtime/DebugProvider/ConnectServerAdapter.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Runtime/DebugProvider/SpawnExecutableAdapter.rs",

		4,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider/Contract/ImplTerminalProvider.rs",

		7,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider/Output/ReplayRouter.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/Queue/Operations/Enqueue.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/Queue/Operations/EnqueueBatch.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/Requests/AcquirePrioritySlot.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/Requests/SendRequestDeduplicated.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Transport/StorageProvider/WatchExtensionStorage.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Workspace/CustomEditorProvider/Methods/Lifecycle/ResolveCustomEditorDetailed.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Workspace/FileWatcherProvider/Events/DeferWatcher.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Workspace/FileWatcherProvider/State/Watchers/WatcherState/Get.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Contract/ImplSearch.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Contract/ImplSearch/Reactor.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/ExtensionManagement/VSIXInstaller/Install/InstallVSIX_WithPlatform.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/AdvancedFeatures/Features/Lifecycle/StartMonitoring.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/AdvancedFeatures/InitializeAdvancedFeatures.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/NotificationProgress/Handle.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/ReactorCommands/Runtime/Dispatch.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/ReactorConformance/DomainCommands.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Runtime.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/ReactorConformance/State/ExtensionMetadata.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/ReactorConformance/State/MainThreadSupport.rs",

		5,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/ReactorConformance/State/Mementos.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/ReactorConformance/State/ProviderRegistration.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/ReactorConformance/State/ScannedExtensions.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/ReactorDomainCommands/Runtime/Dispatch.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/SkyEmit/Coalesce.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/StatusReporter/Reporter/Emit/Alert.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/StatusReporter/Reporter/Start/Discovery.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/StatusReporter/Reporter/Start/Report.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/TauriIPCServer/StartHealthMonitoring.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/Commands/InitializeWindAdvancedSync.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/Operations/StartPerformanceMonitoring.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/Operations/StartSyncTask.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/UI/WindAdvancedSync/Lifecycle/StartSynchronization.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs",

		19,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Editor/Model/Document/ModelOpen.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Editor/Model/Document/ModelUpdateContent/Fn.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Editor/Model/Textfile/TextfileWrite.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Editor/Search/FindInFiles/Fn.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Cocoon/Request.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extension/ExtensionInstall/Fn.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extension/ExtensionUninstall.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extension/NotifyCocoonDeltaExtensions/Fn.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionLock/Table/Reactor/Runtime.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/FileSystem/Native/File/FileCloneNative.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/FileSystem/Native/File/FileDeleteNative.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/FileSystem/Native/File/FileMkdirNative.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/FileSystem/Native/File/FileRenameNative.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/FileSystem/Native/File/FileWriteNative.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeDialog/ShowOpenDialog.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Power/PowerSaveBlocker/Start.rs",

		5,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Shell/Dialog/PickFolder.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Shell/Dialog/ShowMessageBox.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Shell/Dialog/ShowSaveDialog.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Shell/Dialog/ShowSaveDialogUI.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/PlatformOpener/Open_Detached.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Git/Process/Handle.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Git/Shared/RunGit/Fn.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement/Launch/LaunchAndManageCocoonSideCar.rs",

		6,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement/Launch/SpawnRestartHandler.rs",

		5,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement/Launch/SweepStaleCocoon/Fn.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/ProcessManagement/HiddenCommand.rs",

		4,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/ExtensionHost/ConstructExtensionHostInitializationData.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Handler/Legacy/TreeView/EnqueueTreeViewEmit/GetOrInitChannel.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/ChannelSession.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericNotification/SkyEmit/Lifecycle/DebugLifecycle.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericNotification/SkyEmit/Notification/MarkersChange.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericRequest/FileSystem/Provider/UnregisterProvider.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/SpawnChannelReadPump.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/RunTime/Execute/ReactorLanes/mod.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Authentication/CreateEffect.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Clipboard/CreateEffect.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Commands/CreateEffect.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadServices/Support/Power/EnsurePowerMonitor.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/NativeHost/CreateEffect.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Task/Execution/SpawnLocalTask.rs",

		4,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/WindowUI/CreateEffect.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Vine/Server/MountainVinegRPCService/CocoonSession.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Vine/Server/MountainVinegRPCService/MountainVinegRPCService/Impl/ImplVineHost.rs",

		4,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Vine/Server/MountainVinegRPCService/SpawnCocoonChannelReadPump.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Vine/Server/MountainVinegRPCService/VineIPCProvider/ImplIPCProvider.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Vine/Server/RendererService/Service/SpawnRendererReadPump.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Mountain/Configuration/Source/Vine/Server/RendererService/Session/Controller.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Rest/Configuration/Source/Bundler/Run.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Pipeline/Run/Package.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Pipeline/Run/Rest.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Pipeline/Run/Rust.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Reload/HTTP/Bind.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Rest/Configuration/Source/Compiler/Lifecycle/Run/Driver.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Rest/Configuration/Source/Compiler/Lifecycle/Watch.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Rest/Configuration/Source/Compiler/Lifecycle/Watch/Poll.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Rest/Configuration/Source/Extension/Browser.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Rest/Configuration/Source/Extension/Compile.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Rest/Configuration/Source/Extension/Webview.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Rest/Configuration/Source/Fact/Manifest.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Rest/Configuration/Source/Modules/Engines.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/SideCar/Configuration/Source/Download.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Vine/Configuration/Source/Client/Dispatch/SendRequest/Cancellable.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Vine/Configuration/Source/Multiplexer/Multiplexer/Lifecycle/Open.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Vine/Configuration/Source/Multiplexer/Support/ReadPump.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Vine/Configuration/Source/Multiplexer/Support/SendErrorResponse.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Vine/Configuration/Source/Server/Notification/Command/RegisterCommand/GetOrInitChannel.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Vine/Configuration/Source/Server/Notification/Command/RegisterCommand/State.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Vine/Configuration/Source/Server/Notification/Decoration/DecorationTypeLifecycle/GetOrInitChannel.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Vine/Configuration/Source/Server/Notification/Decoration/DecorationTypeLifecycle/State.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Vine/Configuration/Source/Server/Notification/Decoration/SetTextEditorDecorations/GetOrInitChannel.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Vine/Configuration/Source/Server/Notification/Misc/OpenExternal.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Vine/Configuration/Source/Server/Notification/Output/OutputChannelCoalesce/Drain.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Vine/Configuration/Source/Server/Notification/Progress/ProgressReport/GetOrInitChannel.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Vine/Configuration/Source/Server/Notification/Progress/ProgressReport/State.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Vine/Configuration/Source/Server/SpawnBindTask.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Vine/Configuration/Source/Server/SpawnBindTaskWithShutdown.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Water/Compile/Source/Compile.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Water/Configuration/Source/CLI/Run.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Water/Flow/Source/Flow/Pass/Harness_Fn.rs",

		3,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Water/Harness/Source/Harness/ExtHost/Session/Start.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Water/Harness/Source/Harness/Output/Live/Start_Unix.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Water/Harness/Source/Harness/Stage/Launch/Fn.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Water/Shock/Source/Shock/Protocol/Request.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Water/Shock/Source/Shock/Protocol/Resolve.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Element/Water/Typecheck/Source/Typecheck/Capturing/ImplSystem.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Substrate/Console/Source/Telemetry/Runtime/Transport/Resolve.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Substrate/Console/Source/Telemetry/Runtime/Transport/Spawn.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Substrate/Eliminate/Source/Stage/Emit/Batch.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Substrate/Identity/Source/Configuration/Read/Compiler.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Substrate/Reactor/Source/Actor/Spawn_In.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Substrate/Reactor/Source/Actor/Spawn_Proactor_In.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Substrate/Reactor/Source/Actor/Spawn_Proactor.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Substrate/Reactor/Source/Actor/Spawn.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Substrate/Reactor/Source/Job/Handle.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Substrate/Reactor/Source/Job/Session.rs",

		6,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Substrate/Reactor/Source/Job/Start.rs",

		2,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Substrate/Reactor/Source/Operation/Lock.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Substrate/Reactor/Source/Operation/Operations/Admit.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Substrate/Reactor/Source/Supervisor/Join_Next.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Substrate/Reactor/Source/Supervisor/Spawn_Restartable.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),

	(
		"Substrate/Reactor/Source/Supervisor/Spawn.rs",

		1,

		"legacy raw spawn/runtime/pool/process construction; route through Hosted::Execution::Spawn/Runtime/Rayon and shrink this removal-only allowance",
	),
];

/// Report new raw execution construction and ratchet legacy ones.
pub fn Run(Options:&Options::Struct) -> Report::Report {

	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("execution-spawn");

	let mut New_Hits:Vec<String> = Vec::new();

	let mut Shrink_Notes:Vec<String> = Vec::new();

	let mut Matched:std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

	let mut Legacy_Hits:usize = 0;

	let mut Scanned_Files:usize = 0;

	let mut Unparsable:usize = 0;

	let Ignore_File:&dyn Fn(&str) -> bool = &Ignored_File;

	for Base in Roots {
		let Walk_Options = Walk_Options {
			Extensions:Some(Extensions),

			Ignore_Dirs,

			Ignore_File:Some(Ignore_File),

			Max_Bytes:None,
		};

		for File in Walk(&Root.join(Base), &Walk_Options) {
			let Relative = Relative_To(Root, &File);

			if Owner_Prefixes.iter().any(|Each| Relative.starts_with(Each)) {
				continue;
			}

			let Text = match std::fs::read_to_string(&File) {
				Ok(Text) => Text,

				Err(_) => continue,
			};

			Scanned_Files += 1;

			let File_Ast = match syn::parse_file(&Text) {
				Ok(File_Ast) => File_Ast,

				Err(Error) => {
					Unparsable += 1;

					Out.Warn(
						"execution-spawn-parse",

						&format!(
							"{Relative}: cannot parse Rust source ({Error}); skipped"
						),
					);

					continue;
				},
			};

			let Hits = Collect(&File_Ast);

			if Hits.is_empty() {
				continue;
			}

			let Allowance =
				Legacy.iter().find(|(Path, ..)| *Path == Relative.as_str());

			match Allowance {
				Some((_, Max, _)) => {
					Matched.insert(Relative.clone());

					Legacy_Hits += Hits.len().min(*Max);

					if Hits.len() > *Max {
						for (Line, Token) in Hits.iter().skip(*Max) {
							New_Hits.push(format!(
								"{Relative}:{Line}: raw `{Token}` beyond the legacy allowance of {Max}; route it through Hosted::Execution"
							));
						}
					} else if Hits.len() < *Max {
						Shrink_Notes.push(format!(
							"{Relative}: {} -> {} hit(s); lower or delete its Legacy row",

							Max,

							Hits.len()
						));
					}
				},

				None => {
					for (Line, Token) in &Hits {
						New_Hits.push(format!(
							"{Relative}:{Line}: raw `{Token}`; use Hosted::Execution::Spawn/Runtime/Rayon or add a justified Legacy row only for a non-migratable site"
						));
					}
				},
			}
		}
	}

	for (Path, ..) in Legacy {
		if !Matched.contains(*Path) {
			Shrink_Notes.push(format!(
				"{Path}: Legacy row has no current hit; delete it"
			));
		}
	}

	if New_Hits.is_empty() {
		Out.Pass(
			"no-raw-execution-construction",

			&format!(
				"{Scanned_Files} production Rust file(s) scanned; 0 new raw spawn/runtime/pool/process construction sites ({Legacy_Hits} legacy ratcheted in {} baseline file(s); {Unparsable} unparsable warned)",

				Legacy.len()
			),
		);
	} else {
		for Hit in &New_Hits {
			Out.Error("no-raw-execution-construction", Hit);
		}
	}

	if Legacy_Hits > 0 {
		Out.Info(
			"legacy-execution-construction",

			&format!(
				"{Legacy_Hits} raw spawn/runtime/pool/process construction hit(s) remain in {} baseline file(s); migrate to Hosted::Execution and shrink the Legacy row",

				Matched.len()
			),
		);
	}

	if !Shrink_Notes.is_empty() {
		Out.Info(
			"shrink-execution-baseline",

			&format!(
				"{} baseline row(s) can shrink or be deleted: {}",

				Shrink_Notes.len(),

				Shrink_Notes.join("; ")
			),
		);
	}

	Out
}

/// Collect every raw construction hit as `(1-based line, token)`.
fn Collect(File:&syn::File) -> Vec<(usize, String)> {

	struct Visitor {
		Hits:Vec<(usize, String)>,
	}

	impl<'ast> syn::visit::Visit<'ast> for Visitor {
		fn visit_item(&mut self, Item:&'ast syn::Item) {
			if Item_Attrs(Item).iter().any(Is_Cfg_Test) {
				return;
			}

			syn::visit::visit_item(self, Item);
		}

		fn visit_impl_item(&mut self, Item:&'ast syn::ImplItem) {
			if Impl_Item_Attrs(Item).iter().any(Is_Cfg_Test) {
				return;
			}

			syn::visit::visit_impl_item(self, Item);
		}

		fn visit_expr_call(&mut self, Node:&'ast syn::ExprCall) {
			if let syn::Expr::Path(Function) = &*Node.func {
				let Joined = Function
					.path
					.segments
					.iter()
					.map(|Segment| Segment.ident.to_string())
					.collect::<Vec<_>>()
					.join("::");

				if Path_Patterns.iter().any(|Each| *Each == Joined) {
					self.Hits.push((
						Function.path.span().start().line,

						format!("call `{Joined}`"),
					));
				}
			}

			syn::visit::visit_expr_call(self, Node);
		}

		fn visit_expr_method_call(&mut self, Node:&'ast syn::ExprMethodCall) {
			let Method = Node.method.to_string();

			if matches!(
				Method.as_str(),

				"spawn" | "spawn_blocking" | "block_on"
			) && Looks_Like_Runtime(&Node.receiver)

			{
				self.Hits.push((
					Node.method.span().start().line,

					format!("runtime method `.{Method}`"),
				));
			}

			syn::visit::visit_expr_method_call(self, Node);
		}
	}

	let mut Visitor = Visitor { Hits:Vec::new() };

	syn::visit::Visit::visit_file(&mut Visitor, File);

	let mut Hits = Visitor.Hits;

	Hits.sort_by_key(|(Line, _)| *Line);

	Hits
}

/// Whether `Name` looks like a runtime or handle binding.
fn Runtime_Name(Name:&str) -> bool {

	Name.contains("Handle")

		|| Name.contains("Runtime")

		|| Name.contains("RunTime")

		|| matches!(Name, "handle" | "runtime" | "run_time")
}

/// Whether an expression names a runtime-like receiver.
fn Looks_Like_Runtime(Expression:&syn::Expr) -> bool {

	match Expression {
		syn::Expr::Path(Path) => {
			Path.path
				.segments
				.last()
				.is_some_and(|Segment| Runtime_Name(&Segment.ident.to_string()))
		},

		syn::Expr::Field(Field) => {
			let Named = match &Field.member {
				syn::Member::Named(Ident) => Runtime_Name(&Ident.to_string()),

				syn::Member::Unnamed(_) => false,
			};

			Named || Looks_Like_Runtime(&Field.base)
		},

		syn::Expr::Call(Call) => {
			match &*Call.func {
				syn::Expr::Path(Path) => {
					Path.path.segments.last().is_some_and(|Segment| {
						matches!(
							Segment.ident.to_string().as_str(),

							"try_current"
								| "new_multi_thread"
								| "new_current_thread"
								| "new"
						)
					})
				},

				_ => false,
			}
		},

		syn::Expr::MethodCall(Call) => {
			matches!(
				Call.method.to_string().as_str(),

				"unwrap" | "expect" | "handle" | "try_current"
			) && Looks_Like_Runtime(&Call.receiver)
		},

		syn::Expr::Try(Attempt) => Looks_Like_Runtime(&Attempt.expr),

		syn::Expr::Reference(Reference) => Looks_Like_Runtime(&Reference.expr),

		syn::Expr::Paren(Paren) => Looks_Like_Runtime(&Paren.expr),

		_ => false,
	}
}

/// Attributes of one item.
fn Item_Attrs(Item:&syn::Item) -> &[syn::Attribute] {

	match Item {
		syn::Item::Const(Each) => &Each.attrs,

		syn::Item::Enum(Each) => &Each.attrs,

		syn::Item::ExternCrate(Each) => &Each.attrs,

		syn::Item::Fn(Each) => &Each.attrs,

		syn::Item::ForeignMod(Each) => &Each.attrs,

		syn::Item::Impl(Each) => &Each.attrs,

		syn::Item::Macro(Each) => &Each.attrs,

		syn::Item::Mod(Each) => &Each.attrs,

		syn::Item::Static(Each) => &Each.attrs,

		syn::Item::Struct(Each) => &Each.attrs,

		syn::Item::Trait(Each) => &Each.attrs,

		syn::Item::TraitAlias(Each) => &Each.attrs,

		syn::Item::Type(Each) => &Each.attrs,

		syn::Item::Union(Each) => &Each.attrs,

		syn::Item::Use(Each) => &Each.attrs,

		_ => &[],
	}
}

/// Attributes of one impl item.
fn Impl_Item_Attrs(Item:&syn::ImplItem) -> &[syn::Attribute] {

	match Item {
		syn::ImplItem::Const(Each) => &Each.attrs,

		syn::ImplItem::Fn(Each) => &Each.attrs,

		syn::ImplItem::Type(Each) => &Each.attrs,

		syn::ImplItem::Macro(Each) => &Each.attrs,

		_ => &[],
	}
}

/// Whether an attribute is `#[cfg(test)]` (or an `all(...)` that requires it).
fn Is_Cfg_Test(Attr:&syn::Attribute) -> bool {

	let Tokens = Attr.meta.to_token_stream().to_string().replace(' ', "");

	Tokens == "cfg(test)"
		|| (Tokens.starts_with("cfg(all(") && Tokens.contains("test"))
}

/// Whether a file name is a test module or test file (excluded by policy).
fn Ignored_File(Name:&str) -> bool {

	let Stem = Name.rsplit_once('.').map(|(Before, _)| Before).unwrap_or(Name);

	matches!(Stem, "Test" | "Tests" | "tests")

		|| Name.contains(".test.")

		|| Name.contains(".spec.")
}

use syn::spanned::Spanned as _;

use quote::ToTokens;

use crate::Validate::{
	Options,
	Report,
	Repository::{Relative_To, Walk, Walk_Options},
};
