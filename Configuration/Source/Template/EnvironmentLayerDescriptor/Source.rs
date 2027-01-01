//! # Template::EnvironmentLayerDescriptor::Source: the one authored env-layer layout, route-alias and inventory-layout descriptor
//!
//! ## Contract
//!
//! - `Layers() -> &'static [Layer]`: every layered `.env.Land*` file in
//!   projection order, each with its ordered `Chunk` rows and its `.Sample`
//!   fallback relation (`Same`, `Own` or `Absent`); every key/value pair is a
//!   typed `Entry` row and every prose block is a `Text` row, so one authored
//!   table owns every env-layer key and every file layout.
//! - `Inventory() -> &'static [Inventory_Layer]`: the land-config inventory
//!   layer order and JSDoc comment blocks; the rows themselves live in the one
//!   vocabulary owner `Hosted::Environment::Vocabulary::External_Rows()` and
//!   are rendered under their `Layer`.
//! - `Profile_Aliases() -> &'static [(&'static str, &'static str)]`: the
//!   route/profile alias rows (`d`, `de`, `dm`, `p`, `r`, `w`) the CLI alias
//!   resolver reads.
//! - `Environment_Prefixes() -> &'static [(&'static str, &'static str)]`: the
//!   per-crate environment-variable prefix rows.
//! - `MUST` stay the only authored copy of every `.env.Land*` key/value,
//!   inventory layer layout and route alias; `Render`, `Digest`, `Validate` and
//!   `Project` derive every byte from it and from
//!   `Hosted::Environment::Vocabulary`.
//!
//! ## Limits
//!
//! - Owns layout and env-layer rows only; the vocabulary of inventory and
//!   derived keys stays in `Hosted::Environment::Vocabulary` and
//!   rendering/projection stay in the sibling modules.
//!
//! Schema index: `Source` declares the layer, inventory-layout and alias
//! tables.

