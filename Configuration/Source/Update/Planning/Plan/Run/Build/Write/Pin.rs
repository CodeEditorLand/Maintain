//! # Update::Planning::Plan::Run::Build::Write::Pin: Plan the registry pin or the range expansion one entry needs.

/// Plan the registry pin or the range expansion one entry needs.
pub(crate) fn Fn(
	Resolved:&crate::Policy::MaintainPolicy,

	Target:&::Manifest::ManifestManifest,

	Entry:&Cargo::Entry::CargoEntryRow,

	Version:&str,

	Versions:&BBTreeMap<String, String>,

	Rewrite:bool,

	Out:&mut PlanningPlanRow,
) {

	if Resolved
		.Registry
		.Chain
		.iter()
		.any(|Each| Each.as_str() == Entry.Name.as_str())

	{
		crate::Update::Planning::Plan::Run::Build::Manifest::Cargo::Governed::Fn(Resolved, Target, Entry, Version, Rewrite, Out);

		return;
	}

	if !Rewrite
		|| !Resolved.Cargo.ExpandVersions
		|| !crate::Update::Planning::Plan::Run::Build::Util::Need::Fn(Version)

	{
		return;
	}

	let Locked = M!(Take_Some_Or(Versions.get(&Entry.Name), Found, return));

	if Bare::Fn(Version).as_deref() == Some(Locked.as_str()) {
		return;
	}

	Out.Actions.push(Action::ModelActionEnum::Write {
		Ecosystem:Kind::ManifestKindEnum::Cargo,
		Exact:false,
		File:Target.Path.clone(),
		From:Version.to_string(),
		Label:format!("{} {} -> {} (expand)", Entry.Name, Version, Locked),
		Name:Entry.Name.clone(),
		Section:Entry.Section.clone(),
		To:Locked.clone(),
	});
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::RuntimeErrorEnum;

use ::Manifest::{
	Bare,
	Cargo,
	Kind,
};

use crate::Update::{
	Contract::Ecosystem,
	Planning::Plan::{
		Model::Action,
		PlanningPlanRow,
	},
};
