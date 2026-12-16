//! # Update::Plan::Build: build the plan one mode decides
//!
//! ## What this is
//!
//! The builder: one mode, one intent and the manifests a pass may see,
//! turned into the ordered actions, refusals and notes a plan holds.
//!
//! ## Why it exists
//!
//! The policy names three modes, and each one answers "who decides the
//! version" differently. `defined` lets the manifests decide: one
//! `cargo update` per workspace root, inside the ranges the manifests
//! already declare, no rewrite of any file, npm untouched, and every chain
//! pin reported as a pending note instead of written. `outdated` lets the
//! committed tree decide: nothing is updated at all, because a fresh clone
//! must reproduce exactly what was committed, vendored and possibly stale
//! pins included. `latest` lets the registry decide: `cargo upgrade` moves
//! every dependency, `cargo update` then re-resolves the lock file, `ncu`
//! moves the npm half, and Land writes the pins only the policy may decide.
//!
//! A plan also serves one of three intents, and the intent is a separate
//! question from the mode. `update` moves the versions, `pin` writes only
//! what the policy decides itself, and `install` runs the package manager
//! over the tree; the mode says who decides a version, the intent says
//! what the run is doing.
//!
//! Building a plan touches no file it does not read. It reads the
//! manifests, the lock file and the policy, and nothing else, so a plan
//! can be printed and thrown away - which is what `--DryRun` does - and a
//! reader can see every move before any of them happens.
//!
//! ## What it refuses
//!
//! - A write while planning: a plan names the writes, it never performs one.
//! - A silent skip: every entry the pass sees and leaves alone is asked about
//!   once, and a refusal is recorded with the reason it was refused.
//! - A second mode list: the three modes come from `Mode`, never from a string
//!   this file invents.
//! - A chain version from the registry: a chained dependency takes its version
//!   from `registry.effectiveLatest` or it does not move at all.
//!
//! Implementation detail: `cargo upgrade` has no exclude flag on older
//! cargo-edit, and the comma form is ignored on every version, so a
//! rejected crate is also put back by a write after the command runs. That
//! write is the second fence behind the `--exclude` pairs, not a duplicate
//! of them.
//!
//! Implementation detail: `Refresh`, `Rewrite`, `Upgrade`, `Ncu`,
//! `Writes`, `CargoSide`, `Install`, `Pinned`, `CargoWrites`, `Pin`,
//! `Governed`, `NPMWrites`, `Python`, `Verify`, `Owners`, `Of`, `Record`
//! and `Needs` are the arms of one decision - which writes Land performs
//! itself - and each is named for the question it answers instead of being
//! exported, because no other module may plan a write of its own.

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use crate::{
	Manifest::{Bare, Cargo, CargoEntry, Kind, Lock, NPM},
	Policy::Mode,
	Runtime::Error::{Enum, Result::Type},
	Update::{
		Ecosystem,
		Plan::{Action, Intent, Note, Struct},
		Refuse,
		Workspace,
	},
};

/// Build the plan one mode and one intent decide, reading the manifests.
pub fn Fn(
	LandRoot:&Path,

	Resolved:&crate::Policy::Struct,

	Targets:&[crate::Manifest::Struct],

	Ecosystem:Option<Kind::Enum>,

	Intent:Intent::Enum,
) -> Type<Struct> {
	let mut Out = Struct {
		Mode:Resolved.Mode,

		Summary:String::new(),

		Actions:Vec::new(),

		Refusals:Vec::new(),

		Notes:Vec::new(),
	};

	match Intent {
		Intent::Enum::Install => {
			return Ok(Install(Resolved, Targets, Ecosystem, LandRoot, Out));
		},

		Intent::Enum::Pin => {
			return Pinned(Resolved, Targets, Ecosystem, LandRoot, Out);
		},

		Intent::Enum::Update => {},
	}

	let Locked = Lock::Fn(LandRoot)?;

	match Resolved.Mode {
		Mode::Enum::Outdated => {
			Out.Summary = "outdated: committed tree wins - nothing is updated"
				.to_string();

			Out.Notes.push(Note::Struct {
				Text:"mode outdated: install the committed tree before \
				      updating anything"
					.to_string(),
			});

			return Ok(Out);
		},

		Mode::Enum::Defined => Refresh(Targets, Ecosystem, &mut Out),

		Mode::Enum::Latest => Rewrite(Resolved, Targets, Ecosystem, &mut Out),
	}

	Writes(Resolved, Targets, &Locked, Ecosystem, &mut Out);

	Python(Resolved, Targets, Ecosystem, LandRoot, &mut Out);

	Verify(Resolved, Ecosystem, LandRoot, &mut Out);

	Out.Summary = format!(
		"{}: {} action(s), {} refusal(s)",
		Resolved.Mode,
		Out.Actions.len(),
		Out.Refusals.len()
	);

	Ok(Out)
}

