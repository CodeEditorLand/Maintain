//! # TypeCheck: type-check TypeScript with the tsrs compiler library
//!
//! ## What this is
//!
//! One in-process runner over the vendored `tsrs` crates
//! (`Dependency/Development/Dependency/tsrs`, a Rust port of the TypeScript 7
//! compiler): it implements `tsrs_execute::tsc::System` over an in-memory
//! buffer, calls `tsrs_execute::execute::command_line` with `--noEmit`, and
//! parses the captured plain-text diagnostics into structured rows.
//!
//! ## Why it exists
//!
//! OXC parses TypeScript without types; `tsrs` is the type checker, linked as
//! a library - no `tsrs` process is spawned. Every place in Maintain that
//! reads a script (the `Parse` verb, the `TypeCheck` verb, `Eliminate`'s
//! script pass) asks this module instead of building its own compiler run.
//!
//! ## What it refuses
//!
//! - A directory without `tsconfig.json`: `-p` needs a project file.
//! - A swallowed failure: the compiler's output is carried in the report.
//! - A process: the driver runs in-process over `Capture`, which keeps the
//!   compiler's writes in a buffer rather than stdout.

use std::{
	io::Write,
	path::Path,
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};

use tsrs_execute::{
	execute,
	tsc::{ReadWriteCloser, System},
};
use tsrs_vfs::{FS, bundled, osvfs};

/// One diagnostic reported by `tsrs`.
#[derive(Debug, Clone)]
pub struct Diagnostic {
	/// The file the diagnostic points at.
	pub Path:String,

	/// One-based line.
	pub Line:usize,

	/// One-based column.
	pub Column:usize,

	/// The diagnostic code, `TS` followed by digits.
	pub Code:String,

	/// `error`, `warning` or `message`.
	pub Severity:String,

	/// The diagnostic text.
	pub Message:String,
}

/// What one check reported.
#[derive(Debug, Clone, Default)]
pub struct Report {
	/// Every diagnostic, in compiler order.
	pub Diagnostics:Vec<Diagnostic>,

	/// How many diagnostics are errors.
	pub Errors:usize,

	/// How many diagnostics are warnings.
	pub Warnings:usize,

	/// The compiler's exit status (`0` clean, `1` diagnostics present, ...).
	pub Status:i32,

	/// The raw compiler output.
	pub Output:String,
}

/// A `System` that keeps everything the compiler writes in a buffer.
struct Capture {
	Buffer:Arc<Mutex<String>>,

	FS:Arc<dyn FS>,

	Library:String,

	Cwd:String,

	Start:Instant,
}

impl System for Capture {
	fn fs(&self) -> Arc<dyn FS> { Arc::clone(&self.FS) }

	fn default_library_path(&self) -> &str { &self.Library }

	fn get_current_directory(&self) -> &str { &self.Cwd }

	fn write(&self, Text:&str) {
		match self.Buffer.lock() {
			Ok(mut Each) => Each.push_str(Text),

			Err(_) => {},
		}
	}

	fn write_error(&self, Text:&str) {
		match self.Buffer.lock() {
			Ok(mut Each) => Each.push_str(Text),

			Err(_) => {},
		}
	}

	fn flush(&self) {}

	fn write_output_is_tty(&self) -> bool { false }

	fn get_environment_variable(&self, Name:&str) -> Option<String> {
		std::env::var(Name).ok()
	}

	fn spawn(
		&self,

		Command:&[String],

		Dir:&str,

		Stderr:Option<Box<dyn Write + Send>>,
	) -> Result<ReadWriteCloser, String> {
		tsrs_contentmapper::spawn_process(Command, Dir, Stderr)
	}

	fn now(&self) -> Instant { Instant::now() }

	fn since_start(&self) -> Duration { self.Start.elapsed() }
}

/// Type-check a script file or a project directory in-process.
pub fn Fn(Path:&Path, Fast:bool, SkipLibCheck:bool) -> Result<Report, String> {
	let mut Arguments:Vec<String> = vec![
		"--noEmit".to_string(),
		"--pretty".to_string(),
		"false".to_string(),
	];

	match Fast {
		true => Arguments.push("--fast".to_string()),

		false => {},
	}

	match SkipLibCheck {
		true => Arguments.push("--skipLibCheck".to_string()),

		false => {},
	}

	match Path.is_dir() {
		true => {
			match Path.join("tsconfig.json").is_file() {
				true => {
					Arguments.push("-p".to_string());

					Arguments.push(Path.display().to_string());
				},

				false => {
					return Err(format!(
						"{}: a directory needs a tsconfig.json (-p)",
						Path.display()
					));
				},
			}
		},

		false => {
			Arguments.push("--ignoreConfig".to_string());

			Arguments.push(Path.display().to_string());
		},
	}

	let Cwd = std::env::current_dir()
		.map_err(|Cause| format!("current directory unreadable: {Cause}"))?
		.display()
		.to_string();

	let Buffer:Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));

	let Sys:&'static Capture = Box::leak(Box::new(Capture {
		Buffer:Arc::clone(&Buffer),

		FS:Arc::new(bundled::wrap_fs(osvfs::fs())),

		Library:bundled::default_lib_path(),

		Cwd,

		Start:Instant::now(),
	}));

	let Context = tsrs_core::context::Context::default();

	let Outcome = execute::command_line(&Context, Sys, Arguments);

	let Text = match Buffer.lock() {
		Ok(Each) => Each.clone(),

		Err(_) => String::new(),
	};

	let mut Report = Report {
		Output:Text.clone(),

		Status:Outcome.status as i32,

		..Report::default()
	};

	for Line in Text.lines() {
		match Parse_Line(Line) {
			Some(Each) => {
				match Each.Severity.as_str() {
					"error" => Report.Errors += 1,

					"warning" => Report.Warnings += 1,

					_ => {},
				}

				Report.Diagnostics.push(Each);
			},

			None => {},
		}
	}

	Ok(Report)
}

/// Parse one plain-text diagnostic line:
/// `file.ts(12,5): error TS2322: message`.
fn Parse_Line(Line:&str) -> Option<Diagnostic> {
	let Open = Line.rfind("): ")?;

	let Before = &Line[..Open];

	let Paren = Before.rfind('(')?;

	let Path = Before[..Paren].to_string();

	let Coordinates = &Before[Paren + 1..];

	let mut Parts = Coordinates.split(',');

	let LineNumber:usize = Parts.next()?.trim().parse().ok()?;

	let Column:usize = Parts.next()?.trim().parse().ok()?;

	let Rest = &Line[Open + 3..];

	let (Severity, Rest) = match Rest.split_once(' ') {
		Some((Each, Rest)) => (Each.to_string(), Rest),

		None => (Rest.to_string(), ""),
	};

	let (Code, Message) = match Rest.split_once(": ") {
		Some((Each, Rest)) => (Each.to_string(), Rest.to_string()),

		None => (Rest.to_string(), String::new()),
	};

	// Only a TS diagnostic carries a code; summary lines do not.
	match Code.starts_with("TS") {
		true => {
			Some(Diagnostic {
				Path,

				Line:LineNumber,

				Column,

				Code,

				Severity,

				Message,
			})
		},

		false => None,
	}
}

/// Whether a path names a script the checker reads.
pub fn Is_Script(Path:&Path) -> bool {
	match Path.extension().and_then(|Each| Each.to_str()) {
		Some("ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs") => {
			true
		},

		_ => false,
	}
}
