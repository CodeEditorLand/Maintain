//! # Viewer::Publish: the viewer's container, projected and launched
//!
//! ## What this is
//!
//! Two operations over one artefact. `Maintain Console --Publish` renders
//! the container's own files - its `Dockerfile`, `.dockerignore`, collector
//! config and compose stack - from the plain documents beside this module into
//! the crate's directory, and `Maintain Console --Run` builds that image and
//! starts the stack. The `Dockerfile` goes through `Document`, a Topcoat view,
//! so the artefact is rendered by the same pipeline the viewer itself uses.
//!
//! ## Why it exists
//!
//! The viewer could not be built into an image at all: its asset bundle is
//! written by a bundler that ships as a library with no command, and the
//! manifest it writes is keyed by hashes baked into one specific binary. A
//! `Dockerfile` typed by hand would compile the viewer and then start a process
//! that panics resolving an asset nothing produced. The file here is that
//! Dockerfile - an ordinary one, with no holes - carried into the binary by
//! `include_str!` and projected to where the build reads it, so there is one
//! copy to edit and the step that writes the bundle cannot be forgotten.
//!
//! The port is not a second spelling either: `EXPOSE` in the Dockerfile is the
//! only place it is stated, and `Run` reads it from there.
//!
//! ## What it refuses
//!
//! - A Console command: the Console exposes only store and kernel internals;
//!   only the `Maintain` binary reaches docker.
//! - A hand-edited artefact: `Publish` overwrites
//!   `Container/ConsoleViewer.Dockerfile`, `Container/Console.yaml` and
//!   `Container/ConsoleCollector.yaml` from the documents beside this file
//!   whenever the bytes differ.
//! - A container that answers only on loopback: the document sets `HOST` to
//!   `0.0.0.0`, because `topcoat::start` binds `127.0.0.1` when it is unset and
//!   a published port would reach nothing.
//! - A second container under the same name: an existing one is removed first,
//!   so a rerun replaces rather than fails.
//! - A success reported for a dead container: `docker run --detach` returns
//!   zero the moment the container is created, so the container is asked
//!   whether it is still running and its own last words are the failure.

use std::path::Path;

use ::Evidential::Word;

use crate::Runtime::{Command::Run, Project, Report};
use super::Document;

/// The directory the container's crate lives in, below the Land root.
const Directory:&str = "Container/ConsoleViewer";

/// The image tag this repository builds and runs; the compose stack names the
/// same image, so the two paths cannot produce two different ones.
const Tag:&str = "land-console-viewer:local";

/// The container name, so a rerun replaces the one already running.
const Name:&str = "Land-Console-Viewer";

/// The container's `Dockerfile`: an ordinary file, carried as text.
const Dockerfile:&str = include_str!("ConsoleViewer.Dockerfile");

/// The compose stack that runs the viewer beside the collector and the UIs.
const Compose:&str = include_str!("Console.yaml");

/// The container's ignore file.
const Dockerignore:&str = include_str!("Dockerignore");

/// The collector's configuration: the OTLP receiver that forwards to the
/// viewer over the compose network.
const Collector:&str = include_str!("ConsoleCollector.yaml");

/// The port the document exposes, read from its own `EXPOSE` line.
fn Port() -> Result<String, String> {
	for Line in Dockerfile.lines() {
		match Line.trim().strip_prefix("EXPOSE ") {
			Some(Value) => {
				return Ok(Value.trim().to_string());
			},

			None => {},
		}
	}

	Err(String::from("Dockerfile: no `EXPOSE` line states the port"))
}

