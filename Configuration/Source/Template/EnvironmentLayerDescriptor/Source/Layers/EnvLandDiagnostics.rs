/**
 * # Template::EnvironmentLayerDescriptor::Source::Layers::EnvLandDiagnostics: one authored `.env.Land` layer row.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Layers/EnvLandDiagnostics
 */

pub const Const: Layer = Layer {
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
};

use super::super::super::Model::{Chunk, Layer, Sample};
