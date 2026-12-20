//! # TypeCheck: type-check TypeScript with the tsrs compiler library
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Fast>, <SkipLibCheck>) -> Result<Report, String>`:
//!   type-checks a script file or a project directory in-process through the
//!   vendored `tsrs` crates.
//! - `Text(<Source>, <Path>, <Fast>, <SkipLibCheck>) -> Result<Report,
//!   String>`: type-checks `Source` as if it were the file at `Path`,
//!   overlaying the text in memory through `wrapvfs` with no disk write.
//! - `Is_Script(<Path>) -> bool`: whether the path has one of the eight script
//!   extensions (`ts`, `tsx`, `mts`, `cts`, `js`, `jsx`, `mjs`, `cjs`).
//! - `MUST` collect diagnostics from the compiler's structured
//!   `diagnostic_sink`, never by parsing printed output (mechanism:
//!   `Capture::diagnostic_sink`).
//! - Refuses a directory without `tsconfig.json`: `Arguments` returns `Err`
//!   (mechanism: `Result`).
//! - Refuses a process per run: the compiler runs in-process over `Capture`,
//!   which buffers writes and reports a non-TTY output (mechanism: `System`
//!   impl).
//!
//! ## Limits
//!
//! - Does not write files: both entry points pass `--noEmit`, and `Text`
//!   overlays the source in memory.
//! - Does not spawn a `tsrs` process; `Capture::spawn` delegates only to the
//!   compiler's own `spawn_process` for child programs.
//! - `Text` leaks its wrapped filesystem with `Box::leak` for the process
//!   lifetime.
//! - Does not print the compiler's output; it returns it in `Report::Output`.

use std::{
	io::Write,
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};

use tsrs_ast::Diagnostic as Tsrs_Diagnostic;

use tsrs_core::P;

use tsrs_diagnostics::Category;

use tsrs_execute::{
	execute,
	tsc::{ReadWriteCloser, System},
};

use tsrs_vfs::{FS, bundled, osvfs, wrapvfs};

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

	/// `error`, `warning`, `suggestion` or `message`.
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

	/// The compiler's exit status as an `i32`.
	pub Status:i32,

	/// The compiler's text output (warnings, notes; the sink owns
	/// diagnostics).
	pub Output:String,
}

/// A `System` that keeps everything the compiler writes in a buffer and
/// receives every diagnostic through the compiler's structured sink.
struct Capture {

	/// The accumulated writes from `write` and `write_error`.
	Buffer:Arc<Mutex<String>>,

	/// The diagnostics collected by the sink, in arrival order.
	Diagnostics:Arc<Mutex<Vec<Diagnostic>>>,

	/// The structured sink handed to the compiler.
	Sink:Box<dyn Fn(P<Tsrs_Diagnostic>) + Sync>,

	/// The virtual filesystem the compiler reads through.
	FS:Arc<dyn FS>,

	/// The bundled default library path reported to the compiler.
	Library:String,

	/// The working directory reported to the compiler.
	Cwd:String,

	/// When this capture system was created, for `since_start`.
	Start:Instant,
}

impl Capture {

	/// Build the capture system for one compiler run in `Cwd` over `FS`.
	fn New(Cwd:String, FS:Arc<dyn FS>) -> Self {
		let Diagnostics:Arc<Mutex<Vec<Diagnostic>>> =
			Arc::new(Mutex::new(Vec::new()));

		let Collected = Arc::clone(&Diagnostics);

		Self {
			Buffer:Arc::new(Mutex::new(String::new())),

			Cwd,

			Diagnostics,

			FS,

			Library:bundled::default_lib_path(),

			Sink:Box::new(move |Each:P<Tsrs_Diagnostic>| {
				match Collected.lock() {
					Ok(mut List) => List.push(Convert(&Each)),

					Err(_) => {},
				}
			}),

			Start:Instant::now(),
		}
	}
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

	fn diagnostic_sink(&self) -> Option<&(dyn Fn(P<Tsrs_Diagnostic>) + Sync)> {
		Some(&*self.Sink)
	}
}

/// Turn one structured compiler diagnostic into a report row.
fn Convert(Each:&Tsrs_Diagnostic) -> Diagnostic {

	let Severity = match Each.category() {
		Category::Error => "error",

		Category::Warning => "warning",

		Category::Suggestion => "suggestion",

		Category::Message => "message",
	};

	let (Path, Line, Column) = match Each.file() {
		Some(File) => {
			let Limit = u32::try_from(File.text().len()).unwrap_or(u32::MAX);

			let Position = Each.pos().unwrap_or(0).min(Limit);

			let (Line, Character) =
				tsrs_scanner::get_ecma_line_and_utf16_character_of_position(
					&*File, Position,
				);

			(File.file_name().to_string(), Line + 1, Character as usize + 1)
		},

		None => (String::new(), 0, 0),
	};

	Diagnostic {
		Code:format!("TS{}", Each.code()),

		Column,

		Line,

		Message:Each.localize(),

		Path,

		Severity:Severity.to_string(),
	}
}

