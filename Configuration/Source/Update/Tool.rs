//! # Update::Tool: probe the inventory and install what is absent
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Provision, DryRun) -> Type<()>`: load both inventory files,
//!   optionally install every package, probe every entry, print one line per
//!   finding, and fail when any entry is absent.
//! - `MUST` read `<LandRoot>/Require/Binaries.json` and
//!   `<LandRoot>/Require/Packages.json`; a missing file is an empty inventory
//!   and malformed JSON is `Enum::Manifest` (mechanism: `Read` matches
//!   `ErrorKind::NotFound` and maps `serde_json` errors).
//! - `MUST` probe and install only through `Runtime::Command` and
//!   `Runtime::Pool` (mechanism: `Command::Has`, `Command::Version`,
//!   `Command::Run` and `Pool::Fn` are the only process seams used).
//! - `MUST NOT` install an entry that is already present (mechanism: `Install`
//!   returns early on `Command::Has::Fn`).
//! - `MUST NOT` install anything without `Provision` (mechanism: the `if
//!   Provision` guard around the install loop).
//! - Refuses missing tools as `Enum::Refused("<Count> tool(s) missing")`
//!   (mechanism: `match Missing` with a non-zero arm).
//!
//! ## Limits
//!
//! - Carries no tool name, version or installer of its own; the inventory files
//!   are the only source.
//! - Cannot install a `Kind::Enum::System` package; `Install` returns
//!   `Ok(false)` for it.
//! - Under `DryRun` it prints the install command and reports current presence
//!   without running the installer.
//!
//! Implementation detail: `Load`, `Inspect`, `Read`, `Empty`, `Install`,
//! `Launch`, `Probe`, `Head`, `Preset`, `Platform` and `Word` are used by
//! `Fn` alone. `Load` reads the two files, `Inspect` asks the seam about
//! every entry, and the rest are the four questions one install asks.

use std::path::Path;

use bbtree::unsync::BBTreeMap;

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
			println!(
				"\t{}\t{}@{}",

				Word(Install(Each, LandRoot, DryRun)?),

				Each.Name,

				Each.Version
			);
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

		BBTreeMap<String, String>,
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

	serde_json::from_str(&M!(Take_Ok(
		std::fs::read_to_string(At),

		Text,

		Cause,

		{
			match Cause.kind() {
				std::io::ErrorKind::NotFound => return Ok(Empty()),

				_ => return Err(Enum::IO(Cause)),
			}
		}
	)))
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
		let Shell = crate::Runtime::Shell::Program();

		return Launch(&Shell, &["-c", Line], LandRoot, Program, DryRun);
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

	Installers:&BBTreeMap<String, String>,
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
		Install:Preset(Installers).to_string(),

		Name:Name.to_string(),

		Present,

		Version,

		Why:Why.to_string(),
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
fn Preset(Installers:&BBTreeMap<String, String>) -> &str {

	match Installers.get(Platform()) {
		Some(Found) => Found.as_str(),

		None => "",
	}
}

/// The word the inventory files use to key an installer map for this platform.
fn Platform() -> &'static str { std::env::consts::OS }

/// The word the report prints for one finding.
fn Word(Present:bool) -> &'static str {

	match Present {
		true => "ok",

		false => "missing",
	}
}
