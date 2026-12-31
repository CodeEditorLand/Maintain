//! # Viewer::Publish: the viewer's container, projected and launched
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path) -> Result<(), String>`: render the Dockerfile and
//!   compose documents, write `TelemetryStack/ConsoleViewer.Dockerfile`,
//!   `TelemetryStack/ConsoleViewer.Dockerfile.dockerignore`,
//!   `TelemetryStack/Console.yaml` and `TelemetryStack/ConsoleCollector.yaml`, and report
//!   each as `Write` or `Skipped`.
//! - `Run::Fn(LandRoot:&Path) -> Result<(), String>`: project the files, build
//!   `Assets::Tag::Const`, remove any existing `Assets::Name::Const` container,
//!   run the compose stack and verify the container stays up.
//! - `MUST` overwrite a generated file only when its bytes differ (mechanism:
//!   `Runtime::Project::Fn` returns the changed flag, mapped to `Word::Write`
//!   or `Word::Skipped`).
//! - `MUST` read the port from the Dockerfile's `EXPOSE` line (mechanism:
//!   `Port::Fn` scans `Dockerfile.lines()` and errors when none is found).
//! - Refuses a missing container crate directory, a failed `docker build`, a
//!   failed compose start and a container that is not running (mechanism:
//!   `Result` errors from `match` on `is_dir`, exit codes and `inspect`).
//!
//! ## Limits
//!
//! - Does not expose a Console command; only the `Maintain` binary reaches
//!   docker.
//! - Does not verify that the viewer answers HTTP, only that the container is
//!   still running.
//! - Does not manage the Docker daemon or create the container crate.
//!
//! Because: the viewer's asset bundle is written by a bundler with no
//! command, so a hand-typed Dockerfile would start a process that cannot
//! resolve its assets.
//!
//! Cohesive mechanism: `Fn::Fn`, `Run::Fn` and the `Assets` constants share the
//! one projected file set; `Run::Fn` calls `Fn::Fn` before building.
//!
//! Schema index: `Publish` declares its assets, `Fn`, `Port` and `Run`
//! children.

pub mod Assets;

pub mod Fn;

pub mod Port;

pub mod Run;