/// Type-check a script file or a project directory in-process.
///
/// # Errors
///
/// Returns `Err` when the current directory cannot be read, or when `Path` is
/// a directory without `tsconfig.json`.
pub fn Fn(Path:&Path, Fast:bool, SkipLibCheck:bool) -> Result<Report, String> {

	let Arguments = Arguments(Path, Fast, SkipLibCheck)?;

	let Cwd = Current()?;

	let FS:Arc<dyn FS> = Arc::new(bundled::wrap_fs(osvfs::fs()));

	Ok(Execute(Arguments, Cwd, FS))
}

/// Type-check a script text as if it were the file at `Path`, in memory: the
/// text is overlaid on the filesystem through `wrapvfs`, so no file is
/// written. Used by `Eliminate` to validate each rewrite as it happens.
///
/// # Errors
///
/// Returns `Err` when the current directory cannot be read.
pub fn Text(
	Source:&str,

	Path:&Path,

	Fast:bool,

	SkipLibCheck:bool,
) -> Result<Report, String> {

	let Cwd = Current()?;

	let Absolute = match Path.is_absolute() {
		true => Path.to_path_buf(),

		false => PathBuf::from(&Cwd).join(Path),
	};

	let Overlay = Normalise(&Absolute.display().to_string());

	let Canonical = std::fs::canonicalize(&Absolute)
		.map(|Each| Normalise(&Each.display().to_string()))
		.unwrap_or_default();

	let Inner:&'static dyn FS =
		Box::leak(Box::new(bundled::wrap_fs(osvfs::fs())));

	let Replacement = Source.to_string();

	let OverlayKey = Overlay.clone();

	let CanonicalKey = Canonical.clone();

	let Wrapped = wrapvfs::wrap(
		Inner,

		wrapvfs::Replacements {
			read_file:Some(Box::new(move |Name:&str| {
				let Clean = Normalise(Name);

				let Matches = Clean == OverlayKey
					|| (!CanonicalKey.is_empty() && Clean == CanonicalKey);

				match Matches {
					true => Some(Replacement.clone()),

					false => Inner.read_file(Name),
				}
			})),

			..Default::default()
		},
	);

	let mut Arguments = vec![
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

	Arguments.push("--ignoreConfig".to_string());

	Arguments.push(Overlay);

	Ok(Execute(Arguments, Cwd, Arc::new(Wrapped)))
}

/// The compiler arguments for `Path`.
fn Arguments(
	Path:&Path,

	Fast:bool,

	SkipLibCheck:bool,
) -> Result<Vec<String>, String> {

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

	Ok(Arguments)
}

/// The working directory as a string.
fn Current() -> Result<String, String> {

	Ok(std::env::current_dir()
		.map_err(|Cause| format!("current directory unreadable: {Cause}"))?
		.display()
		.to_string())
}

/// Run the compiler once over `Arguments` and collect its report.
fn Execute(Arguments:Vec<String>, Cwd:String, FS:Arc<dyn FS>) -> Report {

	let Sys:&'static Capture = Box::leak(Box::new(Capture::New(Cwd, FS)));

	let Context = tsrs_core::context::Context::default();

	let Outcome = execute::command_line(&Context, Sys, Arguments);

	let Diagnostics = match Sys.Diagnostics.lock() {
		Ok(Each) => Each.clone(),

		Err(_) => Vec::new(),
	};

	let Output = match Sys.Buffer.lock() {
		Ok(Each) => Each.clone(),

		Err(_) => String::new(),
	};

	let mut Report = Report {
		Diagnostics,

		Output,

		Status:Outcome.status as i32,

		..Report::default()
	};

	for Each in &Report.Diagnostics {
		match Each.Severity.as_str() {
			"error" => Report.Errors += 1,

			"warning" => Report.Warnings += 1,

			_ => {},
		}
	}

	Report
}

/// Normalise a path the way the compiler's VFS keys it: forward slashes and
/// no leading `./`.
fn Normalise(Path:&str) -> String {

	let Forward = Path.replace('\\', "/");

	let mut Out = Forward;

	while Out.starts_with("./") {
		Out = Out[2..].to_string();
	}

	Out
}

/// Whether a path names a script the checker reads.
pub fn Is_Script(Path:&Path) -> bool {

	matches!(
		Eliminate::Language::Of(Path),

		Some(
			Eliminate::Language::Enum::TS
				| Eliminate::Language::Enum::TSX
				| Eliminate::Language::Enum::JS
				| Eliminate::Language::Enum::JSX
		)
	)
}

/// Error codes and their counts for one script text, or `None` when the
/// checker cannot run. The one validator both `CLI::Eliminate::Process::File`
/// and `Codegen::Eliminated` hand to the `Eliminate` library.
pub fn Counts(
	Source:&str,

	Path:&Path,
) -> Option<bbtree::unsync::BBTreeMap<String, usize>> {

	match Text(Source, Path, false, true) {
		Ok(Report) => {
			let mut Counts = bbtree::unsync::BBTreeMap::new();

			for Each in &Report.Diagnostics {
				match Each.Severity.as_str() {
					"error" => {
						*Counts.entry(Each.Code.clone()).or_insert(0usize) += 1;
					},

					_ => {},
				}
			}

			Some(Counts)
		},

		Err(_) => None,
	}
}
