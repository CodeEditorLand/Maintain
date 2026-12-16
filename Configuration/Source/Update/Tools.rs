//! # Update::Tools: probe the inventory and install what is absent
//!
//! ## What this is
//!
//! The `Tools` operation: read both inventory files, probe every entry,
//! install what was asked for, and report what is missing.
//!
//! ## Why it exists
//!
//! The update pass cannot run on a machine that lacks `ncu`, `cargo-edit` or
//! a package manager, and the failure it produces without them is a command
//! that exits non-zero for a reason nobody reads. So the pass starts by
//! asking: every entry of the inventory is probed through the one seam that
//! runs programs, reported as present or missing, and installed only when the
//! caller asked for it and only at the version the inventory names.
//!
//! The inventory is data, so this module is the only reader of the two files
//! under `Require/`. Nothing here carries a tool name, a version or an
//! installer of its own.
//!
//! ## What it refuses
//!
//! - A second spawn site: every probe and every installer goes through
//!   `Runtime::Command`.
//! - A silent pass: an absent entry is printed as missing with the command that
//!   fixes it, and the verb exits non-zero.
//! - A blind install: an entry that is already present is never touched, so
//!   re-running the verb is safe.
//! - An install the caller did not ask for: without `--Install` nothing is run,
//!   whatever is missing.
//!
//! Implementation detail: `Load`, `Inspect`, `Read`, `Empty`, `Install`,
//! `Launch`, `Probe`, `Head`, `Preset`, `Platform` and `Word` are used by
//! `Fn` alone. `Load` reads the two files, `Inspect` asks the seam about
//! every entry, and the rest are the four questions one install asks.

use std::{collections::BTreeMap, path::Path};

use crate::{
	Runtime::{
		Command,
		Error::{Enum, Result::Type},
		Pool,
	},
	Update::Require::{Kind, Package, Status, Struct},
};

/// The `Tools` operation: install what was asked for, then report.
pub fn Fn(LandRoot:&Path, Provision:bool, DryRun:bool) -> Type<()> {
	let Require = Load(LandRoot)?;

	if Provision {
		for Each in &Require.Packages {
			let Present = Install(Each, LandRoot, DryRun)?;

			println!("\t{}\t{}@{}", Word(Present), Each.Name, Each.Version);
		}
	}

	let Found = Inspect(&Require)?;

	let mut Missing = 0;

	for Each in &Found {
		if !Each.Present {
			Missing += 1;
		}

		println!(
			"\t{}\t{}\t{}\t{}",
			Word(Each.Present),
			Each.Name,
			Each.Version,
			Each.Why
		);

		if !Each.Present && !Each.Install.is_empty() {
			println!("\t\tinstall: {}", Each.Install);
		}
	}

	match Missing {
		0 => Ok(()),

		Count => Err(Enum::Refused(format!("{} tool(s) missing", Count))),
	}
}

/// Read both inventory files under `Require/` into one requirement.
fn Load(LandRoot:&Path) -> Type<Struct> {
	let Base = LandRoot.join("Require");

	let Binaries = Read(&Base.join("Binaries.json"))?;

	let Packages = Read(&Base.join("Packages.json"))?;

	Ok(Struct { Binaries:Binaries.Binaries, Packages:Packages.Packages })
}

/// Probe every entry of one requirement, in inventory order.
fn Inspect(Require:&Struct) -> Type<Vec<Status::Struct>> {
	let mut Probes:Vec<(
		String,
		Vec<String>,
		String,
		std::collections::BTreeMap<String, String>,
	)> = Vec::new();

	for Each in &Require.Binaries {
		Probes.push((
			Each.Name.clone(),
			Each.Probe.clone(),
			Each.Why.clone(),
			Each.Installers.clone(),
		));
	}

	for Each in &Require.Packages {
		Probes.push((
			format!("{}@{}", Each.Name, Each.Version),
			Each.Probe.clone(),
			Each.Why.clone(),
			Each.Installers.clone(),
		));
	}

	Pool::Fn(&Probes, |(Name, Args, Why, Installers)| {
		Ok(Probe(Name, Args, Why, Installers))
	})
}

