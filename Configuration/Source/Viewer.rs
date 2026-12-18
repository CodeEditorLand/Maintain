//! # Viewer: the ConsoleViewer container, projected and launched
//!
//! ## What this is
//!
//! The development-only viewer container for the Console telemetry pipe: its
//! `Dockerfile`, `.dockerignore` and compose stack, rendered from the plain
//! documents beside this module, plus the docker build and run that start it.
//!
//! ## Why it exists
//!
//! The viewer is a separate Rust binary (`Container/ConsoleViewer`), not a Console
//! command. The Console exposes only store and kernel internals and must never be
//! able to build or launch a container. Publishing the viewer is a `Maintain`
//! CLI option on the `Console` verb (`Maintain Console --Publish` / `Maintain Console
//! --Run`), outside the interactive Console.
//!
//! ## What it refuses
//!
//! - A Console command: the Console has no `publish` or `run publish`; only the
//!   binary reaches docker.
//! - A hand-edited artefact: `Publish` overwrites the generated files whenever
//!   their bytes differ.
//!
//! Schema index: `Viewer` declares the viewer-container context.

pub mod Document;

pub mod Publish;
