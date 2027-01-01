//! # Update::Planning::Plan::Run::Build::Write::CargoSide: Plan the Cargo half of the writes one intent performs.

/// Plan the Cargo half of the writes one intent performs.
pub(crate) fn Fn(
	Resolved:&crate::Policy::MaintainPolicy,

	Targets:&[::Manifest::ManifestManifest],

	Locked:&BBTreeMap<String, String>,

	Ecosystem:Option<Kind::ManifestKindEnum>,

	Write:bool,

	Out:&mut PlanningPlanRow,
) {

	if !Ecosystem::Keep::Fn(Kind::ManifestKindEnum::Cargo, Ecosystem) {
		return;
	}

	for Target in crate::Update::Planning::Plan::Run::Build::Util::Of::Fn(
		Targets,

		Kind::ManifestKindEnum::Cargo,
	) {
		crate::Update::Planning::Plan::Run::Build::Write::CargoWrites::Fn(
			Resolved, Target, Locked, Write, Out,
		);
	}
}

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::RuntimeErrorEnum;

use ::Manifest::{
	Cargo,
	Kind,
};

use crate::Update::{
	Contract::Ecosystem,
	Planning::Plan::PlanningPlanRow,
};