/// Every layered `.env.Land*` file in projection order.
pub fn Layers() -> &'static [Layer] {
	static ROWS: &[Layer] = &[
		Layer {
			File: r#".env.Land"#,

			Chunks: &[
				Chunk::Text(
					r#"# ===========================================================================
# Land tier-gating flags. Read by:
#   • Mountain's build.rs (Rust feature activation + rustc-env exposure)
#   • Cocoon's Bootstrap (esbuild `define` substitution)
#   • Wind's vite.config.ts (import.meta.env resolution)
#   • Sky's astro.config.ts (runtime __LandTiers injection)
#
# Every consumer reads this same file - if a tier flips, every Element
# picks up the change. Copy this file to `.env.Land` (gitignored) to
# override per machine. See:
#
#     Documentation/GitHub/Workflow/TierGatedImplementationSelection.md
#
# for the full cross-Element propagation workflow.
#
# ===========================================================================

# Product identity + version (Atom I5, single source of truth) --------------"#,
				),
				Chunk::Entry {
					Key: r#"ProductVersion"#,

					Value: r#""1.118.0""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductCommit"#,

					Value: r#""dev""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductQuality"#,

					Value: r#""development""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductNameShort"#,

					Value: r#""FIDDEE""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductNameLong"#,

					Value: r#""FIDDEE""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductApplicationName"#,

					Value: r#""fiddee""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductDataFolderName"#,

					Value: r#"".fiddee""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductURLProtocol"#,

					Value: r#""fiddee""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductServerApplicationName"#,

					Value: r#""fiddee-server""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductEmbedderIdentifier"#,

					Value: r#""fiddee-desktop""#,

					Active: true,
				},
				Chunk::Text(
					r#"# ProductFlavor - 10-char build flavor code (≤10 chars after fiddee-).
# Encodes routing decisions as 5 two-char groups.
#   Group 1: IPC mode + WebSocket (IM=IPC Mtn, ID=IPC Node, WD=WS Disabled)
#   Group 2: Tasks + Auth (TM=Tasks Mtn, TN=Tasks Node, AM=Auth Mtn, AN=Auth Node)
#   Group 3: Terminal + SCM + Debug (MM=all Mountain, NN=all Node)
#   Group 4: Search + Language + Output (MM=all Mountain)
#   Group 5: Storage + Model + TreeView + NativeHost + Encryption (MM=all Mtn)
# Set ProductFlavorLong=true to use human-readable names (F8, FR, FN, FC)."#,
				),
				Chunk::Entry {
					Key: r#"ProductFlavor"#,

					Value: r#""IWTNMMMMMM""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductFlavorLong"#,

					Value: r#"false"#,

					Active: false,
				},
				Chunk::Text(
					r#"
# Network ports (override for parallel sessions) ----------------------------"#,
				),
				Chunk::Entry {
					Key: r#"NetworkMountainPort"#,

					Value: r#"50051"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"NetworkCocoonPort"#,

					Value: r#"50052"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Transport + communication -------------------------------------------------"#,
				),
				Chunk::Entry {
					Key: r#"TierRemoteProcedureCall"#,

					Value: r#"gRPC"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierHTTPProxy"#,

					Value: r#"HandRolled"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierLogger"#,

					Value: r#"Standard"#,

					Active: true,
				},
				Chunk::Text(
					r#"# IPC routing strategy for Wind/Output TauriMainProcessService:
#   Mountain     (default) - all calls route to Mountain/Tauri IPC
#   NodeDeferred - Mountain first; miss falls through to Cocoon Node.js runtime
#   Node         - all calls bypass Mountain, go directly to Cocoon via gRPC"#,
				),
				Chunk::Entry {
					Key: r#"TierIPC"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# File system + search ------------------------------------------------------"#,
				),
				Chunk::Entry {
					Key: r#"TierFileSystem"#,

					Value: r#"Layer2"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierFindFiles"#,

					Value: r#"Layer3"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierGlob"#,

					Value: r#"JavaScript"#,

					Active: true,
				},
				Chunk::Text(
					r#"# Layer4 forwards `createFileSystemWatcher` to Mountain's native `notify`-crate
# backend in Environment/FileWatcherProvider.rs (FSEvents / inotify /
# ReadDirectoryChangesW, per-handle debounce, glob-to-regex filter). `Stub`
# drops every watch registration and blinds TypeScript / ESLint / Tailwind
# (and every other LSP-driven) extension to disk mutations. Keep Layer4 as
# the default; flip to Stub only for isolation debugging."#,
				),
				Chunk::Entry {
					Key: r#"TierFileWatcher"#,

					Value: r#"Layer4"#,

					Active: true,
				},
				Chunk::Text(
					r#"# Embedded   → assets baked into binary (self-contained, slower builds)
# FileSystem  → assets served from disk (faster builds, dev-friendly)"#,
				),
				Chunk::Entry {
					Key: r#"TierSchemeAssets"#,

					Value: r#"FileSystem"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# VS Code API surface -------------------------------------------------------"#,
				),
				Chunk::Entry {
					Key: r#"TierConfiguration"#,

					Value: r#"Cache"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierDiagnostics"#,

					Value: r#"Full"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierClipboard"#,

					Value: r#"Layer3"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierOpenExternal"#,

					Value: r#"Layer3"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierDocumentMirror"#,

					Value: r#"Full"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Lifecycle + concurrency ---------------------------------------------------"#,
				),
				Chunk::Entry {
					Key: r#"TierExtensionActivation"#,

					Value: r#"Parallel8"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierExtensionScan"#,

					Value: r#"Sequential"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierModuleCache"#,

					Value: r#"Simple"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Telemetry -----------------------------------------------------------------"#,
				),
				Chunk::Entry {
					Key: r#"TierTelemetry"#,

					Value: r#"Synchronous"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# ===========================================================================
# Per-subsystem routing tiers (compile-time baked, runtime overridable).
# Each tier names where the dispatch arms for a given IPC subsystem run:
#   Mountain - native Rust handler (default; fastest, requires Rust impl)
#   Node     - forward every command to Cocoon via gRPC (extension-host path)
#   Disabled - boot-time off switch (currently used by TierWebSocket)
#   Process  / WebWorker - TierExtensionHost only
#
# These values are read by build.rs at compile time (baked via cargo:rustc-env),
# and re-read at runtime by mod.rs so dev overrides via shell env survive.
# When wiring a new subsystem: add the var here, EmitTierDefaults in build.rs,
# turbo.json globalEnv, and the routing arm in mod.rs.
#
# Flavor overlays in .env.Land.{RustOnly,NodeFirst,Full} set all of these at
# once. Source one via `sh Maintain/Debug/Build.sh --flavor RustOnly` or
# `set -a; . .env.Land.RustOnly; set +a` before invoking the build.
# ==========================================================================="#,
				),
				Chunk::Entry {
					Key: r#"TierTerminal"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierSCM"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierDebug"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierLanguageFeatures"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierSearch"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierOutputChannel"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierNativeHost"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTreeView"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierStorage"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierModel"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTasks"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Text(
					r#"# Auth is served natively by Mountain (Authentication::ContractAuthentication); Cocoon has no auth route."#,
				),
				Chunk::Entry {
					Key: r#"TierAuth"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierEncryption"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierExtensionHost"#,

					Value: r#"Process"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierWebSocket"#,

					Value: r#"Disabled"#,

					Active: true,
				},
				Chunk::Text(
					r#"# Mist DNS server switch (opt-in; test/dev only).
#   Disabled - DNS server never starts (default; also compiled out unless the
#              `MistDNS`/`DNS` feature is enabled)
#   Enabled  - start the local `editor.land` authoritative server when the
#              feature is compiled in"#,
				),
				Chunk::Entry {
					Key: r#"MistDNS"#,

					Value: r#"Disabled"#,

					Active: true,
				},
				Chunk::Text(
					r#"# TierCommandEventBroadcast - opt-in dual-emit on the gRPC `Command.Execute`
# arm so `vscode.commands.onDidExecuteCommand` subscribers see commands
# invoked from extension hosts (not just from the workbench)."#,
				),
				Chunk::Entry {
					Key: r#"TierCommandEventBroadcast"#,

					Value: r#"Off"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Build/debug switches -------------------------------------------------------
# Disable=true  => skip ALL Output transforms (vanilla VS Code on Tauri)
# DisableUIFixes=true => skip only UI/rendering/CSS/animation transforms;
#   all wire patches, IPC, extensions, rewrites, and overlays remain active."#,
				),
				Chunk::Entry {
					Key: r#"Disable"#,

					Value: r#"false"#,

					Active: true,
				},
				Chunk::Text(
					r#"# DisableUIFixes controls CSS/rendering transforms at both Output and Sky
# build time. Uncomment to pin a value; otherwise the user's shell export
# or the default (false = apply all transforms) is used."#,
				),
				Chunk::Entry {
					Key: r#"DisableUIFixes"#,

					Value: r#"false"#,

					Active: false,
				},
				Chunk::Text(
					r#"# Agent/prompt directory switches (Common::Agent::Directory) ---------------
# Mountain ensures the VS Code agent directories exist at startup. Each row
# is switched off by setting its env var to 0/false/off/no; absent = on.
#   AgentClaude=0   skip ~/.claude/agents creation
#   AgentCopilot=0  skip ~/.copilot/agents creation
#   AgentMCP=0      switch off the .mcp.json row
# The benign-ENOENT classifier keeps every row's substring regardless of the
# switch, so disabling creation never turns quiet ENOENT probes into noise."#,
				),
				Chunk::Entry {
					Key: r#"AgentClaude"#,

					Value: r#"1"#,

					Active: false,
				},
				Chunk::Entry {
					Key: r#"AgentCopilot"#,

					Value: r#"1"#,

					Active: false,
				},
				Chunk::Entry {
					Key: r#"AgentMCP"#,

					Value: r#"1"#,

					Active: false,
				},
				Chunk::Text(
					r#"# Diagnostic/debug vars (Inspect, Trace, Record, Smoke, DebugServer) live
# in .env.Land.Diagnostics - source that overlay to activate them."#,
				),
			],

			Sample: Sample::Same,
		},
		Layer {
			File: r#".env.Land.Bundled"#,

			Chunks: &[
				Chunk::Text(
					r#"# ===========================================================================
# Land bundled-workbench env knobs. Read by:
#   • Maintain/{Release,Debug}/Build.sh (sets `Pack` and `Boot` from the
#     selected --profile; can be overridden by sourcing this file first)
#   • Element/Sky/astro.config.ts (drives Vite's rollupOptions.input)
#   • Element/Sky/Source/pages/index.astro (renders the bundled Layout
#     for the active workbench when `Boot=true`)
#
# Naming convention: every land-introduced env var is a single-word,
# action-oriented, PascalCase, present-tense verb. No multi-word concat,
# no LAND_ prefix - those are reserved for cross-tool conventions
# (NODE_ENV, RUST_LOG) we cannot rename.
# ===========================================================================

# Space-separated list of workbench variants to pack into a single
# Vite/Astro-bundled tree. Valid values: electron browser sessions
# workbench. Empty (default) emits no bundled tree."#,
				),
				Chunk::Entry { Key: r#"Pack"#, Value: r#""#, Active: true },
				Chunk::Text(
					r#"
# When true, index.astro renders the bundled Layout for the active
# workbench (when its variant is in `Pack`). When false, the existing
# dynamic-import path is used."#,
				),
				Chunk::Entry {
					Key: r#"Boot"#,

					Value: r#"false"#,

					Active: true,
				},
			],

			Sample: Sample::Same,
		},
		Layer {
			File: r#".env.Land.Extensions"#,

			Chunks: &[
				Chunk::Text(
					r#"# ===========================================================================
# Land extension directory configuration. Read by:
#   • Mountain's ScanPathConfigure (directory enumeration)
#   • Mountain's VsixInstaller (install destination root)
#   • Mountain's extension scanner (user vs system classification)
#
# Copy this file to `.env.Land.Extensions` (gitignored) to override the
# default directory layout. Naming convention: every Land env var is a
# single-word, action-oriented, PascalCase verb.
# ===========================================================================

# Built-in extension source (read-only, ships with Land) --------------------
# Relative to the Tauri bundle's Resources directory in production, or
# Element/Sky/Target/Static/Application/extensions in development."#,
				),
				Chunk::Entry { Key: r#"Ship"#, Value: r#""#, Active: false },
				Chunk::Text(
					r#"
# User extension install root ----------------------------------------------
# Where `InstallVsix` writes and where scanner enumerates user extensions.
# Default: $HOME/.land/extensions (or %APPDATA%\Land\extensions on Windows).
# VS Code equivalent: ~/.vscode/extensions."#,
				),
				Chunk::Entry { Key: r#"Lodge"#, Value: r#""#, Active: false },
				Chunk::Text(
					r#"
# Additional extension paths (colon-separated, macOS/Linux; semicolon
# on Windows). Scanned in order; duplicates by publisher.name are
# ignored. Matches VS Code's `--extensions-dir=<dir1>:<dir2>` CLI flag."#,
				),
				Chunk::Entry { Key: r#"Extend"#, Value: r#""#, Active: false },
				Chunk::Text(
					r#"
# Development extensions root. Repo-local extensions under active
# development. Matches VS Code's `--extensionDevelopmentPath=<dir>`.
# Extensions here always load regardless of enablement state."#,
				),
				Chunk::Entry { Key: r#"Probe"#, Value: r#""#, Active: false },
				Chunk::Text(
					r#"
# Skip built-in extensions (`--disable-extensions` + built-in exclusion).
# When true, only user + dev extensions load."#,
				),
				Chunk::Entry {
					Key: r#"Skip"#,

					Value: r#"false"#,

					Active: false,
				},
				Chunk::Text(
					r#"
# Mute all extensions (built-in, user, and dev)."#,
				),
				Chunk::Entry {
					Key: r#"Mute"#,

					Value: r#"false"#,

					Active: false,
				},
				Chunk::Text(
					r#"
# Auto-install built-in extensions (run `npm install --production` in each)."#,
				),
				Chunk::Entry {
					Key: r#"Wire"#,

					Value: r#"true"#,

					Active: false,
				},
				Chunk::Text(
					r#"
# Auto-install runtime dependencies for user-installed extensions."#,
				),
				Chunk::Entry {
					Key: r#"Install"#,

					Value: r#"true"#,

					Active: true,
				},
			],

			Sample: Sample::Same,
		},
		Layer {
			File: r#".env.Land.Node"#,

			Chunks: &[
				Chunk::Text(
					r#"# ===========================================================================
# Land Node.js runtime configuration. Read by:
#   • Mountain's NodeResolver (Cocoon sidecar spawn)
#   • Mountain's CocoonManagement (env forwarding to the spawned node)
#
# Copy this file to `.env.Land.Node` (gitignored) to pin a specific Node
# binary or override the shipped Node lookup. Naming convention: every
# Land env var is a single-word, action-oriented, PascalCase verb.
# ===========================================================================

# Explicit Node binary override ---------------------------------------------
# Absolute path to a `node` binary. If set and the file exists, Mountain
# uses it unconditionally and skips the version-manager / PATH chain.
# Leave unset to enable automatic resolution.
#
# Example:
#   Pick=/opt/homebrew/opt/node@24/bin/node
#   Pick=~/.nvm/versions/node/v24.15.0/bin/node"#,
				),
				Chunk::Entry { Key: r#"Pick"#, Value: r#""#, Active: false },
				Chunk::Text(
					r#"
# Minimum Node major version required by Cocoon -----------------------------
# Cocoon's bundled extension host needs Node >= 20 for the stable
# AbortSignal and structuredClone surface. If resolved node reports
# lower, Mountain logs a warning but still spawns (VS Code extensions
# mostly still work)."#,
				),
				Chunk::Entry {
					Key: r#"Require"#,

					Value: r#"20"#,

					Active: true,
				},
			],

			Sample: Sample::Same,
		},
		Layer {
			File: r#".env.Land.Production"#,

			Chunks: &[
				Chunk::Text(
					r#"# Sample: copy to `.env.Land.Production` (gitignored) to override locally.
# ===========================================================================
# Land tier-gating flags + product identity - PRODUCTION OVERLAY.
#
# `Maintain/Script/TierEnvironment.sh` sources `.env.Land.Production`
# AFTER `.env.Land` when the build is launched with `NODE_ENV=production`
# (or `Profile=*release*`). Every key here overrides the dev default in
# `.env.Land`. Keep this file in sync with `.env.Land` field-for-field;
# only the *values* should differ.
#
# Read by the same consumers as `.env.Land`:
#   • Mountain's build.rs (Rust feature activation + rustc-env exposure)
#   • Cocoon's Bootstrap (esbuild `define` substitution + process.env)
#   • Wind's vite.config.ts (import.meta.env resolution)
#   • Sky's astro.config.ts (runtime __LandTiers / __LandProduct injection,
#                            Sky/Public/product.json generation)
# ===========================================================================

# Product identity + version --------------------------------------------------
# `Quality=stable` flips Wind's productService into release-channel mode
# and gates the inline NLS source-map probe. `Commit` should be set by
# the release pipeline to the actual git SHA at tag time."#,
				),
				Chunk::Entry {
					Key: r#"ProductVersion"#,

					Value: r#""1.118.0""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductCommit"#,

					Value: r#""release""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductQuality"#,

					Value: r#""stable""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductNameShort"#,

					Value: r#""FIDDEE""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductNameLong"#,

					Value: r#""FIDDEE""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductApplicationName"#,

					Value: r#""fiddee""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductDataFolderName"#,

					Value: r#"".fiddee""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductURLProtocol"#,

					Value: r#""fiddee""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductServerApplicationName"#,

					Value: r#""fiddee-server""#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductEmbedderIdentifier"#,

					Value: r#""fiddee-desktop""#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Network ports -------------------------------------------------------------
# Same defaults as dev; release builds inherit the user's machine. Override
# in `.env.Land.Local` for parallel installs."#,
				),
				Chunk::Entry {
					Key: r#"NetworkMountainPort"#,

					Value: r#"50051"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"NetworkCocoonPort"#,

					Value: r#"50052"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Transport + communication -------------------------------------------------"#,
				),
				Chunk::Entry {
					Key: r#"TierRemoteProcedureCall"#,

					Value: r#"gRPC"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierHTTPProxy"#,

					Value: r#"HandRolled"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierLogger"#,

					Value: r#"Standard"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierIPC"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# File system + search ------------------------------------------------------"#,
				),
				Chunk::Entry {
					Key: r#"TierFileSystem"#,

					Value: r#"Layer2"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierFindFiles"#,

					Value: r#"Layer3"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierGlob"#,

					Value: r#"JavaScript"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierFileWatcher"#,

					Value: r#"Layer4"#,

					Active: true,
				},
				Chunk::Text(
					r#"# Production ships assets Brotli-baked into the binary (smaller total on
# distribution; the extra build time is acceptable for a release build).
# Set to FileSystem to produce a disk-based production build instead."#,
				),
				Chunk::Entry {
					Key: r#"TierSchemeAssets"#,

					Value: r#"Embedded"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# VS Code API surface -------------------------------------------------------"#,
				),
				Chunk::Entry {
					Key: r#"TierConfiguration"#,

					Value: r#"Cache"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierDiagnostics"#,

					Value: r#"Full"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierClipboard"#,

					Value: r#"Layer3"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierOpenExternal"#,

					Value: r#"Layer3"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierDocumentMirror"#,

					Value: r#"Full"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Lifecycle + concurrency ---------------------------------------------------"#,
				),
				Chunk::Entry {
					Key: r#"TierExtensionActivation"#,

					Value: r#"Parallel8"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierExtensionScan"#,

					Value: r#"Sequential"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierModuleCache"#,

					Value: r#"Simple"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Telemetry -----------------------------------------------------------------
# Tier surface only - the actual on/off switch lives in
# `.env.Land.Production.Telemetry` (`Capture=false`)."#,
				),
				Chunk::Entry {
					Key: r#"TierTelemetry"#,

					Value: r#"Synchronous"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# VS Code surface tiers -----------------------------------------------------
# Mirror of the `.env.Land` "VS Code surface" block. Production keeps the
# Mountain-native routing for every domain; flip individual entries to
# `Node` / `NodeDeferred` to fall back to the Cocoon path for a release-
# specific A/B comparison. Per the file-header invariant these tiers must
# appear field-for-field in this file too so production overrides are
# discoverable from the env-file surface (a fall-through to the build.rs
# default works but leaves the override invisible to operators)."#,
				),
				Chunk::Entry {
					Key: r#"TierTerminal"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierSCM"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierDebug"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierLanguageFeatures"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierSearch"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierOutputChannel"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierNativeHost"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTreeView"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierStorage"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierModel"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTasks"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierAuth"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierEncryption"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierExtensionHost"#,

					Value: r#"Process"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierWebSocket"#,

					Value: r#"Disabled"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Command-event broadcast tier ----------------------------------------------
# `On` would dual-emit `$acceptCommandExecuted` to Cocoon for every
# extension-host-originated `vscode.commands.executeCommand` call so
# peer extensions can observe the event. Default `Off` - the extra Vine
# notification roundtrip per executeCommand has a measurable latency
# cost; flip to `On` only when an installed peer extension needs the
# event."#,
				),
				Chunk::Entry {
					Key: r#"TierCommandEventBroadcast"#,

					Value: r#"Off"#,

					Active: true,
				},
				Chunk::Text(r#""#),
				Chunk::Entry {
					Key: r#"Disable"#,

					Value: r#"false"#,

					Active: true,
				},
			],

			Sample: Sample::Same,
		},
		Layer {
			File: r#".env.Land.Production.Bundled"#,

			Chunks: &[
				Chunk::Text(
					r#"# Sample: copy to `.env.Land.Production.Bundled` (gitignored) to override locally.
# ===========================================================================
# Land bundled-workbench env knobs - PRODUCTION OVERLAY.
#
# Sourced AFTER `.env.Land.Bundled.Sample` by `Maintain/Script/Tier
# Environment.sh` when `NODE_ENV=production`. Production builds always
# pack every workbench variant into one Vite/Astro-bundled tree so the
# shipped binary can switch between Electron / Browser / Sessions /
# Workbench layouts without re-bundling.
#
# Read by:
#   • Maintain/{Release,Debug}/Build.sh - sets `Pack` and `Boot` from
#     the selected --profile when this overlay is absent
#   • Element/Sky/astro.config.ts - drives Vite's rollupOptions.input
#   • Element/Sky/Source/pages/index.astro - renders the bundled Layout
#     for the active workbench when `Boot=true`
# ===========================================================================

# Pack every workbench variant. Production overrides the empty default
# in `.env.Land.Bundled.Sample` so a release build always has every
# layout available."#,
				),
				Chunk::Entry {
					Key: r#"Pack"#,

					Value: r#""electron browser sessions workbench""#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Render the bundled Layout for the active workbench at startup.
# Production overrides the dev default `Boot=false`."#,
				),
				Chunk::Entry { Key: r#"Boot"#, Value: r#"true"#, Active: true },
			],

			Sample: Sample::Same,
		},
		Layer {
			File: r#".env.Land.Production.Extensions"#,

			Chunks: &[
				Chunk::Text(
					r#"# Sample: copy to `.env.Land.Production.Extensions` (gitignored) to override locally.
# ===========================================================================
# Land extension directory configuration - PRODUCTION OVERLAY.
#
# Sourced AFTER `.env.Land.Extensions` by `Maintain/Script/Tier
# Environment.sh` when `NODE_ENV=production`. Production binaries ship
# their built-in extensions inside the Tauri bundle's `Resources/`
# directory; user extensions land in `$HOME/.fiddee/extensions` and are
# scanned alongside the built-ins on every boot.
#
# Read by:
#   • Mountain's ScanPathConfigure (directory enumeration)
#   • Mountain's VsixInstaller (install destination root)
#   • Mountain's extension scanner (user vs system classification)
# ===========================================================================

# Built-in extension source. Empty value lets Mountain auto-resolve to
# the bundle's `Resources/extensions` directory at runtime - the
# correct path differs between `.app`, `.dmg`, `.deb`, `.rpm`, `.msi`
# layouts so a hard-coded value here would break one of them."#,
				),
				Chunk::Entry { Key: r#"Ship"#, Value: r#""#, Active: false },
				Chunk::Text(
					r#"
# User extension install root. Empty = OS default
# (`$HOME/.fiddee/extensions` on Unix, `%APPDATA%\.fiddee\extensions` on
# Windows). Override only when shipping a portable layout."#,
				),
				Chunk::Entry { Key: r#"Lodge"#, Value: r#""#, Active: false },
				Chunk::Text(
					r#"
# Additional extension paths - empty in production. Power users set
# this via the `--extensions-dir=<dir1>:<dir2>` CLI flag at launch."#,
				),
				Chunk::Entry { Key: r#"Extend"#, Value: r#""#, Active: false },
				Chunk::Text(
					r#"
# Development extensions root - never set in production releases."#,
				),
				Chunk::Entry { Key: r#"Probe"#, Value: r#""#, Active: false },
				Chunk::Text(
					r#"
# Skip built-in extensions - OFF in production. The bundled built-ins
# are the curated set we ship; disabling them produces a near-empty
# editor."#,
				),
				Chunk::Entry {
					Key: r#"Skip"#,

					Value: r#"false"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Mute every extension - OFF in production. Used only for the dev-mode
# kernel-debugging build."#,
				),
				Chunk::Entry {
					Key: r#"Mute"#,

					Value: r#"false"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Auto-install built-in extensions' runtime dependencies. OFF in
# production - built-ins are pre-bundled with their `node_modules` at
# build time (the Sky build pipeline runs `npm install --production`
# during `astro build` and freezes the result into the resource tree).
# Re-running the install at boot would just be wasted I/O."#,
				),
				Chunk::Entry {
					Key: r#"Wire"#,

					Value: r#"false"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Auto-install user-extension runtime dependencies. ON in production -
# user extensions arrive via `.vsix` / direct copy and may not have
# their `node_modules` populated yet."#,
				),
				Chunk::Entry {
					Key: r#"Install"#,

					Value: r#"true"#,

					Active: true,
				},
			],

			Sample: Sample::Same,
		},
		Layer {
			File: r#".env.Land.Production.Node"#,

			Chunks: &[
				Chunk::Text(
					r#"# Sample: copy to `.env.Land.Production.Node` (gitignored) to override locally.
# ===========================================================================
# Land Node.js runtime configuration - PRODUCTION OVERLAY.
#
# Sourced AFTER `.env.Land.Node` by `Maintain/Script/TierEnvironment.sh`
# when `NODE_ENV=production`. Production binaries ship a pinned Node
# distribution under `Resources/node-<platform>-<version>/` (vendored
# by `Element/SideCar/Download.rs`); Mountain prefers the bundled
# binary unconditionally and only falls back to PATH lookup when the
# resource is missing (developer-mode unpacked install).
#
# Read by:
#   • Mountain's NodeResolver (Cocoon sidecar spawn)
#   • Mountain's CocoonManagement (env forwarding to the spawned node)
# ===========================================================================

# Explicit Node binary override. Empty in production so Mountain's
# bundle-relative resolver wins - the shipped binary lives at
# `Resources/node-<platform>-<version>/bin/node` (or `node.exe` on
# Windows) and Mountain finds it via `current_exe()` without needing
# a $PATH entry. Setting `Pick=` would force the resolver into PATH
# fallback even when the bundle is intact."#,
				),
				Chunk::Entry { Key: r#"Pick"#, Value: r#""#, Active: false },
				Chunk::Text(
					r#"
# Minimum Node major version required by Cocoon. Same as dev - Cocoon's
# bundled extension host needs Node >= 20 for stable AbortSignal and
# structuredClone. Production ships Node 24 so this is comfortably
# satisfied."#,
				),
				Chunk::Entry {
					Key: r#"Require"#,

					Value: r#"20"#,

					Active: true,
				},
			],

			Sample: Sample::Same,
		},
		Layer {
			File: r#".env.Land.Production.Telemetry"#,

			Chunks: &[
				Chunk::Text(
					r#"# Sample: copy to `.env.Land.Production.Telemetry` (gitignored) to override locally.
# ===========================================================================
# Land OTLP telemetry configuration - PRODUCTION OVERLAY.
#
# Sourced AFTER `.env.Land.Telemetry` by `Maintain/Script/TierEnvironment.sh`
# when `NODE_ENV=production`. PRODUCTION SHIPS WITH ZERO TELEMETRY.
#
# The release build's tree-shake gates (every Rust call gated on
# `cfg!(debug_assertions)`, every TS call gated on `import.meta.env.DEV` /
# `NODE_ENV !== "production"`) already drop every emit path. THIS FILE IS
# BELT-AND-BRACES: `Capture=false` and `Emit=false` short-circuit any path
# the tree-shake might have missed.
# ===========================================================================

# OTLP collector endpoint. Defaulted to localhost for local diagnosis."#,
				),
				Chunk::Entry {
					Key: r#"Pipe"#,

					Value: r#"http://127.0.0.1:4318"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# OTLP exporter. OFF in production."#,
				),
				Chunk::Entry {
					Key: r#"Emit"#,

					Value: r#"false"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Master telemetry kill switch - the most important line in this file."#,
				),
				Chunk::Entry {
					Key: r#"Capture"#,

					Value: r#"false"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Span filter. Empty / unset disables every span emit."#,
				),
				Chunk::Entry { Key: r#"Trace"#, Value: r#""#, Active: true },
				Chunk::Text(
					r#"
# Persist outgoing payloads to per-session NDJSON - OFF in production."#,
				),
				Chunk::Entry { Key: r#"Record"#, Value: r#"0"#, Active: true },
			],

			Sample: Sample::Same,
		},
		Layer {
			File: r#".env.Land.Production.Diagnostics"#,

			Chunks: &[
				Chunk::Text(
					r#"# Sample: copy to `.env.Land.Production.Diagnostics` (gitignored) to override locally.
# ===========================================================================
# Land diagnostic / debug-only env vars - PRODUCTION OVERLAY.
#
# Sourced AFTER `.env.Land.Diagnostics` by `Maintain/Script/Tier
# Environment.sh` when `NODE_ENV=production`. Every key shipped in the
# dev-mode `.env.Land.Diagnostics` is mirrored here with its production
# value (off by default, polyfills enabled, file-sink off).
#
# The dev-mode toggles `Inspect`, `Smoke`, `Trace`, `Record` are all
# OFF in production - they're development-only knobs. `Disable=false`
# is explicitly set so the dev-mode override doesn't accidentally
# leak into a production binary.
# ===========================================================================

# DevTools auto-open at boot - OFF in production. Explicit empty assignment
# (rather than a commented-out line) so a stray shell-level `export Inspect=1`
# leak does not survive into the release binary.
# (dev: `#Inspect=1`)"#,
				),
				Chunk::Entry { Key: r#"Inspect"#, Value: r#""#, Active: true },
				Chunk::Text(
					r#"
# Watch / hot-reload are development-only and stay off in production."#,
				),
				Chunk::Entry {
					Key: r#"Watch"#,

					Value: r#"false"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"HotReload"#,

					Value: r#"false"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"LiveReloadPort"#,

					Value: r#"8129"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# CommandCatalog smoke harness - OFF in production. Same explicit-empty
# pattern as `Inspect` for the same reason.
# (dev: `#Smoke=1`)"#,
				),
				Chunk::Entry { Key: r#"Smoke"#, Value: r#""#, Active: true },
				Chunk::Text(
					r#"
# Debug HTTP servers (Mountain :9933, Cocoon :9934) - OFF in production.
# `DebugServer=none` is parsed by `WebkitServer.rs::parse_mode()` as
# `LayerMode::Off`, gating both layers. Explicit assignment so the dev
# default cannot leak via shell environment.
# (dev: `#DebugServer=both`)"#,
				),
				Chunk::Entry {
					Key: r#"DebugServer"#,

					Value: r#"none"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Dev-log tag selection - empty string disables all dev-log emit.
# Mountain's IPC/DevLog reads `Trace`; absent / empty value silences
# every `dev_log!()` call site (the macro body is `cfg!(debug_assertions)`-
# gated so release builds drop it entirely; this is belt-and-braces).
# (dev: `#Trace=all`)"#,
				),
				Chunk::Entry { Key: r#"Trace"#, Value: r#""#, Active: true },
				Chunk::Text(
					r#"
# Persist Mountain dev-log to disk - OFF in production. The release
# binary should not write into `<app-data>/logs/<timestamp>/Mountain.dev.log`.
# (dev: `#Record=1`)"#,
				),
				Chunk::Entry { Key: r#"Record"#, Value: r#"0"#, Active: true },
				Chunk::Text(
					r#"
# Polyfill kill switch. Production keeps polyfills ON - the workbench
# needs every Land transform (Output rewrites, SkyBridge listeners,
# Cocoon spawn, CloseRequested intercept) to render correctly. The
# bisect / "stock VS Code" mode is a dev-only concern.
# (dev: `#Disable=true`)"#,
				),
				Chunk::Entry {
					Key: r#"Disable"#,

					Value: r#"false"#,

					Active: true,
				},
			],

			Sample: Sample::Same,
		},
		Layer {
			File: r#".env.Land.Production.Shim"#,

			Chunks: &[
				Chunk::Text(
					r#"# ===========================================================================
# Land Shim configuration - PRODUCTION OVERLAY.
#
# The development `.env.Land.Shim` enables the audit-only Proxy shim; release
# builds override it here so production ships with the shim disabled.
# ===========================================================================
"#,
				),
				Chunk::Entry {
					Key: r#"TierShim"#,

					Value: r#"None"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"ProductFlavor"#,

					Value: r#""IWTNMMMMMM""#,

					Active: true,
				},
			],

			Sample: Sample::Own(&[
				Chunk::Text(
					r#"# ===========================================================================
# Land Shim configuration - PRODUCTION OVERLAY SAMPLE.
#
# Copy to `.env.Land.Production.Shim` (gitignored) to override the local
# `.env.Land.Shim` (which may enable the audit-only Proxy shim in development).
# Production ships with the shim disabled.
# ===========================================================================

# Shim activation level. Production must not include the experimental shim."#,
				),
				Chunk::Entry {
					Key: r#"TierShim"#,
					Value: r#"None"#,
					Active: true,
				},
				Chunk::Text(
					r#"
# Keep the production flavor marker free of the experimental Shim suffix."#,
				),
				Chunk::Entry {
					Key: r#"ProductFlavor"#,
					Value: r#""IWTNMMMMMM""#,
					Active: true,
				},
			]),
		},
		Layer {
			File: r#".env.Land.Telemetry"#,

			Chunks: &[
				Chunk::Text(
					r#"# ===========================================================================
# Land OTLP telemetry configuration - sample overlay.
#   • Mountain's Binary/Build/Telemetry constants (Rust backend)
#   • Cocoon's Telemetry/OTLPBridge (Node)
#   • Wind / Sky / Worker bridges (browser + service worker)
#   • Console::Telemetry (Rust sidecars)
#
# Development opt-in only. Copy this file to `.env.Land.Telemetry` (gitignored)
# to override locally.
# ===========================================================================

# OTLP HTTP collector endpoint. Bound to localhost by Compose.yaml."#,
				),
				Chunk::Entry {
					Key: r#"Pipe"#,

					Value: r#"http://127.0.0.1:4318"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Independent toggle for the OTLP exporter side."#,
				),
				Chunk::Entry {
					Key: r#"Emit"#,

					Value: r#"false"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Master telemetry kill switch. `Capture=false` stops OTLP everywhere."#,
				),
				Chunk::Entry {
					Key: r#"Capture"#,

					Value: r#"false"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Span / element filter (RUST_LOG-like). Leave empty to let Diagnostics pick."#,
				),
				Chunk::Entry { Key: r#"Trace"#, Value: r#""#, Active: true },
				Chunk::Text(
					r#"
# Mirror outgoing payloads to a per-session NDJSON log. Enable with `Record=1`."#,
				),
				Chunk::Entry { Key: r#"Record"#, Value: r#"0"#, Active: true },
			],

			Sample: Sample::Own(&[
				Chunk::Text(
					r#"# ===========================================================================
# Land OTLP telemetry configuration - sample overlay.
#   • Mountain's Binary/Build/Telemetry constants (Rust backend)
#   • Cocoon's Telemetry/OTLPBridge (Node)
#   • Wind / Sky / Worker bridges (browser + service worker)
#   • Console::Telemetry (Rust sidecars)
#
# Safe default: telemetry is off until explicitly enabled. Copy this file to
# `.env.Land.Telemetry` (gitignored) to override locally.
# ===========================================================================

# OTLP HTTP collector endpoint. Bound to localhost by Compose.yaml."#,
				),
				Chunk::Entry {
					Key: r#"Pipe"#,
					Value: r#"http://127.0.0.1:4318"#,
					Active: true,
				},
				Chunk::Text(
					r#"
# Independent toggle for the OTLP exporter side."#,
				),
				Chunk::Entry {
					Key: r#"Emit"#,
					Value: r#"false"#,
					Active: true,
				},
				Chunk::Text(
					r#"
# Master telemetry kill switch. `Capture=false` stops OTLP everywhere."#,
				),
				Chunk::Entry {
					Key: r#"Capture"#,
					Value: r#"false"#,
					Active: true,
				},
				Chunk::Text(
					r#"
# Span / element filter (RUST_LOG-like). Leave empty to let Diagnostics pick."#,
				),
				Chunk::Entry { Key: r#"Trace"#, Value: r#""#, Active: true },
				Chunk::Text(
					r#"
# Mirror outgoing payloads to a per-session NDJSON log. Enable with `Record=1`."#,
				),
				Chunk::Entry { Key: r#"Record"#, Value: r#"0"#, Active: true },
			]),
		},
		Layer {
			File: r#".env.Land.Diagnostics"#,

			Chunks: &[
				Chunk::Text(
					r#"# ===========================================================================
# Land diagnostic overlay - SAMPLE. Copy to `.env.Land.Diagnostics`
# (real file, gitignored) and uncomment the keys you want flipped on.
# `Maintain/Script/TierEnvironment.sh` cascades real > .Sample > absent
# so this file ships as a runnable default for fresh clones.
#
# Single-word, action-oriented, PascalCase verb naming - same rule as
# every other Land env var. See the real `.env.Land.Diagnostics` for
# the canonical comment block per key.
# ===========================================================================

# Auto-open Mountain's WKWebView DevTools at boot. Steals macOS focus."#,
				),
				Chunk::Entry { Key: r#"Inspect"#, Value: r#"1"#, Active: true },
				Chunk::Text(
					r#"
# Watch-mode development: Rest serves the live provider on the Tauri dev URL."#,
				),
				Chunk::Entry {
					Key: r#"Watch"#,

					Value: r#"true"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"HotReload"#,

					Value: r#"true"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"LiveReloadPort"#,

					Value: r#"8129"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Expose the Mountain debug server (9933) and Cocoon proxy (9934)."#,
				),
				Chunk::Entry {
					Key: r#"DebugServer"#,

					Value: r#"both"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Optional explicit override; `build.devUrl` is the normal source."#,
				),
				Chunk::Entry {
					Key: r#"LandDevURL"#,

					Value: r#"https://127.0.0.1:8129"#,

					Active: false,
				},
				Chunk::Text(
					r#"
# Run Wind's CommandCatalog smoke harness against the live workbench."#,
				),
				Chunk::Entry { Key: r#"Smoke"#, Value: r#"1"#, Active: false },
				Chunk::Text(
					r#"
# Dev-log tag selection (comma-list, or `all`)."#,
				),
				Chunk::Entry {
					Key: r#"Trace"#,

					Value: r#"all"#,

					Active: false,
				},
				Chunk::Text(
					r#"
# Persist Mountain dev-log to <app-data>/logs/<timestamp>/Mountain.dev.log."#,
				),
				Chunk::Entry { Key: r#"Record"#, Value: r#"1"#, Active: false },
				Chunk::Text(
					r#"
# Master kill-switch: skip every Land-specific shim, polyfill, and
# connection attempt (Output transforms, SkyBridge listeners, Cocoon /
# Air spawn, CloseRequested intercept, smoke harness). Useful for
# bisecting whether a regression is in our customisations or upstream
# / Tauri / WKWebView itself. See `.env.Land.Diagnostics` for the full
# list of read sites."#,
				),
				Chunk::Entry {
					Key: r#"Disable"#,

					Value: r#"true"#,

					Active: false,
				},
				Chunk::Text(
					r#"
# Targeted UI/rendering kill-switch: skips all visual transforms
# (CSS, rAF, layout hints, compositor hints) while keeping wire
# patches (IPC, extensions, rewrites, overlays, telemetry) active."#,
				),
				Chunk::Entry {
					Key: r#"DisableUIFixes"#,

					Value: r#"true"#,

					Active: false,
				},
				Chunk::Text(
					r#"
# Activate the debug HTTP server(s). Mountain layer = port 9933,
# Cocoon layer = port 9934. Values: 1/mountain, cocoon/node, both/all.
# See `.env.Land.Diagnostics` for the full endpoint reference."#,
				),
				Chunk::Entry {
					Key: r#"DebugServer"#,

					Value: r#"1"#,

					Active: false,
				},
				Chunk::Entry {
					Key: r#"DebugServer"#,

					Value: r#"both"#,

					Active: false,
				},
			],

			Sample: Sample::Own(&[
				Chunk::Text(
					r#"# ===========================================================================
# Land diagnostic overlay - SAMPLE. Copy to `.env.Land.Diagnostics`
# (real file, gitignored) and uncomment the keys you want flipped on.
# `Maintain/Script/TierEnvironment.sh` cascades real > .Sample > absent
# so this file ships as a runnable default for fresh clones.
#
# Single-word, action-oriented, PascalCase verb naming - same rule as
# every other Land env var. See the real `.env.Land.Diagnostics` for
# the canonical comment block per key.
# ===========================================================================

# Auto-open Mountain's WKWebView DevTools at boot. Steals macOS focus."#,
				),
				Chunk::Entry {
					Key: r#"Inspect"#,
					Value: r#"1"#,
					Active: false,
				},
				Chunk::Text(
					r#"
# WebView2 CDP endpoint for static builds. Debug builds default to 9222 on
# 127.0.0.1; set a port to override it or 0 to disable it."#,
				),
				Chunk::Entry {
					Key: r#"CdpPort"#,
					Value: r#"9222"#,
					Active: false,
				},
				Chunk::Text(
					r#"
# Live watch defaults used by `pnpm tauri dev` / Rest Watch."#,
				),
				Chunk::Entry {
					Key: r#"Watch"#,
					Value: r#"true"#,
					Active: true,
				},
				Chunk::Entry {
					Key: r#"HotReload"#,
					Value: r#"true"#,
					Active: true,
				},
				Chunk::Entry {
					Key: r#"LiveReloadPort"#,
					Value: r#"8129"#,
					Active: true,
				},
				Chunk::Text(
					r#"
# Explicit override for the live dev server URL. `pnpm tauri dev` also reads
# `build.devUrl` from `Element/Mountain/tauri.conf.json` when this is unset."#,
				),
				Chunk::Entry {
					Key: r#"LandDevURL"#,
					Value: r#"https://127.0.0.1:8129"#,
					Active: false,
				},
				Chunk::Text(
					r#"
# Run Wind's CommandCatalog smoke harness against the live workbench."#,
				),
				Chunk::Entry { Key: r#"Smoke"#, Value: r#"1"#, Active: false },
				Chunk::Text(
					r#"
# Dev-log tag selection (comma-list, or `all`)."#,
				),
				Chunk::Entry {
					Key: r#"Trace"#,
					Value: r#"all"#,
					Active: false,
				},
				Chunk::Text(
					r#"
# Persist Mountain dev-log to <app-data>/logs/<timestamp>/Mountain.dev.log."#,
				),
				Chunk::Entry { Key: r#"Record"#, Value: r#"1"#, Active: false },
				Chunk::Text(
					r#"
# Master kill-switch: skip every Land-specific shim, polyfill, and
# connection attempt (Output transforms, SkyBridge listeners, Cocoon /
# Air spawn, CloseRequested intercept, smoke harness). Useful for
# bisecting whether a regression is in our customisations or upstream
# / Tauri / WKWebView itself. See `.env.Land.Diagnostics` for the full
# list of read sites."#,
				),
				Chunk::Entry {
					Key: r#"Disable"#,
					Value: r#"true"#,
					Active: false,
				},
				Chunk::Text(
					r#"
# Targeted UI/rendering kill-switch: skips all visual transforms
# (CSS, rAF, layout hints, compositor hints) while keeping wire
# patches (IPC, extensions, rewrites, overlays, telemetry) active."#,
				),
				Chunk::Entry {
					Key: r#"DisableUIFixes"#,
					Value: r#"true"#,
					Active: false,
				},
				Chunk::Text(
					r#"
# Activate the debug HTTP server(s). Mountain layer = port 9933,
# Cocoon layer = port 9934. Values: 1/mountain, cocoon/node, both/all.
# See `.env.Land.Diagnostics` for the full endpoint reference."#,
				),
				Chunk::Entry {
					Key: r#"DebugServer"#,
					Value: r#"1"#,
					Active: false,
				},
				Chunk::Entry {
					Key: r#"DebugServer"#,
					Value: r#"both"#,
					Active: false,
				},
			]),
		},
		Layer {
			File: r#".env.Land.Shim"#,

			Chunks: &[
				Chunk::Text(
					r#"# Sample: copy to `.env.Land.Shim` (gitignored) to override locally.
# ===========================================================================
# Flavor overlay: Shim (experimental) - deep-hook intercept + selective swallow.
# Sources on top of .env.Land to activate the VS Code engine shim at the
# Proxy level (audit only, no behavioral change).
#
# To activate:
#   export TierShim=Proxy
#   sh Maintain/Debug/Build.sh --profile debug-electron-bundled
#
# Or source this file before the build:
#   set -a; . .env.Land.Shim; set +a
#   sh Maintain/Debug/Build.sh --profile debug-electron-bundled
#
# ===========================================================================

# ═════════════════════════════════════════════════════════════════════════════
# SHIM ACTIVATION LEVEL
# ═════════════════════════════════════════════════════════════════════════════
# Start with Proxy (audit-only - logs every service resolution to dev stream,
# zero behavioral change). Once audit confirms safe domains, bump to Replace
# to swap individual services with Land shims.
#
#   None      - Off (default)
#   Proxy     - Audit only (safe default for experimentation)
#   Replace   - Replace services with Land shims
#   Own       - Land owns the InstantiationService
#   Preempt   - Land controls BrowserMain.open()"#,
				),
				Chunk::Entry {
					Key: r#"TierShim"#,

					Value: r#"None"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# ═════════════════════════════════════════════════════════════════════════════
# TIER OVERRIDES (same as .env.Land defaults - no change)
# ═════════════════════════════════════════════════════════════════════════════"#,
				),
				Chunk::Entry {
					Key: r#"TierIPC"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTerminal"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierSCM"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierDebug"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierLanguageFeatures"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierSearch"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierOutputChannel"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierNativeHost"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTreeView"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierStorage"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierModel"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTasks"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierAuth"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierEncryption"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierExtensionHost"#,

					Value: r#"Process"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierWebSocket"#,

					Value: r#"Disabled"#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Shim: IW-TN-AN-MM-MM-MM-S (same as default but with Shim marker)"#,
				),
				Chunk::Entry {
					Key: r#"ProductFlavor"#,

					Value: r#""IWTNMMMMMM""#,

					Active: true,
				},
			],

			Sample: Sample::Own(&[
				Chunk::Text(
					r#"# Sample: copy to `.env.Land.Shim` (gitignored) to override locally.
# ===========================================================================
# Flavor overlay: Shim (experimental) - deep-hook intercept + selective swallow.
# Sources on top of .env.Land to activate the VS Code engine shim at the
# Proxy level (audit only, no behavioral change).
#
# To activate:
#   export TierShim=Proxy
#   sh Maintain/Debug/Build.sh --profile debug-electron-bundled
#
# Or source this file before the build:
#   set -a; . .env.Land.Shim; set +a
#   sh Maintain/Debug/Build.sh --profile debug-electron-bundled
#
# ===========================================================================

# ═════════════════════════════════════════════════════════════════════════════
# SHIM ACTIVATION LEVEL
# ═════════════════════════════════════════════════════════════════════════════
# Default is None (shim off). Set Proxy (audit-only - logs every service
# resolution to dev stream, zero behavioral change) to experiment. Once audit
# confirms safe domains, bump to Replace to swap individual services.
#
#   None      - Off (default)
#   Proxy     - Audit only (safe default for experimentation)
#   Replace   - Replace services with Land shims
#   Own       - Land owns the InstantiationService
#   Preempt   - Land controls BrowserMain.open()"#,
				),
				Chunk::Entry {
					Key: r#"TierShim"#,
					Value: r#"None"#,
					Active: true,
				},
				Chunk::Text(
					r#"
# ═════════════════════════════════════════════════════════════════════════════
# TIER OVERRIDES (same as .env.Land defaults - no change)
# ═════════════════════════════════════════════════════════════════════════════"#,
				),
				Chunk::Entry {
					Key: r#"TierIPC"#,
					Value: r#"Mountain"#,
					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTerminal"#,
					Value: r#"Mountain"#,
					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierSCM"#,
					Value: r#"Mountain"#,
					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierDebug"#,
					Value: r#"Mountain"#,
					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierLanguageFeatures"#,
					Value: r#"Mountain"#,
					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierSearch"#,
					Value: r#"Mountain"#,
					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierOutputChannel"#,
					Value: r#"Mountain"#,
					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierNativeHost"#,
					Value: r#"Mountain"#,
					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTreeView"#,
					Value: r#"Mountain"#,
					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierStorage"#,
					Value: r#"Mountain"#,
					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierModel"#,
					Value: r#"Mountain"#,
					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTasks"#,
					Value: r#"Node"#,
					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierAuth"#,
					Value: r#"Mountain"#,
					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierEncryption"#,
					Value: r#"Mountain"#,
					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierExtensionHost"#,
					Value: r#"Process"#,
					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierWebSocket"#,
					Value: r#"Disabled"#,
					Active: true,
				},
				Chunk::Text(
					r#"
# Shim: IW-TN-AN-MM-MM-MM (same as default when the shim is off)"#,
				),
				Chunk::Entry {
					Key: r#"ProductFlavor"#,
					Value: r#""IWTNMMMMMM""#,
					Active: true,
				},
			]),
		},
		Layer {
			File: r#".env.Land.RustOnly"#,

			Chunks: &[
				Chunk::Text(
					r#"# Flavor overlay: RustOnly - all tiers Mountain (Rust-native, no Node fallback)"#,
				),
				Chunk::Entry {
					Key: r#"TierIPC"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTerminal"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierSCM"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierDebug"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierLanguageFeatures"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierSearch"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierOutputChannel"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierNativeHost"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTreeView"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierStorage"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierModel"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTasks"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierAuth"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierEncryption"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierExtensionHost"#,

					Value: r#"Process"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierWebSocket"#,

					Value: r#"Disabled"#,

					Active: true,
				},
				Chunk::Text(
					r#"# RustOnly: IW-TM-AM-MM-MM-MM (IPC Mtn, Tasks Mtn, Auth Mtn, all Mtn)"#,
				),
				Chunk::Entry {
					Key: r#"ProductFlavor"#,

					Value: r#""IWTAMMMMMM""#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Shim tier - deep-hook VS Code engine interception (experimental).
# None (default, zero overhead) | Proxy (audit) | Replace (services) | Own (engine hooks) | Preempt (full control)"#,
				),
				Chunk::Entry {
					Key: r#"TierShim"#,

					Value: r#"None"#,

					Active: true,
				},
			],

			Sample: Sample::Absent,
		},
		Layer {
			File: r#".env.Land.Reactor"#,

			Chunks: &[
				Chunk::Text(
					r#"# ===========================================================================
# Flavor overlay: Reactor - opt-in Rust reactor/proactor core.
# Enables Mountain's ReactorBackend umbrella, which includes every declared
# Reactor* gate and the ReactorBuild build-script lane. Orthogonal to the
# tier flavors and the Bundled packaging overlay; combine them freely.
#
# LAND_REACTOR_BUILD=1 remains a separate cache/timing switch for the build
# system and is not required to compile the gated runtime.
# ==========================================================================="#,
				),
				Chunk::Entry {
					Key: r#"CargoFeatures"#,

					Value: r#"ReactorBackend"#,

					Active: true,
				},
			],

			Sample: Sample::Absent,
		},
		Layer {
			File: r#".env.Land.Full"#,

			Chunks: &[
				Chunk::Text(
					r#"# ===========================================================================
# Flavor overlay: Full - Rust native where it exists, Mist WS, NodeDeferred IPC.
# The "ship it" flavor once Mist is stable. NodeDeferred at IPC layer so
# unknown commands still waterfall to Cocoon for standard VS Code execution.
# ===========================================================================
"#,
				),
				Chunk::Entry {
					Key: r#"TierIPC"#,

					Value: r#"NodeDeferred"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTerminal"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierSCM"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierDebug"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierLanguageFeatures"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierSearch"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierOutputChannel"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierNativeHost"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTreeView"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierStorage"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierModel"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTasks"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierAuth"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierEncryption"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierExtensionHost"#,

					Value: r#"Process"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierWebSocket"#,

					Value: r#"Mist"#,

					Active: true,
				},
				Chunk::Text(
					r#"# Full: ID-TN-MM-MM-MM-MM (IPC NodeDeferred, WS Mist, Tasks Node, Auth Mountain-native, rest Mtn)"#,
				),
				Chunk::Entry {
					Key: r#"ProductFlavor"#,

					Value: r#""IFTNMMMMMM""#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Shim tier - deep-hook VS Code engine interception (experimental).
# None (default, zero overhead) | Proxy (audit) | Replace (services) | Own (engine hooks) | Preempt (full control)"#,
				),
				Chunk::Entry {
					Key: r#"TierShim"#,

					Value: r#"None"#,

					Active: true,
				},
			],

			Sample: Sample::Absent,
		},
		Layer {
			File: r#".env.Land.NodeFirst"#,

			Chunks: &[
				Chunk::Text(
					r#"# Flavor overlay: Node - application tiers route to Cocoon (Node.js waterfall).
# Native host capabilities (environment paths, native dialogs, clipboard, window
# zoom/geometry, OS properties/color scheme) are implemented only by Mountain's
# Tauri webview; Cocoon is headless and answers null for them, so TierNativeHost
# stays Mountain. Wind also pins the nativeHost/window/dialog/nativeDialog
# prefixes to Mountain regardless of this value. Auth is served natively by
# Mountain's Authentication::ContractAuthentication (Cocoon has no auth route), so TierAuth
# stays Mountain."#,
				),
				Chunk::Entry {
					Key: r#"TierIPC"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTerminal"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierSCM"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierDebug"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierLanguageFeatures"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierSearch"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierOutputChannel"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierNativeHost"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTreeView"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierStorage"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierModel"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierTasks"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierAuth"#,

					Value: r#"Mountain"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierEncryption"#,

					Value: r#"Node"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierExtensionHost"#,

					Value: r#"Process"#,

					Active: true,
				},
				Chunk::Entry {
					Key: r#"TierWebSocket"#,

					Value: r#"Disabled"#,

					Active: true,
				},
				Chunk::Text(
					r#"# Node: IN-TN-MM-NN-NN-NN (IPC Node, Tasks Node, Auth Mountain-native, rest Node)"#,
				),
				Chunk::Entry {
					Key: r#"ProductFlavor"#,

					Value: r#""INTNNNNNNN""#,

					Active: true,
				},
				Chunk::Text(
					r#"
# Shim tier - deep-hook VS Code engine interception (experimental).
# None (default, zero overhead) | Proxy (audit) | Replace (services) | Own (engine hooks) | Preempt (full control)"#,
				),
				Chunk::Entry {
					Key: r#"TierShim"#,

					Value: r#"None"#,

					Active: true,
				},
			],

			Sample: Sample::Absent,
		},
	];

	ROWS
}

/// The land-config inventory layer order and JSDoc comment blocks.
pub fn Inventory() -> &'static [Inventory_Layer] {
	static ROWS: &[Inventory_Layer] = &[
		Inventory_Layer {
			Name: r#"android"#,

			Comment: r#"		/**
		 * Android Configuration
		 * Android SDK and NDK settings.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"api"#,

			Comment: r#"		/**
		 * API Configuration
		 * External API settings.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"apple"#,

			Comment: r#"		/**
		 * Apple Signing Configuration
		 * Apple developer account and signing settings.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"build_config"#,

			Comment: r#"		/**
		 * Build Configuration
		 * String values for build configuration.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"build_flags"#,

			Comment: r#"		/**
		 * Build Flags
		 * Boolean flags that control build behavior.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"ci"#,

			Comment: r#"		/**
		 * CI/CD Configuration
		 * Continuous integration settings.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"mountain"#,

			Comment: r#"		/**
		 * Mountain/Cocoon Configuration
		 * Mountain binary and service settings.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"node"#,

			Comment: r#"		/**
		 * Node.js Configuration
		 * Node.js runtime settings.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"other"#,

			Comment: r#"		/**
		 * Other Configuration
		 * Miscellaneous environment variables.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"rust"#,

			Comment: r#"		/**
		 * Rust Configuration
		 * Rust runtime settings.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"tauri"#,

			Comment: r#"		/**
		 * Tauri Configuration
		 * Tauri-specific environment variables.
		 */"#,
		},
	];

	ROWS
}

/// The route/profile alias rows the CLI alias resolver reads.
pub fn Profile_Aliases() -> &'static [(&'static str, &'static str)] {
	&[
		(r#"d"#, r#"debug"#),
		(r#"de"#, r#"debug-electron"#),
		(r#"dm"#, r#"debug-mountain"#),
		(r#"p"#, r#"production"#),
		(r#"r"#, r#"release"#),
		(r#"w"#, r#"web-browser"#),
	]
}

/// The per-crate environment-variable prefix rows.
pub fn Environment_Prefixes() -> &'static [(&'static str, &'static str)] {
	&[
		(r#"air"#, r#"AIR_"#),
		(r#"cocoon"#, r#"MOUNTAIN_"#),
		(r#"grove"#, r#"VSCODE_"#),
		(r#"maintain"#, r#"LAND_"#),
	]
}

use super::Model::{Chunk, Inventory_Layer, Layer, Sample};
