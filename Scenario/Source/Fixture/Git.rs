//! # Scenario::Fixture::Git: isolated Git repository fixtures
//!
//! ## Contract
//!
//! - `Options`: the fixture shape: unique `Name`, `Modified_File`,
//!   `Untracked_File`, optional `Staged_File`, `Baseline_Commit`, `Git_Program`
//!   and the optional baseline/modified/untracked/staged file contents.
//! - `Repository::Create(Root, Options)`: allocates one unique directory under
//!   `Root` (`<name>-<pid>-<nanoseconds>-<counter>`), runs `git init`, commits
//!   the baseline files when `Baseline_Commit` is set, modifies the tracked
//!   file, adds the untracked file and optionally stages `Staged_File`.
//! - `Repository::Observe()`: runs read-only Git commands and returns raw
//!   ground truth `{ name, workspaceRoot, headOid, porcelain, porcelainLines,
//!   cachedPaths, unstagedPaths, untrackedPaths, worktreeExists }`.
//! - `Repository::Stage(Paths)` / `Repository::Unstage(Paths)`: run `git add --
//!   <paths>` and `git reset -q HEAD -- <paths>` with every path passed as one
//!   verbatim argument after `--` (never through a shell).
//! - `Repository::Dispose()` and `Drop`: remove the whole fixture directory.
//! - `MUST` execute Git only through `Adapter::Process::Run`
//!   (`Hosted::Process`), with isolated author identity, disabled hooks and a
//!   null global/system Git configuration; no fixture touches the Land tree or
//!   the user's Git configuration.
//!
//! ## Limits
//!
//! - One fixture per unique directory; the repository is never reused across
//!   runs or steps, so concurrent scenarios cannot share an index.
//! - No branch, merge, remote or network operation is performed.

/// Shape of one isolated Git repository fixture.
#[derive(Clone, Debug)]
pub struct Options {
	/// Fixture name recorded in observations and used as the directory prefix.
	pub Name: String,

	/// Tracked file that is committed in the baseline and then modified.
	pub Modified_File: String,

	/// Untracked file created after the baseline commit.
	pub Untracked_File: String,

	/// Optional tracked file committed in the baseline and then modified and
	/// staged.
	pub Staged_File: Option<String>,

	/// Whether to create the baseline commit before modifying files.
	pub Baseline_Commit: bool,

	/// Git executable name or absolute path.
	pub Git_Program: String,

	/// Baseline content of the tracked file(s).
	pub Baseline_Content: String,

	/// Modified worktree content of `Modified_File`.
	pub Modified_Content: String,

	/// Content of `Untracked_File`.
	pub Untracked_Content: String,

	/// Modified content of `Staged_File` when set.
	pub Staged_Content: Option<String>,
}

impl Options {
	/// The default fixture shape for `Name`.
	pub fn New(Name: &str) -> Self {
		Self {
			Name: Name.to_string(),

			Modified_File: String::from("src/app.js"),

			Untracked_File: String::from("notes/untracked-note.txt"),

			Staged_File: None,

			Baseline_Commit: true,

			Git_Program: String::from("git"),

			Baseline_Content: String::from(
				"// scenario fixture baseline\nexport const value = 1;\n",
			),

			Modified_Content: String::from(
				"// scenario fixture modified\nexport const value = 2;\n",
			),

			Untracked_Content: String::from("untracked note\n"),

			Staged_Content: None,
		}
	}
}

/// One isolated Git repository fixture.
pub struct Repository {
	Path: PathBuf,

	Name: String,

	Program: String,

	Baseline_Commit: bool,

	Disposed: bool,
}

