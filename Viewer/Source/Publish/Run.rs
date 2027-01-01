//! # Viewer::Publish::Run: build the image `Publish` projected and start it

/// Build the image `Publish` projected and start it.
pub fn Fn(LandRoot:&Path) -> Result<(), String> {

	let At = LandRoot.join(Directory);

	let Port = super::Port::Fn()?;

	super::Fn::Fn(LandRoot)?;

	let Build = M!(Run::Fn(
		"docker",

		&[
			"build",

			"--tag",

			Tag,

			"--file",

			"TelemetryStack/ConsoleViewer.Dockerfile",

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
	let Compose_File = "TelemetryStack/Console.yaml";

	// The collector reaches the viewer by service name on the compose network;
	// a bare `docker run` leaves the viewer on the default bridge where
	// `Viewer` does not resolve. Down first removes the stack's containers so
	// the up below recreates them on the shared network.
	let _ =
		Run::Fn("docker", &["compose", "-f", Compose_File, "down"], LandRoot);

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

	Report::Line::Fn(
		Word::Done,

		&[&format!("{} running", Name), &format!("http://127.0.0.1:{}", Port)],
	);

	Ok(())
}

use std::path::Path;

use Evidential::Record::Word::Enum::RecordWord as Word;

use ::Runtime::{Command::Run, Report};

use super::Assets::{
	Directory::Const as Directory,
	Name::Const as Name,
	Tag::Const as Tag,
};