/// Read one inventory file, or an empty inventory when it is absent.
fn Read(At:&Path) -> Type<Struct> {
	let Text = match std::fs::read_to_string(At) {
		Ok(Text) => Text,

		Err(Cause) => {
			match Cause.kind() {
				std::io::ErrorKind::NotFound => return Ok(Empty()),

				_ => return Err(Enum::IO(Cause)),
			}
		},
	};

	serde_json::from_str(&Text)
		.map_err(|Cause| Enum::Manifest(format!("{}: {}", At.display(), Cause)))
}

/// An inventory with nothing in it.
fn Empty() -> Struct { Struct { Binaries:Vec::new(), Packages:Vec::new() } }

/// Install one package if it is missing, and report whether it is present.
fn Install(
	Package:&Package::Struct,

	LandRoot:&Path,

	DryRun:bool,
) -> Type<bool> {
	let Program = Head(&Package.Probe);

	if Command::Has::Fn(Program) {
		return Ok(true);
	}

	let Line = Preset(&Package.Installers);

	if !Line.is_empty() {
		return Launch("/bin/sh", &["-c", Line], LandRoot, Program, DryRun);
	}

	match Package.Kind {
		Kind::Enum::NPMGlobal => {
			let Spec = format!("{}@{}", Package.Name, Package.Version);

			Launch(
				"pnpm",
				&["add", "-g", Spec.as_str()],
				LandRoot,
				Program,
				DryRun,
			)
		},

		Kind::Enum::Cargo => {
			Launch(
				"cargo",
				&[
					"install",
					"--locked",
					Package.Name.as_str(),
					"--version",
					Package.Version.as_str(),
				],
				LandRoot,
				Program,
				DryRun,
			)
		},

		Kind::Enum::System => Ok(false),
	}
}

/// Run one installer through the seam, or print it under `--DryRun`.
fn Launch(
	Program:&str,

	Args:&[&str],

	Cwd:&Path,

	Probe:&str,

	DryRun:bool,
) -> Type<bool> {
	println!("\t$ {} {}", Program, Args.join(" "));

	if DryRun {
		return Ok(Command::Has::Fn(Probe));
	}

	let Done = Command::Run::Fn(Program, Args, Cwd)?;

	if Done.Code != 0 {
		println!("{}", Done.Stderr.trim());
	}

	Ok(Command::Has::Fn(Probe))
}

/// One entry's presence, version and installer, asked of the seam.
fn Probe(
	Name:&str,

	Args:&[String],

	Why:&str,

	Installers:&BTreeMap<String, String>,
) -> Status::Struct {
	let Program = Head(Args);

	let Rest:Vec<&str> =
		Args.iter().skip(1).map(|Each| Each.as_str()).collect();

	let Present = Command::Has::Fn(Program);

	let Version = match Present {
		true => Command::Version::Fn(Program, &Rest),

		false => String::new(),
	};

	Status::Struct {
		Name:Name.to_string(),

		Version,

		Present,

		Why:Why.to_string(),

		Install:Preset(Installers).to_string(),
	}
}

/// The program a probe names, or an empty string when it names none.
fn Head(Args:&[String]) -> &str {
	match Args.first() {
		Some(First) => First.as_str(),

		None => "",
	}
}

/// The installer this platform uses for one entry, or an empty string.
fn Preset(Installers:&BTreeMap<String, String>) -> &str {
	match Installers.get(Platform()) {
		Some(Found) => Found.as_str(),

		None => "",
	}
}

/// The word the inventory files use for this platform.
fn Platform() -> &'static str { std::env::consts::OS }

/// The word the report prints for one finding.
fn Word(Present:bool) -> &'static str {
	match Present {
		true => "ok",

		false => "missing",
	}
}