impl Repository {
	/// Creates one unique repository fixture under `Root`.
	pub fn Create(Root: &Path, Options: &Options) -> Result<Self, String> {
		let Directory = Unique_Directory(Root, &Options.Name);

		std::fs::create_dir_all(&Directory).map_err(|Error| {
			format!("git fixture {}: {Error}", Directory.display())
		})?;

		let mut Repository = Self {
			Path: Directory,

			Name: Options.Name.clone(),

			Program: Options.Git_Program.clone(),

			Baseline_Commit: Options.Baseline_Commit,

			Disposed: false,
		};

		if let Err(Error) = Repository.Initialize(Options) {
			Repository.Dispose();

			return Err(Error);
		}

		Ok(Repository)
	}

	/// The unique fixture directory.
	pub fn Path(&self) -> &Path { &self.Path }

	/// The fixture name.
	pub fn Name(&self) -> &str { &self.Name }

	/// Creates the baseline commit and the modified/untracked/staged files.
	fn Initialize(&self, Options: &Options) -> Result<(), String> {
		self.Git(&["init", "-q"])?;

		Write_File(
			&self.Path,
			&Options.Modified_File,
			&Options.Baseline_Content,
		)?;

		if let Some(Staged) = &Options.Staged_File {
			Write_File(
				&self.Path,
				Staged,
				Options
					.Staged_Content
					.as_deref()
					.unwrap_or(&Options.Baseline_Content),
			)?;
		}

		if Options.Baseline_Commit {
			let Modified_Text = Safe_Relative(&Options.Modified_File)?
				.to_string_lossy()
				.into_owned();

			let Staged_Text = match &Options.Staged_File {
				Some(Text) => {
					Some(Safe_Relative(Text)?.to_string_lossy().into_owned())
				},

				None => None,
			};

			let mut Add_Arguments: Vec<&str> =
				vec!["add", "--", Modified_Text.as_str()];

			if let Some(Staged_Text) = &Staged_Text {
				Add_Arguments.push(Staged_Text.as_str());
			}

			self.Git(&Add_Arguments)?;

			self.Git(&["commit", "-q", "--no-verify", "-m", "baseline"])?;
		}

		Write_File(
			&self.Path,
			&Options.Modified_File,
			&Options.Modified_Content,
		)?;

		Write_File(
			&self.Path,
			&Options.Untracked_File,
			&Options.Untracked_Content,
		)?;

		if let Some(Staged) = &Options.Staged_File {
			Write_File(
				&self.Path,
				Staged,
				Options
					.Staged_Content
					.as_deref()
					.unwrap_or(&Options.Modified_Content),
			)?;

			self.Git(&[
				"add",
				"--",
				Safe_Relative(Staged)?.to_string_lossy().into_owned().as_str(),
			])?;
		}

		Ok(())
	}

	/// Stages the given relative paths.
	pub fn Stage(&self, Paths: &[String]) -> Result<(), String> {
		if Paths.is_empty() {
			return Err(String::from("git-stage needs at least one path"));
		}

		let mut Arguments: Vec<&str> = vec!["add", "--"];

		for Path_Text in Paths {
			Arguments.push(Path_Text.as_str());
		}

		self.Git(&Arguments).map(|_| ())
	}

	/// Unstages the given relative paths back to the baseline `HEAD`.
	pub fn Unstage(&self, Paths: &[String]) -> Result<(), String> {
		if Paths.is_empty() {
			return Err(String::from("git-unstage needs at least one path"));
		}

		let mut Arguments: Vec<&str> = if self.Baseline_Commit {
			vec!["reset", "-q", "HEAD", "--"]
		} else {
			vec!["rm", "--cached", "-q", "--"]
		};

		for Path_Text in Paths {
			Arguments.push(Path_Text.as_str());
		}

		self.Git(&Arguments).map(|_| ())
	}

