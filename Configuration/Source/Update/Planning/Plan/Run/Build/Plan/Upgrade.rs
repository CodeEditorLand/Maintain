//! # Update::Planning::Plan::Run::Build::Plan::Upgrade: The one command that asks Cargo to move every dependency.

/// The one command that asks Cargo to move every dependency.
pub(crate) fn Fn(
	Resolved:&crate::Policy::MaintainPolicy,

	Target:&::Manifest::ManifestManifest,
) -> Action::ModelActionEnum {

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

	Action::ModelActionEnum::Command {
		Label:format!("cargo {}", Args.join(" ")),

		Args,

		CWD:Target.Directory.clone(),

		Ecosystem:Kind::ManifestKindEnum::Cargo,

		Program:"cargo".to_string(),
	}
}

use ::Generator::Runtime::Error::RuntimeErrorEnum;

use ::Manifest::{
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
