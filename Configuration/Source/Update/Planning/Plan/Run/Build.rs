//! # Update::Planning::Plan::Run::Build: build the plan one mode decides
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <Resolved>, <Targets>, <Ecosystem>, <Intent>) ->
//!   Type<Plan::PlanningPlanRow>`: builds the ordered actions, refusals and notes one
//!   mode and one intent decide, reading the manifests, the lock file and the
//!   policy.
//! - `MUST` read only: a plan names writes and never performs one (mechanism:
//!   no write call in this file).
//! - `MUST` take modes from `Policy::Mode::PolicyModeEnum` and intents from
//!   `Intent::ModelIntent`, never a string (mechanism: parameter types).
//! - `MUST` record every entry seen and left alone as a `Refusal::ModelRefusal` with
//!   its reason (mechanism: `Util::Record::Fn` calls `Refuse::Fn`).
//! - `MUST` take a chained dependency's version from `registry.effectiveLatest`
//!   or leave it alone with a note (mechanism:
//!   `Manifest::Cargo::Governed::Fn`).
//! - `MUST` push `cargo update` after `cargo upgrade` so the lock file is not
//!   left stale (mechanism: `Plan::Rewrite::Fn` pushes both actions).
//! - `MUST NOT` touch npm in `defined` mode: a note says `--mode latest` is the
//!   only path to a rewrite (mechanism: `Write::Writes::Fn` early return).
//! - Refuses `Write::Pin::Fn` under `outdated`: returns `Enum::Refused` because
//!   that mode writes nothing (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not write or execute anything; `Apply` carries out the plan.
//! - Does not support writing Python manifests; a Python tree is report-only
//!   unless `uv` is the manager.
//! - Does not guarantee `cargo upgrade --exclude` is honoured by older
//!   cargo-edit; a rejected Cargo entry outside `Dependency/` is restored by a
//!   write after the command (second fence).
//!
//! Implementation detail: `cargo upgrade` has no exclude flag on older
//! cargo-edit, and the comma form is ignored on every version, so a
//! rejected crate is also put back by a write after the command runs. That
//! write is the second fence behind the `--exclude` pairs, not a duplicate
//! of them.
//!
//! Implementation detail: `Plan::Refresh::Fn`, `Plan::Rewrite::Fn`,
//! `Plan::Upgrade::Fn`, `Plan::Ncu::Fn`, `Write::Writes::Fn`,
//! `Write::CargoSide::Fn`, `Manifest::Cargo::Install::Fn`,
//! `Manifest::Cargo::Pinned::Fn`, `Write::CargoWrites::Fn`, `Write::Pin::Fn`,
//! `Manifest::Cargo::Governed::Fn`, `Manifest::Ecosystem::NPMWrites::Fn`,
//! `Manifest::Ecosystem::Python::Fn`, `Manifest::Ecosystem::Verify::Fn`,
//! `Util::Owners::Fn`, `Util::Of::Fn`, `Util::Record::Fn` and `Util::Need::Fn`
//! are the arms of one decision - which writes Land performs itself - and each
//! is named for the question it answers instead of being exported, because no
//! other module may plan a write of its own.

pub mod Manifest;

pub mod Plan;

pub mod Util;

pub mod Write;

/// Build the plan one mode and one intent decide, reading the manifests.
///
/// # Errors
///
/// Returns `Err` when the lock file cannot be read, or `Enum::Refused` when
/// the intent is `Pin` under `outdated` mode.
pub fn Fn(
	LandRoot:&Path,

	Resolved:&crate::Policy::MaintainPolicy,

	Targets:&[::Manifest::ManifestManifest],

	Ecosystem:Option<Kind::ManifestKindEnum>,

	Intent:Intent::ModelIntent,
) -> ErrorResultType<PlanningPlanRow> {

	let mut Out = PlanningPlanRow {
		Actions:Vec::new(),

		Mode:Resolved.Mode,

		Notes:Vec::new(),

		Refusals:Vec::new(),

		Summary:String::new(),
	};

	match Intent {
		Intent::ModelIntent::Install => {
			return Ok(crate::Update::Planning::Plan::Run::Build::Manifest::Cargo::Install::Fn(Resolved, Targets, Ecosystem, LandRoot, Out));
		},

		Intent::ModelIntent::Pin => {
			return crate::Update::Planning::Plan::Run::Build::Manifest::Cargo::Pinned::Fn(Resolved, Targets, Ecosystem, LandRoot, Out);
		},

		Intent::ModelIntent::Update => {},
	}

	let Locked = Lock::Fn(LandRoot)?;

	match Resolved.Mode {
		Mode::PolicyModeEnum::Outdated => {
			Out.Summary = "outdated: committed tree wins - nothing is updated"
				.to_string();

			Out.Notes.push(Note::ModelNote {
				Text:"mode outdated: install the committed tree before \
				      updating anything"
					.to_string(),
			});

			return Ok(Out);
		},

		Mode::PolicyModeEnum::Defined => {
			crate::Update::Planning::Plan::Run::Build::Plan::Refresh::Fn(
				Targets, Ecosystem, &mut Out,
			)
		},

		Mode::PolicyModeEnum::Latest => {
			crate::Update::Planning::Plan::Run::Build::Plan::Rewrite::Fn(
				Resolved, Targets, Ecosystem, &mut Out,
			)
		},
	}

	crate::Update::Planning::Plan::Run::Build::Write::Writes::Fn(
		Resolved, Targets, &Locked, Ecosystem, &mut Out,
	);

	crate::Update::Planning::Plan::Run::Build::Manifest::Ecosystem::Python::Fn(
		Resolved, Targets, Ecosystem, LandRoot, &mut Out,
	);

	crate::Update::Planning::Plan::Run::Build::Manifest::Ecosystem::Verify::Fn(
		Resolved, Ecosystem, LandRoot, &mut Out,
	);

	Out.Summary = format!(
		"{}: {} action(s), {} refusal(s)",

		Resolved.Mode,

		Out.Actions.len(),

		Out.Refusals.len()
	);

	Ok(Out)
}

use std::path::Path;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use ::Manifest::{
	Cargo,
	Kind,
	Lock,
};

use crate::{
	Policy::Mode,
	Update::{
		Contract::Ecosystem,
		Planning::{
			Plan::{
				Model::{
					Intent,
					Note,
				},
				PlanningPlanRow,
			},
			Refuse,
		},
	},
};