	/// Reads raw Git ground truth for the fixture.
	pub fn Observe(&self) -> Result<Value, String> {
		let Status = self.Git(&[
			"status",
			"--porcelain=v1",
			"-z",
			"--untracked-files=all",
		])?;

		let Raw_Entries = Split_Nul(&Status.Stdout);

		let mut Porcelain: Vec<Value> = Vec::new();

		let mut Porcelain_Lines: Vec<String> = Vec::new();

		let mut Index = 0usize;

		while Index < Raw_Entries.len() {
			let Entry = &Raw_Entries[Index];

			Index += 1;

			if Entry.len() < 4 {
				continue;
			}

			let Bytes = Entry.as_bytes();

			let Index_Status = (Bytes[0] as char).to_string();

			let Worktree_Status = (Bytes[1] as char).to_string();

			let Path_Text = Entry[3..].to_string();

			let mut Original_Path: Option<String> = None;

			if Index_Status == "R"
				|| Index_Status == "C"
				|| Worktree_Status == "R"
				|| Worktree_Status == "C"
			{
				if Index < Raw_Entries.len() {
					Original_Path = Some(Raw_Entries[Index].clone());

					Index += 1;
				}
			}

			Porcelain_Lines
				.push(format!("{Index_Status}{Worktree_Status} {Path_Text}"));

			let mut Entry_Map = serde_json::Map::new();

			Entry_Map
				.insert(String::from("path"), Value::String(Path_Text.clone()));

			Entry_Map.insert(
				String::from("indexStatus"),
				Value::String(Index_Status),
			);

			Entry_Map.insert(
				String::from("worktreeStatus"),
				Value::String(Worktree_Status),
			);

			if let Some(Original) = Original_Path {
				Entry_Map.insert(
					String::from("originalPath"),
					Value::String(Original),
				);
			}

			Porcelain.push(Value::Object(Entry_Map));
		}

		let Head = match self.Git(&["rev-parse", "HEAD"]) {
			Ok(Completed) => Value::String(Completed.Stdout.trim().to_string()),

			Err(_) => Value::Null,
		};

		let Cached = Split_Nul(
			&self.Git(&["diff", "--cached", "--name-only", "-z"])?.Stdout,
		);

		let Unstaged =
			Split_Nul(&self.Git(&["diff", "--name-only", "-z"])?.Stdout);

		let Untracked = Split_Nul(
			&self
				.Git(&["ls-files", "--others", "--exclude-standard", "-z"])?
				.Stdout,
		);

		let mut Worktree_Exists = serde_json::Map::new();

		for Entry in &Porcelain {
			if let Some(Path_Text) = Entry.get("path").and_then(Value::as_str) {
				Worktree_Exists.insert(
					Path_Text.to_string(),
					Value::Bool(self.Path.join(Path_Text).exists()),
				);
			}
		}

		Ok(json!({
			"cachedPaths": Cached,
			"headOid": Head,
			"name": self.Name,
			"porcelain": Porcelain,
			"porcelainLines": Porcelain_Lines,
			"unstagedPaths": Unstaged,
			"untrackedPaths": Untracked,
			"workspaceRoot": self.Path.display().to_string(),
			"worktreeExists": Worktree_Exists,
		}))
	}

	/// Removes the fixture directory tree once.
	pub fn Dispose(&mut self) {
		if self.Disposed {
			return;
		}

		self.Disposed = true;

		let _ = std::fs::remove_dir_all(&self.Path);
	}