/// Plan the lock file refresh the `defined` mode allows.
fn Refresh(
	Targets:&[crate::Manifest::Struct],

	Ecosystem:Option<Kind::Enum>,

	Out:&mut Struct,
) {
	if !Ecosystem::Keep::Fn(Kind::Enum::Cargo, Ecosystem) {
		return;
	}

	for Target in Owners(Targets) {
		Out.Actions.push(Action::Enum::Command {
			Ecosystem:Kind::Enum::Cargo,
			Label:"cargo update (within declared ranges)".to_string(),
			Program:"cargo".to_string(),
			Args:vec!["update".to_string()],
			Cwd:Target.Directory.clone(),
		});
	}
}

/// Plan every command the `latest` mode runs.
fn Rewrite(
	Resolved:&crate::Policy::Struct,

	Targets:&[crate::Manifest::Struct],

	Ecosystem:Option<Kind::Enum>,

	Out:&mut Struct,
) {
	if Ecosystem::Keep::Fn(Kind::Enum::Cargo, Ecosystem) {
		for Target in Owners(Targets) {
			Out.Actions.push(Upgrade(Resolved, Target));

			// `cargo upgrade` rewrites the manifest only. Without this
			// the lock file stays stale and a `--locked` build fails.
			Out.Actions.push(Action::Enum::Command {
				Ecosystem:Kind::Enum::Cargo,
				Label:"cargo update (lockfile)".to_string(),
				Program:"cargo".to_string(),
				Args:vec!["update".to_string()],
				Cwd:Target.Directory.clone(),
			});
		}
	}

	if !Ecosystem::Keep::Fn(Kind::Enum::NPM, Ecosystem) {
		return;
	}

	for Target in Of(Targets, Kind::Enum::NPM) {
		let Parsed = matches!(NPM::Fn(&Target.Path), Ok(Some(_)));

		// A refused manifest is recorded once, by the write pass below,
		// so the command pass only asks whether it may run here.
		match Refuse::Fn(Resolved, Target, "*", Parsed) {
			Some(_) => continue,

			None => Out.Actions.push(Ncu(Resolved, Target)),
		}
	}
}

/// The one command that asks Cargo to move every dependency.
fn Upgrade(
	Resolved:&crate::Policy::Struct,

	Target:&crate::Manifest::Struct,
) -> Action::Enum {
	let mut Args:Vec<String> = vec!["upgrade".to_string()];

	if Resolved.Cargo.Incompatible {
		Args.push("--incompatible".to_string());
	}

	if Resolved.Cargo.IgnoreRustVersion {
		Args.push("--ignore-rust-version".to_string());
	}

	// `cargo upgrade` takes one pair per crate: the comma form is
	// silently ignored.
	for Name in &Resolved.Cargo.Reject {
		Args.push("--exclude".to_string());

		Args.push(Name.clone());
	}

	Action::Enum::Command {
		Ecosystem:Kind::Enum::Cargo,

		Label:format!("cargo {}", Args.join(" ")),

		Program:"cargo".to_string(),

		Args,

		Cwd:Target.Directory.clone(),
	}
}

/// The one command that asks npm to move every package.
fn Ncu(
	Resolved:&crate::Policy::Struct,

	Target:&crate::Manifest::Struct,
) -> Action::Enum {
	let mut Args:Vec<String> = vec![
		"-u".to_string(),
		"--packageFile".to_string(),
		Target.Path.display().to_string(),
		"--dep".to_string(),
		Resolved.NPM.DepGroups.join(","),
		"--concurrency".to_string(),
		Resolved.NPM.Concurrency.to_string(),
		"--target".to_string(),
		Resolved.NPM.Target.clone(),
	];

	if !Resolved.NPM.Reject.is_empty() {
		Args.push("--reject".to_string());

		Args.push(Resolved.NPM.Reject.join(","));
	}

	Action::Enum::Command {
		Ecosystem:Kind::Enum::NPM,

		Label:format!("ncu {}", Target.Scope),

		Program:"ncu".to_string(),

		Args,

		Cwd:Target.Directory.clone(),
	}
}

