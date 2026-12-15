//! # Viewer: the REPLViewer container, projected and launched
//!
//! ## What this is
//!
//! The development-only viewer container for the REPL telemetry pipe: its
//! `Dockerfile`, `.dockerignore` and compose stack, rendered from the plain
//! documents beside this module, plus the docker build and run that start it.
//!
//! ## Why it exists
//!
//! The viewer is a separate Rust binary (`Container/REPLViewer`), not a REPL
//! command. The REPL exposes only store and kernel internals and must never be
//! able to build or launch a container. Publishing the viewer is a `Maintain`
//! CLI option on the `REPL` verb (`Maintain REPL --Publish Publish` /
//! `Maintain REPL --Publish Run`), outside the interactive REPL.
//!
//! ## What it refuses
//!
//! - A REPL command: the REPL has no `publish` or `run publish`; only the
//!   binary reaches docker.
//! - A hand-edited artefact: `Publish` overwrites the generated files whenever
//!   their bytes differ.
//!
//! Schema index: `Viewer` declares the viewer-container context.

pub mod Document;

pub mod Publish;

pub mod Verb;