	/// Runs one isolated Git command with verbatim arguments.
	fn Git(&self, Arguments: &[&str]) -> Result<Completed, String> {
		let mut Full: Vec<String> = vec![
			String::from("-c"),
			String::from("user.name=Land Scenario Fixture"),
			String::from("-c"),
			String::from("user.email=land-scenario@example.invalid"),
			String::from("-c"),
			String::from("commit.gpgsign=false"),
			String::from("-c"),
			String::from("core.autocrlf=false"),
			String::from("-c"),
			String::from("core.safecrlf=false"),
		];

		for Argument in Arguments {
			Full.push((*Argument).to_string());
		}

		let Null_Device = if cfg!(windows) { "NUL" } else { "/dev/null" };

		let Environment = vec![
			(String::from("GIT_CONFIG_NOSYSTEM"), String::from("1")),
			(String::from("GIT_CONFIG_GLOBAL"), String::from(Null_Device)),
			(String::from("GIT_TERMINAL_PROMPT"), String::from("0")),
			(
				String::from("GIT_AUTHOR_NAME"),
				String::from("Land Scenario Fixture"),
			),
			(
				String::from("GIT_AUTHOR_EMAIL"),
				String::from("land-scenario@example.invalid"),
			),
			(
				String::from("GIT_COMMITTER_NAME"),
				String::from("Land Scenario Fixture"),
			),
			(
				String::from("GIT_COMMITTER_EMAIL"),
				String::from("land-scenario@example.invalid"),
			),
		];

		let Completed = Adapter::Process::Run(
			Path::new(&self.Program),
			&Full,
			Some(&self.Path),
			&Environment,
			Some(Duration::from_secs(30)),
		)
		.map_err(|Error| format!("git {}: {Error}", Arguments.join(" ")))?;

		if !Completed.Success {
			return Err(format!(
				"git {} failed (exit {:?}): {}",
				Arguments.join(" "),
				Completed.Exit_Code,
				Completed.Stderr.trim()
			));
		}

		Ok(Completed)
	}
}

impl Drop for Repository {
	fn drop(&mut self) { self.Dispose(); }
}

/// Sanitizes and uniquely names one fixture directory.
fn Unique_Directory(Root: &Path, Name: &str) -> PathBuf {
	let Clean: String = Name
		.chars()
		.map(|Value| {
			if Value.is_ascii_alphanumeric() || Value == '-' || Value == '_' {
				Value
			} else {
				'-'
			}
		})
		.collect();

	let Stamp = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Elapsed| Elapsed.as_nanos())
		.unwrap_or(0);

	let Counter = NEXT_FIXTURE.fetch_add(1, Ordering::SeqCst);

	Root.join(format!("{Clean}-{}-{Stamp}-{Counter}", std::process::id()))
}

/// Writes one file relative to the fixture root, creating parents.
fn Write_File(
	Root: &Path,

	Relative: &str,

	Content: &str,
) -> Result<(), String> {
	let Target = Root.join(Safe_Relative(Relative)?);

	if let Some(Parent) = Target.parent() {
		std::fs::create_dir_all(Parent).map_err(|Error| {
			format!("fixture {}: {Error}", Parent.display())
		})?;
	}

	std::fs::write(&Target, Content)
		.map_err(|Error| format!("fixture {}: {Error}", Target.display()))
}

/// Splits NUL-terminated Git output into non-empty entries.
fn Split_Nul(Text: &str) -> Vec<String> {
	Text.split('\0')
		.filter(|Item| !Item.is_empty())
		.map(str::to_string)
		.collect()
}

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

/// Validates one Options row: Name is required.
pub fn Validate_Options(Body: &Options) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("ScenarioOptions: Name is required"));
	}

	Ok(())
}

// Canonical ScenarioOptions Container kind (`Body = Options`).
Carrier::Define_Container_Kind!(
	OptionsKind,
	"ScenarioOptions",
	Options,
	Columns = [
		"Name",
		"Modified_File",
		"Untracked_File",
		"Staged_File",
		"Baseline_Commit",
		"Git_Program",
		"Baseline_Content",
		"Modified_Content",
		"Untracked_Content",
		"Staged_Content"
	],
	Validate = Validate_Options
);

/// Canonical Container row for one Options.
pub type OptionsContainer = Carrier::Row<OptionsKind>;

impl Options {
	/// Wraps this Options row as one canonical Container row.
	pub fn As_Container(&self) -> OptionsContainer {
		OptionsContainer::From_Body(
			format!("ScenarioOptions:{}", self.Name),
			self.clone(),
		)
	}
}

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
	time::Duration,
};

use serde_json::{Value, json};

use super::{
	super::{Adapter, Adapter::Process::Completed},
	Safe_Relative,
};
