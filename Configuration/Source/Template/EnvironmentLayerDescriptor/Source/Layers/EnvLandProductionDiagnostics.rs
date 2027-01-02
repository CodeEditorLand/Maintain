/**
 * # Template::EnvironmentLayerDescriptor::Source::Layers::EnvLandProductionDiagnostics: one authored `.env.Land` layer row.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Layers/EnvLandProductionDiagnostics
 */

pub const Const: Layer = Layer {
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
};

use super::super::super::Model::{Chunk, Layer, Sample};