/// Project the container's files into its crate directory.
pub fn Fn(LandRoot:&Path) -> Result<(), String> {
	let At = LandRoot.join(Directory);

	match At.is_dir() {
		true => {},

		false => {
			return Err(format!("no container crate at {}", At.display()));
		},
	}

	let Dockerfile_Text = Document::Fn(Dockerfile)?;

	let Compose_Text = Document::Fn(Compose)?;

	// The compose stack builds `../ConsoleViewer.Dockerfile` from this context,
	// so the image file sits beside the crate rather than inside it.
	let Dockerfile_Path = LandRoot.join("Container/ConsoleViewer.Dockerfile");

	let Compose_Path = LandRoot.join("Container/Console.yaml");

	let Collector_Path = LandRoot.join("Container/ConsoleCollector.yaml");

	let Dockerfile_Changed =
		Project::Write(&Dockerfile_Path, &Dockerfile_Text)?;

	let Ignore_Changed =
		Project::Write(&At.join(".dockerignore"), Dockerignore)?;

	let Compose_Changed = Project::Write(&Compose_Path, &Compose_Text)?;

	let Collector_Changed = Project::Write(&Collector_Path, Collector)?;

	// A file that already held these bytes was not written, and the record says
	// so rather than claiming a write that did not happen.
	let Record = |Changed:bool| {
		match Changed {
			true => Word::Write,

			false => Word::Skipped,
		}
	};

	Report::Detail(
		Record(Dockerfile_Changed),
		&[&Dockerfile_Path.display().to_string()],
	);

	Report::Detail(
		Record(Ignore_Changed),
		&[&At.join(".dockerignore").display().to_string()],
	);

	Report::Detail(
		Record(Compose_Changed),
		&[&Compose_Path.display().to_string()],
	);

	Report::Detail(
		Record(Collector_Changed),
		&[&Collector_Path.display().to_string()],
	);

	Report::Line(
		Word::Note,
		&["Maintain Console --Publish projected the files; Maintain Console \
		   --Run builds and starts the image"],
	);

	Ok(())
}

/// Build the image `Publish` projected and start it.
pub fn Run(LandRoot:&Path) -> Result<(), String> {
	let At = LandRoot.join(Directory);

	let Port = Port()?;

	Fn(LandRoot)?;

	let Build = M!(Run::Fn(
		"docker",

		&["build", "--tag", Tag, "--file", "../ConsoleViewer.Dockerfile", "."],

		&At,
	)
	|> Text)?;

	match Build.Code {
		0 => {},

		Code => {
			return Err(format!(
				"docker build exited {Code}: {}",
				Build.Stderr.trim()
			));
		},
	}

	// A rerun replaces the running container rather than failing on the name.
	let _ = Run::Fn("docker", &["rm", "--force", Name], &At);

	let Compose_Path = LandRoot.join("Container/Console.yaml");

	let Compose_File = Compose_Path.display().to_string();

	// The collector reaches the viewer by service name on the compose network;
	// a bare `docker run` leaves the viewer on the default bridge where
	// `Viewer` does not resolve. Down first removes the stack's containers so
	// the up below recreates them on the shared network.
	let _ = Run::Fn(
		"docker",
		&["compose", "-f", Compose_File.as_str(), "down"],
		&At,
	);

	let Start = M!(Run::Fn(
		"docker",

		&["compose", "-f", Compose_File.as_str(), "up", "-d", "--no-build"],

		&At,
	)
	|> Text)?;

	match Start.Code {
		0 => {},

		Code => {
			return Err(format!(
				"docker compose exited {Code}: {}",
				Start.Stderr.trim()
			));
		},
	}

	// A detached start reports success even when the process dies on its first
	// instruction - a runtime stage one Debian release behind the build stage
	// does exactly that - so the container is asked whether it is still up, and
	// its own last words are carried into the failure when it is not.
	let State = M!(Run::Fn(
		"docker",

		&["inspect", "--format", "{{.State.Running}}", Name],

		&At,
	)
	|> Text)?;

	match (State.Code, State.Stdout.trim()) {
		(0, "true") => {},

		_ => {
			let Said =
				match Run::Fn("docker", &["logs", "--tail", "20", Name], &At) {
					Ok(Each) => {
						format!("{}{}", Each.Stdout.trim(), Each.Stderr.trim())
					},

					Err(_) => String::from("(the container is gone)"),
				};

			return Err(format!(
				"container {} did not stay up: {}",
				Name, Said
			));
		},
	}

	Report::Line(
		Word::Done,
		&[&format!("{} running", Name), &format!("http://127.0.0.1:{}", Port)],
	);

	Ok(())
}