/// Plan every write Land performs itself.
fn Writes(
	Resolved:&crate::Policy::Struct,

	Targets:&[crate::Manifest::Struct],

	Locked:&BBTreeMap<String, String>,

	Ecosystem:Option<Kind::Enum>,

	Out:&mut Struct,
) {
	let Rewrite = Resolved.Mode == Mode::Enum::Latest;

	CargoSide(Resolved, Targets, Locked, Ecosystem, Rewrite, Out);

	if !Ecosystem::Keep::Fn(Kind::Enum::NPM, Ecosystem) {
		return;
	}

	if !Rewrite {
		Out.Notes.push(Note::Struct {
			Text:concat!(
				"mode defined: npm is untouched - ",
				"`--mode latest` is the only path to a rewrite"
			)
			.to_string(),
		});

		return;
	}

	for Target in Of(Targets, Kind::Enum::NPM) {
		NPMWrites(Resolved, Target, Out);
	}
}

/// Plan the Cargo half of the writes one intent performs.
fn CargoSide(
	Resolved:&crate::Policy::Struct,

	Targets:&[crate::Manifest::Struct],

	Locked:&BBTreeMap<String, String>,

	Ecosystem:Option<Kind::Enum>,

	Write:bool,

	Out:&mut Struct,
) {
	if !Ecosystem::Keep::Fn(Kind::Enum::Cargo, Ecosystem) {
		return;
	}

	for Target in Of(Targets, Kind::Enum::Cargo) {
		CargoWrites(Resolved, Target, Locked, Write, Out);
	}
}

/// Plan the install the committed tree or the manifests decide.
fn Install(
	Resolved:&crate::Policy::Struct,

	Targets:&[crate::Manifest::Struct],

	Ecosystem:Option<Kind::Enum>,

	LandRoot:&Path,

	mut Out:Struct,
) -> Struct {
	let Frozen = Resolved.Mode == Mode::Enum::Outdated;

	if Ecosystem::Keep::Fn(Kind::Enum::NPM, Ecosystem) {
		let Args = match Frozen {
			true => {
				vec!["install".to_string(), "--frozen-lockfile".to_string()]
			},

			false => vec!["install".to_string()],
		};

		Out.Actions.push(Action::Enum::Command {
			Ecosystem:Kind::Enum::NPM,
			Label:format!("pnpm {}", Args.join(" ")),
			Program:"pnpm".to_string(),
			Args,
			Cwd:LandRoot.to_path_buf(),
		});
	}

	if Ecosystem::Keep::Fn(Kind::Enum::Cargo, Ecosystem)
		&& !Of(Targets, Kind::Enum::Cargo).is_empty()
	{
		let Args = match Frozen {
			true => vec!["fetch".to_string(), "--locked".to_string()],

			false => vec!["fetch".to_string()],
		};

		Out.Actions.push(Action::Enum::Command {
			Ecosystem:Kind::Enum::Cargo,
			Label:format!("cargo {}", Args.join(" ")),
			Program:"cargo".to_string(),
			Args,
			Cwd:LandRoot.to_path_buf(),
		});
	}

	Out.Summary = match Frozen {
		true => {
			"install the committed tree exactly (frozen lockfiles)".to_string()
		},

		false => "install what the manifests declare".to_string(),
	};

	Out
}

/// Plan only the writes Land performs itself, and refuse under `outdated`.
fn Pinned(
	Resolved:&crate::Policy::Struct,

	Targets:&[crate::Manifest::Struct],

	Ecosystem:Option<Kind::Enum>,

	LandRoot:&Path,

	mut Out:Struct,
) -> Type<Struct> {
	if Resolved.Mode == Mode::Enum::Outdated {
		return Err(Enum::Refused(
			"pin: mode outdated writes nothing - the committed tree wins"
				.to_string(),
		));
	}

	let Locked = Lock::Fn(LandRoot)?;

	CargoSide(Resolved, Targets, &Locked, Ecosystem, true, &mut Out);

	Out.Summary = "pin: write the registry pins and expand the unfinished \
	               ranges"
		.to_string();

	Ok(Out)
}

