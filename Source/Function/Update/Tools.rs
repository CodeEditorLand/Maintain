//=============================================================================//
// File Path: Element/Maintain/Source/Function/Update/Tools.rs
//=============================================================================//
// Module: Tools
//
// Brief Description: Probe the inventory and install what is absent.
//
// WHY THIS EXISTS:
// ================
//
// The update pass cannot run on a machine that lacks `ncu`, `cargo-edit` or
// a package manager, and the failure it produces without them is a command
// that exits non-zero for a reason nobody reads. So the pass starts by
// asking: every entry of the inventory is probed through the one seam that
// runs programs, reported as present or missing, and installed only when the
// caller asked for it and only at the version the inventory names.
//
// The inventory is data, so this module is the only reader of the two files
// under `Require/`. Nothing here carries a tool name, a version or an
// installer of its own.
//
// WHAT IT REFUSES:
// ================
//
// - A second spawn site: every probe and every installer goes through
//   `Function::Command`.
// - A silent pass: an absent entry is printed as missing with the command
//   that fixes it, and the verb exits non-zero.
// - A blind install: an entry that is already present is never touched, so
//   re-running the verb is safe.
// - An install the caller did not ask for: without `--install` nothing is
//   run, whatever is missing.
//
// Implementation detail: `Install` is the one installer; `Probe`, `Preset`,
// `Head` and `Launch` are the four questions it asks - is the program there,
// which installer belongs to this platform, which argument names the program,
// and how is one installer run. All five stay private because no other module
// may probe or install a tool of its own.
//=============================================================================//

use std::{collections::BTreeMap, path::Path};

use crate::{
	Function::Command,
	Interface::{
		Error::{Error, Result},
		Require::{
			Kind::Kind, Package::Package, Require::Require, Status::Status,
		},
	},
};

/// Read both inventory files under `Require/` into one requirement.
pub fn Load(LandRoot:&Path) -> Result<Require> {
	let Base = LandRoot.join("Require");

	let Binaries = Read(&Base.join("Binaries.json"))?;

	let Packages = Read(&Base.join("Packages.json"))?;

	Ok(Require {
		Binaries: Binaries.Binaries,
		Packages: Packages.Packages,
	})
}

/// Probe every entry of one requirement, in inventory order.
pub fn Inspect(Require:&Require) -> Vec<Status> {
	let mut Out:Vec<Status> = Vec::new();

	for Each in &Require.Binaries {
		Out.push(Probe(
			&Each.Name,
			&Each.Probe,
			&Each.Why,
			&Each.Installers,
		));
	}

	for Each in &Require.Packages {
		Out.push(Probe(
			&format!("{}@{}", Each.Name, Each.Version),
			&Each.Probe,
			&Each.Why,
			&Each.Installers,
		));
	}

	Out
}

/// The `tools` verb: install what was asked for, then report every entry.
pub fn Fn(LandRoot:&Path, Provision:bool, DryRun:bool) -> Result<()> {
	let Require = Load(LandRoot)?;

	if Provision {
		for Each in &Require.Packages {
			let Present = Install(Each, LandRoot, DryRun)?;

			println!(
				"\t{}\t{}@{}",
				Word(Present),
				Each.Name,
				Each.Version
			);
		}
	}

	let Found = Inspect(&Require);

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

		Count => Err(Error::Refused(format!(
			"{} tool(s) missing",
			Count
		))),
	}
}

/// Read one inventory file, or an empty inventory when it is absent.
fn Read(At:&Path) -> Result<Require> {
	let Text = match std::fs::read_to_string(At) {
		Ok(Text) => Text,

		Err(Cause) => match Cause.kind() {
			std::io::ErrorKind::NotFound => return Ok(Empty()),

			_ => return Err(Error::Io(Cause)),
		},
	};

	serde_json::from_str(&Text).map_err(|Cause| {
		Error::Manifest(format!("{}: {}", At.display(), Cause))
	})
}

/// An inventory with nothing in it.
fn Empty() -> Require {
	Require {
		Binaries: Vec::new(),
		Packages: Vec::new(),
	}
}

/// Install one package if it is missing, and report whether it is present.
fn Install(Package:&Package, LandRoot:&Path, DryRun:bool) -> Result<bool> {
	let Program = Head(&Package.Probe);

	if Command::Has(Program) {
		return Ok(true);
	}

	let Line = Preset(&Package.Installers);

	if !Line.is_empty() {
		return Launch(
			"/bin/sh",
			&["-c", Line],
			LandRoot,
			Program,
			DryRun,
		);
	}

	match Package.Kind {
		Kind::NPMGlobal => {
			let Spec = format!("{}@{}", Package.Name, Package.Version);

			Launch(
				"pnpm",
				&["add", "-g", Spec.as_str()],
				LandRoot,
				Program,
				DryRun,
			)
		}

		Kind::Cargo => Launch(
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
		),

		Kind::System => Ok(false),
	}
}

/// Run one installer through the seam, or print it under `--dry-run`.
fn Launch(
	Program:&str,
	Args:&[&str],
	Cwd:&Path,
	Probe:&str,
	DryRun:bool,
) -> Result<bool> {
	println!("\t$ {} {}", Program, Args.join(" "));

	if DryRun {
		return Ok(Command::Has(Probe));
	}

	let Done = Command::Run(Program, Args, Cwd)?;

	if Done.Code != 0 {
		println!("{}", Done.Stderr.trim());
	}

	Ok(Command::Has(Probe))
}

/// One entry's presence, version and installer, asked of the seam.
fn Probe(
	Name:&str,
	Args:&[String],
	Why:&str,
	Installers:&BTreeMap<String, String>,
) -> Status {
	let Program = Head(Args);

	let Rest:Vec<&str> = Args
		.iter()
		.skip(1)
		.map(|Each| Each.as_str())
		.collect();

	let Present = Command::Has(Program);

	let Version = match Present {
		true => Command::Version(Program, &Rest),

		false => String::new(),
	};

	Status {
		Name: Name.to_string(),
		Version,
		Present,
		Why: Why.to_string(),
		Install: Preset(Installers).to_string(),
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
fn Platform() -> &'static str {
	std::env::consts::OS
}

/// The word the report prints for one finding.
fn Word(Present:bool) -> &'static str {
	match Present {
		true => "ok",

		false => "missing",
	}
}
