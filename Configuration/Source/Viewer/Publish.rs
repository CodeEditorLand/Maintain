//! # Viewer::Publish: the viewer's container, projected and launched
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Result<(), String>`: render the Dockerfile and
//!   compose documents, write `Container/ConsoleViewer.Dockerfile`,
//!   `Container/ConsoleViewer.Dockerfile.dockerignore`,
//!   `Container/Console.yaml` and `Container/ConsoleCollector.yaml`, and
//!   report each as `Write` or `Skipped`.
//! - `Run(LandRoot:&Path) -> Result<(), String>`: project the files, build
//!   `Tag`, remove any existing `Name` container, run the compose stack and
//!   verify the container stays up.
//! - `MUST` overwrite a generated file only when its bytes differ (mechanism:
//!   `Project::Write` returns the changed flag, mapped to `Word::Write` or
//!   `Word::Skipped`).
//! - `MUST` read the port from the Dockerfile's `EXPOSE` line (mechanism:
//!   `Port` scans `Dockerfile.lines()` and errors when none is found).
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
//! Cohesive mechanism: `Fn`, `Run` and the container constants share the one
//! projected file set; `Run` calls `Fn` before building.

use std::path::Path;

use Evidential::Word;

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

	// The compose stack builds `Container/ConsoleViewer.Dockerfile` from the
	// Land root context, so the image file sits beside the crate rather than
	// inside it.
	let Dockerfile_Path = LandRoot.join("Container/ConsoleViewer.Dockerfile");

	// A Dockerfile-specific ignore sits beside the Dockerfile and applies to the
	// Land-root build context the compose stack names.
	let Ignore_Path = LandRoot
		.join("Container/ConsoleViewer.Dockerfile.dockerignore");

	let Compose_Path = LandRoot.join("Container/Console.yaml");

	let Collector_Path = LandRoot.join("Container/ConsoleCollector.yaml");

	let Dockerfile_Changed =
		Project::Write(&Dockerfile_Path, &Dockerfile_Text)?;

	let Ignore_Changed =
		Project::Write(&Ignore_Path, Dockerignore)?;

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

		&[&Ignore_Path.display().to_string()],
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

		&[
			"build",

			"--tag",

			Tag,

			"--file",

			"Container/ConsoleViewer.Dockerfile",

			"."
		],

		LandRoot,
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

	// The compose file is named relative to the Land root so the command line
	// carries no host-specific absolute path.
	let Compose_File = "Container/Console.yaml";

	// The collector reaches the viewer by service name on the compose network;
	// a bare `docker run` leaves the viewer on the default bridge where
	// `Viewer` does not resolve. Down first removes the stack's containers so
	// the up below recreates them on the shared network.
	let _ = Run::Fn(
		"docker",

		&["compose", "-f", Compose_File, "down"],

		LandRoot,
	);

	let Start = M!(Run::Fn(
		"docker",

		&["compose", "-f", Compose_File, "up", "-d", "--no-build"],

		LandRoot,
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
