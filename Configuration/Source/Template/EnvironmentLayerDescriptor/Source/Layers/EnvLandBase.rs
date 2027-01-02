/**
 * # Template::EnvironmentLayerDescriptor::Source::Layers::EnvLandBase: one authored `.env.Land` layer row.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Layers/EnvLandBase
 */

pub const Const: Layer = Layer {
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
};

use super::super::super::Model::{Chunk, Layer, Sample};
