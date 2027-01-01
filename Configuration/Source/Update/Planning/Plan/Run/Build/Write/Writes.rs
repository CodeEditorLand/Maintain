//! # Update::Planning::Plan::Run::Build::Write::Writes: Plan every write Land performs itself.

/// Plan every write Land performs itself.
pub(crate) fn Fn(
	Resolved:&crate::Policy::MaintainPolicy,

	Targets:&[::Manifest::ManifestManifest],

	Locked:&BBTreeMap<String, String>,

	Ecosystem:Option<Kind::ManifestKindEnum>,

	Out:&mut PlanningPlanRow,
) {

	let Rewrite = Resolved.Mode == Mode::PolicyModeEnum::Latest;

	crate::Update::Planning::Plan::Run::Build::Write::CargoSide::Fn(
		Resolved, Targets, Locked, Ecosystem, Rewrite, Out,
	);

	if !Ecosystem::Keep::Fn(Kind::ManifestKindEnum::NPM, Ecosystem) {
		return;
	}

	if !Rewrite {
		Out.Notes.push(Note::ModelNote {
			Text:concat!(
				"mode defined: npm is untouched - ",

				"`--mode latest` is the only path to a rewrite"
			)
			.to_string(),
		});

		return;
	}

	for Target in crate::Update::Planning::Plan::Run::Build::Util::Of::Fn(
		Targets,

		Kind::ManifestKindEnum::NPM,
	) {
		crate::Update::Planning::Plan::Run::Build::Manifest::Ecosystem::NPMWrites::Fn(Resolved, Target, Out);
	}
}

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::RuntimeErrorEnum;

use ::Manifest::{
	Kind,
	NPM,
};

use crate::{
	Policy::Mode,
	Update::{
		Contract::Ecosystem,
		Planning::Plan::{
			Model::Note,
			PlanningPlanRow,
		},
	},
};
