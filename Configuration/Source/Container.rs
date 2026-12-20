//! # Container: the optional development telemetry stack
//!
//! ## Contract
//!
//! - `Run::Fn(&Path, Verb::Enum) -> Type<()>`: brings the Jaeger telemetry
//!   compose stack up or down, or the Console collector stack up or down.
//! - `MUST` degrade gracefully when docker, a compose implementation or the
//!   compose file is absent: warn and return `Ok(())`.
//! - `MUST` never shell out: every docker invocation goes through
//!   `Runtime::Command::Run` with an argument list.
//!
//! ## Limits
//!
//! - Does not install docker or pull images.
//! - Does not start the ConsoleViewer image; `Maintain Console --Run` owns
//!   that.

use std::path::Path;

use crate::Runtime::{
	Command::{Has, Run},
	Error::Result::Type,
};

pub mod Verb {
	//! # Container::Verb: the four stack operations

	use clap::ValueEnum;

	/// The container stack operations.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
	pub enum Enum {
		/// Bring the Jaeger telemetry stack up.
		#[value(name = "Up")]
		Up,

		/// Tear the Jaeger telemetry stack down.
		#[value(name = "Down")]
		Down,

		/// Bring the Console collector stack up.
		#[value(name = "ConsoleUp")]
		ConsoleUp,

		/// Tear the Console collector stack down.
		#[value(name = "ConsoleDown")]
		ConsoleDown,
	}
}

/// Run one container stack operation.
///
/// # Errors
///
/// Returns `Enum::Command` only when the docker child cannot be spawned; a
/// missing binary, compose implementation or file warns and succeeds.
pub fn Run_Fn(LandRoot:&Path, Operation:Verb::Enum) -> Type<()> {

	let (Compose, Action) = match Operation {
		Verb::Enum::Up => ("Container/Compose.yaml", "up"),

		Verb::Enum::Down => ("Container/Compose.yaml", "down"),

		Verb::Enum::ConsoleUp => ("Container/Console.yaml", "up"),

		Verb::Enum::ConsoleDown => ("Container/Console.yaml", "down"),
	};

	let ComposeFile = LandRoot.join(Compose);

	if !ComposeFile.is_file() {
		eprintln!(
			"[Land/Container] WARN: compose file not found at {} - skipping.",

			ComposeFile.display()
		);

		return Ok(());
	}

	if !Has::Fn("docker") {
		eprintln!(
			"[Land/Container] WARN: docker not found on PATH - skipping."
		);

		return Ok(());
	}

	let Plugin = Run::Fn("docker", &["compose", "version"], LandRoot)
		.map(|Each| Each.Code == 0)
		.unwrap_or(false);

	let Legacy = !Plugin && Has::Fn("docker-compose");

	if !Plugin && !Legacy {
		eprintln!(
			"[Land/Container] WARN: no docker compose implementation - skipping."
		);

		return Ok(());
	}

	let ComposePath = ComposeFile.display().to_string();

	let Args:Vec<&str> = match (Plugin, Action) {
		(true, "up") => vec!["compose", "-f", &ComposePath, "up", "-d"],

		(true, _) => vec!["compose", "-f", &ComposePath, "down"],

		(false, "up") => vec!["-f", &ComposePath, "up", "-d"],

		(false, _) => vec!["-f", &ComposePath, "down"],
	};

	let Program = match Plugin {
		true => "docker",

		false => "docker-compose",
	};

	let Done = Run::Fn(Program, &Args, LandRoot)?;

	if !Done.Stdout.is_empty() {
		print!("{}", Done.Stdout);
	}

	if !Done.Stderr.is_empty() {
		eprint!("{}", Done.Stderr);
	}

	if Done.Code != 0 {
		eprintln!(
			"[Land/Container] WARN: {} exited {} - continuing.",

			Program, Done.Code
		);

		return Ok(());
	}

	if Action == "up" {
		println!("\nLand telemetry stack up:");

		println!("  Jaeger UI       http://127.0.0.1:16686");

		println!("  OTLP HTTP       http://127.0.0.1:4318");

		println!("  OTLP gRPC       http://127.0.0.1:4317");
	}

	Ok(())
}
