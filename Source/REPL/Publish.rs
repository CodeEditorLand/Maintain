//! # REPL::Publish: the viewer's container, generated and launched
//!
//! ## What this is
//!
//! Two verbs over one artefact. `publish` writes the container's own files -
//! its `Dockerfile` and its `.dockerignore` - from the template below, and
//! `run publish` builds that image and starts it.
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
//! ## What it refuses
//!
//! - A hand-edited Dockerfile: the file says it is generated, and the generator
//!   is the only thing that decides its content.
//! - A container that answers only on loopback: `HOST` is set to `0.0.0.0`,
//!   because `topcoat::start` binds `127.0.0.1` when it is unset and a published
//!   port would reach nothing.
//! - A second container under the same name: an existing one is removed first,
//!   so a rerun replaces rather than fails.

use std::path::{Path, PathBuf};

use crate::Runtime::{
	Command::Run,
	Report::{self, Word},
};

/// The directory the container's crate lives in, below the Land root.
const Directory:&str = "Container/REPLViewer";

/// The image tag this repository builds and runs.
const Tag:&str = "replviewer:local";

/// The container name, so a rerun replaces the one already running.
const Name:&str = "replviewer";

/// The host port the viewer is published on.
const Port:&str = "3000";

/// Write the container's files.
pub fn Fn(LandRoot:&Path) -> Result<(), String> {
	let At = LandRoot.join(Directory);

	match At.is_dir() {
		true => {},

		false => {
			return Err(format!("no container crate at {}", At.display()));
		},
	}

	let Dockerfile_Changed = Write(&At.join("Dockerfile"), &Dockerfile())?;

	let Ignore_Changed = Write(&At.join(".dockerignore"), Dockerignore)?;

	// A file that already held these bytes was not written, and the record says
	// so rather than claiming a write that did not happen.
	let Record = |Changed:bool| match Changed {
		true => Word::Write,

		false => Word::Skipped,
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
			let Said = match Run::Fn("docker", &["logs", "--tail", "20", Name], &At) {
				Ok(Each) => format!("{}{}", Each.Stdout.trim(), Each.Stderr.trim()),

				Err(_) => String::from("(the container is gone)"),
			};

			return Err(format!("container {} did not stay up: {}", Name, Said));
		},
	}

	Report::Line(
		Word::Done,
		&[
			&format!("{} running", Name),
			&format!("http://127.0.0.1:{}", Port),
		],
	);

	Ok(())
}

/// Write one generated file, and answer whether its bytes changed.
fn Write(At:&PathBuf, Text:&str) -> Result<bool, String> {
	match std::fs::read_to_string(At) {
		Ok(Existing) if Existing == Text => Ok(false),

		_ => {
			std::fs::write(At, Text)
				.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

			Ok(true)
		},
	}
}

/// The container's ignore file: the build context is the crate, not its output.
const Dockerignore:&str = "Target\ntarget\n.cache\n";

/// The container's `Dockerfile`.
///
/// Three steps in the build stage, and the middle one is the reason this file
/// is generated rather than typed: the viewer is compiled, the bundle is
/// written from that exact binary, and only then is the pair copied into the
/// runtime stage.
fn Dockerfile() -> String {
	format!(
		"# Generated by `Maintain REPL publish`. Edit the generator, not this file.\n\
		 \n\
		 # Both stages are the same Debian release on purpose: the binary is linked\n\
		 # against the build image's glibc, and a runtime stage one release behind\n\
		 # fails at exec with `GLIBC_2.38 not found` rather than at build time.\n\
		 FROM rust:1-slim-trixie AS build\n\
		 \n\
		 WORKDIR /src\n\
		 \n\
		 COPY Cargo.toml Cargo.lock ./\n\
		 \n\
		 COPY Source ./Source\n\
		 \n\
		 RUN cargo build --release --locked --bin REPLViewer --bin Bundle\n\
		 \n\
		 # The bundle is keyed by hashes baked into the binary just built, so it\n\
		 # has to be written from that binary and no other.\n\
		 RUN ./target/release/Bundle ./target/release/REPLViewer ./target/release/assets\n\
		 \n\
		 FROM debian:trixie-slim\n\
		 \n\
		 RUN useradd --create-home --uid 10001 viewer\n\
		 \n\
		 WORKDIR /app\n\
		 \n\
		 # `AssetBundle::load` reads `assets` beside the executable.\n\
		 COPY --from=build /src/target/release/REPLViewer ./REPLViewer\n\
		 \n\
		 COPY --from=build /src/target/release/assets ./assets\n\
		 \n\
		 USER viewer\n\
		 \n\
		 # `topcoat::start` binds 127.0.0.1 unless HOST says otherwise, and a\n\
		 # loopback bind inside a container publishes nothing.\n\
		 ENV HOST=0.0.0.0\n\
		 \n\
		 ENV PORT={Port}\n\
		 \n\
		 EXPOSE {Port}\n\
		 \n\
		 ENTRYPOINT [\"/app/REPLViewer\"]\n"
	)
}
