//! # Scenario::Fixture: isolated workspace fixtures and named port leases
//!
//! ## Contract
//!
//! - `Workspace::Create(Root, Name)` / `Workspace::Create_With(Root, Options)`:
//!   creates one isolated workspace directory under `Root` with a modified file
//!   (`src/app.js` by default) and an untracked file
//!   (`notes/untracked-note.txt` by default), matching the production-parity
//!   expected changed files; `Options` carries the fixture shape and seeded
//!   content; `Dispose` (and `Drop`) removes the directory tree.
//! - `Lease::Acquire(Name, Ports)`: refuses when any port already has a
//!   listener (through `Hosted::Platform::Process::Sweep::Listener_PIDs::Fn`),
//!   naming the holder PIDs; it never kills an unowned holder.
//! - `Lease::Record(PID, Grace)`: attaches an owned
//!   `Hosted::Platform::Process::Ownership::Lease::Struct` to the launched
//!   process and holds it in the process-wide registry under the lease name.
//! - `Lease::Release()`: drops the named lease, which terminates the owned
//!   tree; `Lease::Sweep_Stale(Port, Expected, Grace)` delegates the verified
//!   stale-owner sweep to
//!   `Hosted::Platform::Process::Sweep::Sweep_Listener::Fn`.
//! - `Extension::Snapshot` / `Extension::Stage`: copy the real extension
//!   directory into a run-scoped snapshot root and write the Rust-generated
//!   conformance test extension into that root.
//! - `MUST` delegate every process decision to `Hosted::Platform::Process`;
//!   this module keeps no kill or identity logic of its own.
//!
//! ## Limits
//!
//! - In-process ownership only: the external Node lease remains the
//!   cross-process owner for lanes launched outside Maintain.
//! - A workspace fixture creates plain files; isolated Git repositories are
//!   owned by `Fixture::Git` (`Repository::Create`), which runs Git only
//!   through `Adapter::Process::Run`.

pub mod Git;

pub mod Extension;

/// Shape of one isolated workspace fixture.
#[derive(Clone, Debug)]
pub struct Options {
	/// Fixture name recorded in reports and used as the directory name.
	pub Name: String,

	/// Relative path of the modified file.
	pub Modified_File: String,

	/// Relative path of the untracked file.
	pub Untracked_File: String,

	/// Seeded content of the modified file.
	pub Modified_Content: String,

	/// Seeded content of the untracked file.
	pub Untracked_Content: String,
}

impl Options {
	/// The default fixture shape for `Name`.
	pub fn New(Name: &str) -> Self {
		Self {
			Name: Name.to_string(),

			Modified_File: String::from("src/app.js"),

			Untracked_File: String::from("notes/untracked-note.txt"),

			Modified_Content: String::from(
				"// production-parity fixture\nexport const value = 1;\n",
			),

			Untracked_Content: String::from("untracked note\n"),
		}
	}
}

/// One isolated workspace fixture.
pub struct Workspace {
	Path: PathBuf,

	Name: String,

	Disposed: bool,
}

impl Workspace {
	/// Creates one isolated workspace under `Root`.
	pub fn Create(Root: &Path, Name: &str) -> Result<Self, String> {
		Self::Create_With(Root, &Options::New(Name))
	}

	/// Creates one isolated workspace under `Root` with the given shape.
	pub fn Create_With(Root: &Path, Options: &Options) -> Result<Self, String> {
		let Clean: Vec<char> = Options
			.Name
			.chars()
			.map(|Value| {
				if Value.is_ascii_alphanumeric() || Value == '-' || Value == '_'
				{
					Value
				} else {
					'-'
				}
			})
			.collect();

		let Directory = Root.join(Clean.iter().collect::<String>());

		if Directory.exists() {
			std::fs::remove_dir_all(&Directory).map_err(|Error| {
				format!("reset fixture {}: {Error}", Directory.display())
			})?;
		}

		let Modified = Directory.join(Safe_Relative(&Options.Modified_File)?);

		let Untracked = Directory.join(Safe_Relative(&Options.Untracked_File)?);

		if let Some(Parent) = Modified.parent() {
			std::fs::create_dir_all(Parent).map_err(|Error| {
				format!("fixture {}: {Error}", Parent.display())
			})?;
		}

		if let Some(Parent) = Untracked.parent() {
			std::fs::create_dir_all(Parent).map_err(|Error| {
				format!("fixture {}: {Error}", Parent.display())
			})?;
		}

		std::fs::write(&Modified, &Options.Modified_Content).map_err(
			|Error| format!("fixture {}: {Error}", Modified.display()),
		)?;

		std::fs::write(&Untracked, &Options.Untracked_Content).map_err(
			|Error| format!("fixture {}: {Error}", Untracked.display()),
		)?;

		Ok(Self {
			Path: Directory,
			Name: Options.Name.clone(),
			Disposed: false,
		})
	}

