//! # Update::Inventory::Tool: probe the inventory and install what is absent
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Provision, DryRun) -> Type<()>`: load both inventory files,
//!   optionally install every package, probe every entry, print one line per
//!   finding, and fail when any entry is absent.
//! - `MUST` read `<LandRoot>/Require/Binaries.json` and
//!   `<LandRoot>/Require/Packages.json`; a missing file is an empty inventory
//!   and malformed JSON is `Enum::Manifest` (mechanism: `Inventory::Read::Fn`
//!   matches `ErrorKind::NotFound` and maps `serde_json` errors).
//! - `MUST` probe and install only through `Runtime::Command` and
//!   `Runtime::Pool` (mechanism: `Command::Has`, `Command::Version`,
//!   `Command::Run` and `Pool::Ordered::Fn::Fn` are the only process seams
//!   used).
//! - `MUST NOT` install an entry that is already present (mechanism:
//!   `Install::Install::Fn` returns early on `Command::Has::Fn`).
//! - `MUST NOT` install anything without `Provision` (mechanism: the `if
//!   Provision` guard around the install loop).
//! - Refuses missing tools as `Enum::Refused("<Count> tool(s) missing")`
//!   (mechanism: `match Missing` with a non-zero arm).
//!
//! ## Limits
//!
//! - Carries no tool name, version or installer of its own; the inventory files
//!   are the only source.
//! - Cannot install a `Kind::Enum::System` package; `Install::Install::Fn`
//!   returns `Ok(false)` for it.
//! - Under `DryRun` it prints the install command and reports current presence
//!   without running the installer.
//!
//! Implementation detail: `Inventory::Load::Fn`, `Inventory::Inspect::Fn`,
//! `Inventory::Read::Fn`, `Inventory::Empty::Fn`, `Install::Install::Fn`,
//! `Install::Launch::Fn`, `Check::Probe::Fn`, `Check::Head::Fn`,
//! `Install::Preset::Fn`, `Install::Platform::Fn` and `Check::Word::Fn` are
//! used by `Fn` alone. `Inventory::Load::Fn` reads the two files,
//! `Inventory::Inspect::Fn` asks the seam about every entry, and the rest are
//! the four questions one install asks.

pub mod Check;

pub mod Install;

pub mod Inventory;

/// The `Tools` operation: install what was asked for, then report.
pub fn Fn(LandRoot:&Path, Provision:bool, DryRun:bool) -> Type<()> {
	let Require =
		crate::Update::Inventory::Tool::Inventory::Load::Fn(LandRoot)?;

	if Provision {
		for Each in &Require.Packages {
			println!(
				"\t{}\t{}@{}",
				crate::Update::Inventory::Tool::Check::Word::Fn(
					crate::Update::Inventory::Tool::Install::Install::Fn(
						Each, LandRoot, DryRun
					)?
				),
				Each.Name,
				Each.Version
			);
		}
	}

	let Found =
		crate::Update::Inventory::Tool::Inventory::Inspect::Fn(&Require)?;

	let mut Missing = 0;

	for Each in &Found {
		if !Each.Present {
			Missing += 1;
		}

		println!(
			"\t{}\t{}\t{}\t{}",
			crate::Update::Inventory::Tool::Check::Word::Fn(Each.Present),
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

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Update::Inventory::Require::{Kind, Package, Status, Struct},
};
use ::Runtime::{
		Command,
		Pool,
	};
