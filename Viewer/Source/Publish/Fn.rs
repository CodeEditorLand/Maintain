//! # Viewer::Publish::Fn: project the container's files into its crate directory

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

	// The compose stack builds `TelemetryStack/ConsoleViewer.Dockerfile` from the
	// Land root context, so the image file sits beside the crate rather than
	// inside it.
	let Dockerfile_Path = LandRoot.join("TelemetryStack/ConsoleViewer.Dockerfile");

	// A Dockerfile-specific ignore sits beside the Dockerfile and applies to
	// the Land-root build context the compose stack names.
	let Ignore_Path =
		LandRoot.join("TelemetryStack/ConsoleViewer.Dockerfile.dockerignore");

	let Compose_Path = LandRoot.join("TelemetryStack/Console.yaml");

	let Collector_Path = LandRoot.join("TelemetryStack/ConsoleCollector.yaml");

	let Dockerfile_Changed = Project::Fn(&Dockerfile_Path, &Dockerfile_Text)?;

	let Ignore_Changed = Project::Fn(&Ignore_Path, Dockerignore)?;

	let Compose_Changed = Project::Fn(&Compose_Path, &Compose_Text)?;

	let Collector_Changed = Project::Fn(&Collector_Path, Collector)?;

	// A file that already held these bytes was not written, and the record says
	// so rather than claiming a write that did not happen.
	let Record = |Changed:bool| {
		match Changed {
			true => Word::Write,

			false => Word::Skipped,
		}
	};

	Report::Detail::Fn(
		Record(Dockerfile_Changed),

		&[&Dockerfile_Path.display().to_string()],
	);

	Report::Detail::Fn(
		Record(Ignore_Changed),

		&[&Ignore_Path.display().to_string()],
	);

	Report::Detail::Fn(
		Record(Compose_Changed),

		&[&Compose_Path.display().to_string()],
	);

	Report::Detail::Fn(
		Record(Collector_Changed),

		&[&Collector_Path.display().to_string()],
	);

	Report::Line::Fn(
		Word::Note,

		&["Maintain Console --Publish projected the files; Maintain Console \
		   --Run builds and starts the image"],
	);

	Ok(())
}

use std::path::Path;

use Evidential::Record::Word::Enum::RecordWord as Word;

use ::Runtime::{Project, Report};

use crate::Document;

use super::Assets::{
	Collector::Const as Collector,
	Compose::Const as Compose,
	Directory::Const as Directory,
	Dockerfile::Const as Dockerfile,
	Dockerignore::Const as Dockerignore,
};