/// Plan every write one `Cargo.toml` needs.
fn CargoWrites(
	Resolved:&crate::Policy::Struct,

	Target:&crate::Manifest::Struct,

	Locked:&BBTreeMap<String, String>,

	Rewrite:bool,

	Out:&mut Struct,
) {
	let File = match Cargo::Fn(&Target.Path) {
		Ok(File) => File,

		Err(_) => {
			Record(Resolved, Target, "*", false, Out);

			return;
		},
	};

	for Entry in &File.Entries {
		let Some(Version) = Entry.Version.as_deref() else {
			continue;
		};

		if Record(Resolved, Target, &Entry.Name, true, Out) {
			// A vendored refusal lands here too, so the write is gated
			// on the manifest sitting outside `Dependency/`, and on a
			// mode whose tool actually rewrote the file.
			if Resolved.Mode == Mode::Enum::Latest && !Target.Dependent {
				let Restored = match Bare::Fn(Version) {
					Some(Found) => Found,

					None => Version.to_string(),
				};

				Out.Actions.push(Action::Enum::Write {
					Ecosystem:Kind::Enum::Cargo,
					Label:format!(
						"{} {} (restore rejected)",
						Entry.Name, Version
					),
					File:Target.Path.clone(),
					Section:Entry.Section.clone(),
					Name:Entry.Name.clone(),
					From:Version.to_string(),
					To:Restored,
					Exact:Entry.Exact,
				});
			}

			continue;
		}

		Pin(Resolved, Target, Entry, Version, Locked, Rewrite, Out);
	}
}

/// Plan the registry pin or the range expansion one entry needs.
fn Pin(
	Resolved:&crate::Policy::Struct,

	Target:&crate::Manifest::Struct,

	Entry:&CargoEntry::Struct,

	Version:&str,

	Versions:&BBTreeMap<String, String>,

	Rewrite:bool,

	Out:&mut Struct,
) {
	if Resolved
		.Registry
		.Chain
		.iter()
		.any(|Each| Each.as_str() == Entry.Name.as_str())
	{
		Governed(Resolved, Target, Entry, Version, Rewrite, Out);

		return;
	}

	if !Rewrite || !Resolved.Cargo.ExpandVersions || !Needs(Version) {
		return;
	}

	let Locked = match Versions.get(&Entry.Name) {
		Some(Found) => Found,

		None => return,
	};

	if Bare::Fn(Version).as_deref() == Some(Locked.as_str()) {
		return;
	}

	Out.Actions.push(Action::Enum::Write {
		Ecosystem:Kind::Enum::Cargo,
		Label:format!("{} {} -> {} (expand)", Entry.Name, Version, Locked),
		File:Target.Path.clone(),
		Section:Entry.Section.clone(),
		Name:Entry.Name.clone(),
		From:Version.to_string(),
		To:Locked.clone(),
		Exact:false,
	});
}

/// Plan the pin a chained dependency takes from the policy.
fn Governed(
	Resolved:&crate::Policy::Struct,

	Target:&crate::Manifest::Struct,

	Entry:&CargoEntry::Struct,

	Version:&str,

	Rewrite:bool,

	Out:&mut Struct,
) {
	let Latest = match Resolved.Registry.EffectiveLatest.get(&Entry.Name) {
		Some(Found) => Found,

		None => {
			Out.Notes.push(Note::Struct {
				Text:format!(
					"{}: chain dependency with no effectiveLatest - manifest \
					 value stands",
					Entry.Name
				),
			});

			return;
		},
	};

	if Bare::Fn(Version).as_deref() == Some(Latest.as_str()) {
		return;
	}

	let Exact = Resolved.Cargo.PinStyle == "exact";

	let Marker = match Exact {
		true => "=",

		false => "",
	};

	let To = format!("{}{}", Marker, Latest);

	if Rewrite {
		Out.Actions.push(Action::Enum::Write {
			Ecosystem:Kind::Enum::Cargo,
			Label:format!("{} {} -> {} (registry)", Entry.Name, Version, To),
			File:Target.Path.clone(),
			Section:Entry.Section.clone(),
			Name:Entry.Name.clone(),
			From:Version.to_string(),
			To:Latest.clone(),
			Exact,
		});

		return;
	}

	Out.Notes.push(Note::Struct {
		Text:format!(
			"{} {} -> {} pending (update pin)",
			Entry.Name, Version, To
		),
	});
}

