//! # Update::Planning::Plan::Run::Build::Write::CargoWrites: Plan every write one `Cargo.toml` needs.

/// Plan every write one `Cargo.toml` needs.
pub(crate) fn Fn(
	Resolved:&crate::Policy::MaintainPolicy,

	Target:&::Manifest::ManifestManifest,

	Locked:&BBTreeMap<String, String>,

	Rewrite:bool,

	Out:&mut PlanningPlanRow,
) {

	let File = M!(Take_Ok(Cargo::Fn(&Target.Path), File, _, {
		crate::Update::Planning::Plan::Run::Build::Util::Record::Fn(
			Resolved, Target, "*", false, Out,
		);

		return;
	}));

	for Entry in &File.Entries {
		let Version = M!(Let_Some(Entry.Version.as_deref(), Version, {
			continue;
		}));

		if crate::Update::Planning::Plan::Run::Build::Util::Record::Fn(
			Resolved,

			Target,

			&Entry.Name,

			true,

			Out,
		) {
			// A vendored refusal lands here too, so the write is gated
			// on the manifest sitting outside `Dependency/`, and on a
			// mode whose tool actually rewrote the file.
			if Resolved.Mode == Mode::PolicyModeEnum::Latest && !Target.Dependent {
				let Restored = M!(Take_Some_Or(
					Bare::Fn(Version),

					Found,

					Version.to_string()
				));

				Out.Actions.push(Action::ModelActionEnum::Write {
					Ecosystem:Kind::ManifestKindEnum::Cargo,
					Exact:Entry.Exact,
					File:Target.Path.clone(),
					From:Version.to_string(),
					Label:format!(
						"{} {} (restore rejected)",

						Entry.Name, Version
					),
					Name:Entry.Name.clone(),
					Section:Entry.Section.clone(),
					To:Restored,
				});
			}

			continue;
		}

		crate::Update::Planning::Plan::Run::Build::Write::Pin::Fn(
			Resolved, Target, Entry, Version, Locked, Rewrite, Out,
		);
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::RuntimeErrorEnum;

use ::Manifest::{
	Bare,
	Cargo,
	Kind,
};

use crate::{
	Policy::Mode,
	Update::{
		Contract::Ecosystem,
		Planning::Plan::{
			Model::Action,
			PlanningPlanRow,
		},
	},
};
