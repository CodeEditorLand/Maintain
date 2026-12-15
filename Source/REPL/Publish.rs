//! # REPL::Publish: the viewer's container, generated and launched
//!
//! ## What this is
//!
//! Two verbs over one artefact. `publish` renders the container's own files -
//! its `Dockerfile` and its `.dockerignore` - from the templates beside this
//! module, and `run publish` builds that image and starts it.
//!
//! ## Why it exists
//!
//! The viewer could not be built into an image at all: its asset bundle is
//! written by a bundler that ships as a library with no command, and the
//! manifest it writes is keyed by hashes baked into one specific binary. A
//! `Dockerfile` typed by hand would compile the viewer and then start a process
//! that panics resolving an asset nothing produced. Generating the file from
//! one template means the step that writes the bundle cannot be forgotten, and
//! `run publish` is the same generation followed by the two commands it names.
//!
//! The document itself lives in `Dockerfile.template` and
//! `Dockerignore.template` beside this file, so it reads as the artefact it is;
//! this module owns the holes and the launch, not the text.
//!
//! ## What it refuses
//!
//! - A hand-edited Dockerfile: the file says it is generated from a template,
//!   and the template is the only thing that decides its content.
//! - A container that answers only on loopback: the template sets `HOST` to
//!   `0.0.0.0`, because `topcoat::start` binds `127.0.0.1` when it is unset and
//!   a published port would reach nothing.
//! - A second container under the same name: an existing one is removed first,
//!   so a rerun replaces rather than fails.
//! - A success reported for a dead container: `docker run --detach` returns
//!   zero the moment the container is created, so the container is asked
//!   whether it is still running and its own last words are the failure.

use std::path::Path;

use crate::Runtime::{
	Command::Run,
	Report::{self, Word},
	Template,
};

/// The directory the container's crate lives in, below the Land root.
const Directory:&str = "Container/REPLViewer";

/// The image tag this repository builds and runs.
const Tag:&str = "replviewer:local";

/// The container name, so a rerun replaces the one already running.
const Name:&str = "replviewer";

/// The host port the viewer is published on.
const Port:&str = "3000";

/// The container's `Dockerfile`, as a document rather than a Rust string.
const Dockerfile:&str = include_str!("Dockerfile.template");

/// The container's ignore file, as a document.
const Dockerignore:&str = include_str!("Dockerignore.template");

/// Write the container's files.
pub fn Fn(LandRoot:&Path) -> Result<(), String> {
	let At = LandRoot.join(Directory);

	match At.is_dir() {
		true => {},

		false => {
			return Err(format!("no container crate at {}", At.display()));
		},
	}

	let Dockerfile_Text = Template::Render(Dockerfile, &[("Port", Port)])?;

	let Ignore_Text = Template::Render(Dockerignore, &[])?;

	let Dockerfile_Changed = Template::Write(&At.join("Dockerfile"), &Dockerfile_Text)?;

	let Ignore_Changed = Template::Write(&At.join(".dockerignore"), &Ignore_Text)?;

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
		&[&At.join("Dockerfile").display().to_string()],
	);

	Report::Detail(
		Record(Ignore_Changed),
		&[&At.join(".dockerignore").display().to_string()],
	);

	Report::Line(
		Word::Note,
		&["publish: image is built and started by `run publish`"],
	);

	Ok(())
}

/// Build the image `publish` generated and start it.
pub fn Run(LandRoot:&Path) -> Result<(), String> {
	let At = LandRoot.join(Directory);

	Fn(LandRoot)?;

	let Build = Run::Fn(
		"docker",
		&["build", "--tag", Tag, "--file", "Dockerfile", "."],
		&At,
	)
	.map_err(|Cause| format!("{Cause}"))?;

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

	let Start = Run::Fn(
		"docker",
		&[
			"run",
			"--detach",
			"--name",
			Name,
			"--publish",
			&format!("{}:{}", Port, Port),
			Tag,
		],
		&At,
	)
	.map_err(|Cause| format!("{Cause}"))?;

	match Start.Code {
		0 => {},

		Code => {
			return Err(format!(
				"docker run exited {Code}: {}",
				Start.Stderr.trim()
			));
		},
	}

	// A detached start reports success even when the process dies on its first
	// instruction - a runtime stage one Debian release behind the build stage
	// does exactly that - so the container is asked whether it is still up, and
	// its own last words are carried into the failure when it is not.
	let State = Run::Fn(
		"docker",
		&["inspect", "--format", "{{.State.Running}}", Name],
		&At,
	)
	.map_err(|Cause| format!("{Cause}"))?;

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