/// Plan every write one `package.json` needs.
fn NPMWrites(
	Resolved:&crate::Policy::Struct,

	Target:&crate::Manifest::Struct,

	Out:&mut Struct,
) {
	let Package = match NPM::Fn(&Target.Path) {
		Ok(Some(Package)) => Some(Package),

		_ => None,
	};

	if Record(Resolved, Target, "*", Package.is_some(), Out) {
		return;
	}

	let Some(Package) = Package else {
		return;
	};

	// `ncu` writes the versions it resolves, so the only decision left
	// here is which packages the policy refuses to let it move.
	for Entry in NPM::Entries::Fn(&Package) {
		Record(Resolved, Target, &Entry.Name, true, Out);
	}
}

/// Plan the Python half, which reports rather than writes.
fn Python(
	Resolved:&crate::Policy::Struct,

	Targets:&[crate::Manifest::Struct],

	Ecosystem:Option<Kind::Enum>,

	LandRoot:&Path,

	Out:&mut Struct,
) {
	if !Ecosystem::Keep::Fn(Kind::Enum::Python, Ecosystem) {
		return;
	}

	if Resolved.Python.Manager == "uv" {
		Out.Actions.push(Action::Enum::Command {
			Ecosystem:Kind::Enum::Python,
			Label:"uv lock --upgrade".to_string(),
			Program:"uv".to_string(),
			Args:vec!["lock".to_string(), "--upgrade".to_string()],
			Cwd:LandRoot.to_path_buf(),
		});

		return;
	}

	if Of(Targets, Kind::Enum::Python).is_empty() {
		return;
	}

	Out.Notes.push(Note::Struct {
		Text:concat!(
			"python: requirements.txt has no lockfile - ",
			"report only (set Policy.python.manager)"
		)
		.to_string(),
	});
}

/// Plan the resolution check that follows a rewrite.
fn Verify(
	Resolved:&crate::Policy::Struct,

	Ecosystem:Option<Kind::Enum>,

	LandRoot:&Path,

	Out:&mut Struct,
) {
	if Resolved.Mode != Mode::Enum::Latest
		|| !Ecosystem::Keep::Fn(Kind::Enum::NPM, Ecosystem)
	{
		return;
	}

	if Resolved.Verify.Command.is_empty() {
		return;
	}

	Out.Actions.push(Action::Enum::Command {
		Ecosystem:Kind::Enum::NPM,
		Label:format!("verify: {}", Resolved.Verify.Command),
		Program:"/bin/sh".to_string(),
		Args:vec!["-c".to_string(), Resolved.Verify.Command.clone()],
		Cwd:LandRoot.to_path_buf(),
	});
}

/// Every Cargo manifest that owns a workspace, in discovery order.
fn Owners(Targets:&[crate::Manifest::Struct]) -> Vec<&crate::Manifest::Struct> {
	Of(Targets, Kind::Enum::Cargo)
		.into_iter()
		.filter(|Target| Workspace::Fn(&Target.Path))
		.collect()
}

/// Every manifest of one ecosystem, in discovery order.
fn Of(
	Targets:&[crate::Manifest::Struct],

	Ecosystem:Kind::Enum,
) -> Vec<&crate::Manifest::Struct> {
	Targets.iter().filter(|Target| Target.Kind == Ecosystem).collect()
}

/// Record the refusal a write raises, if any, and report whether it did.
fn Record(
	Resolved:&crate::Policy::Struct,

	Target:&crate::Manifest::Struct,

	Name:&str,

	Parsed:bool,

	Out:&mut Struct,
) -> bool {
	match Refuse::Fn(Resolved, Target, Name, Parsed) {
		Some(Refusal) => {
			Out.Refusals.push(Refusal);

			true
		},

		None => false,
	}
}

/// Whether a requirement is a range the manifest never finished.
fn Needs(Version:&str) -> bool {
	let Marked = ["=", "<", ">", "^", "~", "*"]
		.iter()
		.any(|Prefix| Version.starts_with(Prefix));

	!Marked && Version.split('.').count() < 3
}
