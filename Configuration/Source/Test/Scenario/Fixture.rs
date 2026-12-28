//! # Test::Scenario::Fixture: isolated workspace fixtures and named port leases
//!
//! ## Contract
//!
//! - `Workspace::Create(Root, Name)`: creates one isolated workspace directory
//!   under `Root` with a modified file (`src/app.js`) and an untracked file
//!   (`notes/untracked-note.txt`), matching the production-parity expected
//!   changed files; `Dispose` (and `Drop`) removes the directory tree.
//! - `Lease::Acquire(Name, Ports)`: refuses when any port already has a
//!   listener (through `Hosted::Platform::Process::Listener_PIDs`), naming the
//!   holder PIDs; it never kills an unowned holder.
//! - `Lease::Record(PID, Grace)`: attaches an owned
//!   `Hosted::Platform::Process::Lease` to the launched process and holds it in
//!   the process-wide registry under the lease name.
//! - `Lease::Release()`: drops the named lease, which terminates the owned
//!   tree; `Lease::Sweep_Stale(Port, Expected, Grace)` delegates the verified
//!   stale-owner sweep to `Hosted::Platform::Process::Sweep_Listener`.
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

/// One isolated workspace fixture.
pub struct Workspace {

	Path:PathBuf,

	Name:String,

	Disposed:bool,
}

impl Workspace {

	/// Creates one isolated workspace under `Root`.
	pub fn Create(Root:&Path, Name:&str) -> Result<Self, String> {
		let Clean:Vec<char> = Name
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

		let Modified = Directory.join("src").join("app.js");

		let Untracked = Directory.join("notes").join("untracked-note.txt");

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

		std::fs::write(
			&Modified,

			"// production-parity fixture\nexport const value = 1;\n",
		)
		.map_err(|Error| format!("fixture {}: {Error}", Modified.display()))?;

		std::fs::write(&Untracked, "untracked note\n").map_err(|Error| {
			format!("fixture {}: {Error}", Untracked.display())
		})?;

		Ok(Self { Path:Directory, Name:Name.to_string(), Disposed:false })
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

/// One named in-process port lease.
pub struct Lease {

	Name:String,

	Ports:Vec<u16>,
}

impl Lease {

	/// Checks that every port is free of listeners and returns the lease.
	pub fn Acquire(Name:&str, Ports:&[u16]) -> Result<Self, String> {
		for Port in Ports {
			let PIDs = Hosted::Platform::Process::Listener_PIDs(*Port);

			if !PIDs.is_empty() {
				let Holders:Vec<String> =
					PIDs.iter().map(|PID| PID.to_string()).collect();

				return Err(format!(
					"port {Port} is already held by PID(s) {}",

					Holders.join(", ")
				));
			}
		}

		Ok(Self { Name:Name.to_string(), Ports:Ports.to_vec() })
	}

	/// The lease registry name.
	pub fn Name(&self) -> &str { &self.Name }

	/// The leased ports.
	pub fn Ports(&self) -> &[u16] { &self.Ports }

	/// Attaches an owned lease to `PID` and holds it under the lease name.
	pub fn Record(&self, PID:u32, Grace:Duration) -> Result<(), String> {
		let Lease = Hosted::Platform::Process::Lease::Attach(
			PID,

			Hosted::Platform::Process::Policy::Owned,

			Grace,
		)?;

		let _ = Hosted::Platform::Process::Registry::Hold(&self.Name, Lease);

		Ok(())
	}

	/// Drops the named lease, terminating its owned tree.
	pub fn Release(&self) -> bool {
		Hosted::Platform::Process::Registry::Release(&self.Name)
	}

	/// Terminates only listeners verified as stale owners of `Port`.
	pub fn Sweep_Stale(
		Port:u16,

		Expected:&Hosted::Platform::Process::Expected,

		Grace:Duration,
	) -> Hosted::Platform::Process::Sweep_Report {
		Hosted::Platform::Process::Sweep_Listener(Port, Expected, Grace)
	}
}

impl Drop for Lease {

	fn drop(&mut self) { let _ = self.Release(); }
}

use std::{
	path::{Path, PathBuf},
	time::Duration,
};