	/// The fixture directory.
	pub fn Path(&self) -> &Path { &self.Path }

	/// The fixture name.
	pub fn Name(&self) -> &str { &self.Name }

	/// Removes the fixture directory tree once.
	pub fn Dispose(&mut self) {
		if self.Disposed {
			return;
		}

		self.Disposed = true;

		let _ = std::fs::remove_dir_all(&self.Path);
	}
}

impl Drop for Workspace {
	fn drop(&mut self) { self.Dispose(); }
}

/// Refuses an absolute or parent-escaping fixture path.
pub fn Safe_Relative(Text: &str) -> Result<PathBuf, String> {
	let Candidate = Path::new(Text);

	if Candidate.is_absolute() {
		return Err(format!("fixture path must be relative: {Text}"));
	}

	let mut Clean = PathBuf::new();

	for Component in Candidate.components() {
		match Component {
			Component::Normal(Part) => Clean.push(Part),

			Component::CurDir => {},

			_ => {
				return Err(format!(
					"fixture path escapes the fixture root: {Text}"
				));
			},
		}
	}

	if Clean.as_os_str().is_empty() {
		return Err(format!("fixture path is empty: {Text}"));
	}

	Ok(Clean)
}

/// One named in-process port lease.
pub struct Lease {
	Name: String,

	Ports: Vec<u16>,
}

impl Lease {
	/// Checks that every port is free of listeners and returns the lease.
	pub fn Acquire(Name: &str, Ports: &[u16]) -> Result<Self, String> {
		for Port in Ports {
			let PIDs =
				Hosted::Platform::Process::Sweep::Listener_PIDs::Fn(*Port);

			if !PIDs.is_empty() {
				let Holders: Vec<String> =
					PIDs.iter().map(|PID| PID.to_string()).collect();

				return Err(format!(
					"port {Port} is already held by PID(s) {}",
					Holders.join(", ")
				));
			}
		}

		Ok(Self { Name: Name.to_string(), Ports: Ports.to_vec() })
	}

	/// The lease registry name.
	pub fn Name(&self) -> &str { &self.Name }

	/// The leased ports.
	pub fn Ports(&self) -> &[u16] { &self.Ports }

	/// Attaches an owned lease to `PID` and holds it under the lease name.
	pub fn Record(&self, PID: u32, Grace: Duration) -> Result<(), String> {
		let _ = Hosted::Platform::Process::Ownership::Registry::Hold::Fn(
			&self.Name,
			Hosted::Platform::Process::Ownership::Lease::Struct::Attach(
				PID,
				Hosted::Platform::Process::Ownership::Policy::Enum::Owned,
				Grace,
			)?,
		);

		Ok(())
	}

	/// Drops the named lease, terminating its owned tree.
	pub fn Release(&self) -> bool {
		Hosted::Platform::Process::Ownership::Registry::Release::Fn(&self.Name)
	}

	/// Terminates only listeners verified as stale owners of `Port`.
	pub fn Sweep_Stale(
		Port: u16,

		Expected: &Hosted::Platform::Process::Verify::Expected::Struct,

		Grace: Duration,
	) -> Hosted::Platform::Process::Sweep::Sweep_Report::Struct {
		Hosted::Platform::Process::Sweep::Sweep_Listener::Fn(
			Port, Expected, Grace,
		)
	}
}

impl Drop for Lease {
	fn drop(&mut self) { let _ = self.Release(); }
}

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
		"Modified_Content",
		"Untracked_Content"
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
	path::{Component, Path, PathBuf},
	time::Duration,
};
