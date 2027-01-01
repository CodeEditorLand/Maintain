//! # Update::Planning::Plan::Run::Build::Manifest::Cargo::Governed: Plan the pin a chained dependency takes from the policy.

/// Plan the pin a chained dependency takes from the policy.
pub(crate) fn Fn(
	Resolved:&crate::Policy::MaintainPolicy,

	Target:&::Manifest::ManifestManifest,

	Entry:&Cargo::Entry::CargoEntryRow,

	Version:&str,

	Rewrite:bool,

	Out:&mut PlanningPlanRow,
) {

	let Latest = M!(Take_Some_Or(
		Resolved.Registry.EffectiveLatest.get(&Entry.Name),

		Found,

		{
			Out.Notes.push(Note::ModelNote {
				Text:format!(
					"{}: chain dependency with no effectiveLatest - manifest \
					 value stands",
					Entry.Name
				),
			});

			return;
		}
	));

	if Bare::Fn(Version).as_deref() == Some(Latest.as_str()) {
		return;
	}

	let Exact = Resolved.Cargo.PinStyle == "exact";

	let To = format!(
		"{}{}",

		(match Exact {
			true => "=",

			false => "",
		}),

		Latest
	);

	if Rewrite {
		Out.Actions.push(Action::ModelActionEnum::Write {
			Ecosystem:Kind::ManifestKindEnum::Cargo,
			Exact,
			File:Target.Path.clone(),
			From:Version.to_string(),
			Label:format!("{} {} -> {} (registry)", Entry.Name, Version, To),
			Name:Entry.Name.clone(),
			Section:Entry.Section.clone(),
			To:Latest.clone(),
		});

		return;
	}

	Out.Notes.push(Note::ModelNote {
		Text:format!(
			"{} {} -> {} pending (update pin)",

			Entry.Name, Version, To
		),
	});
}

use std::path::Path;

use ::Generator::Runtime::Error::RuntimeErrorEnum;

use ::Manifest::{
	Bare,
	Cargo,
	Kind,
};

use crate::Update::{
	Contract::Ecosystem,
	Planning::Plan::{
		Model::{
			Action,
			Note,
		},
		PlanningPlanRow,
	},
};
