//! # StateAuthority::Gate::Check_Inner: derive fresh output and verify the committed artifact declarations

pub(crate) fn Fn(Root: &std::path::Path) -> Result<(), String> {
	let Outcome = Hosted::Derivation::Machine::New()
		.Derive::<Domain>(&Input::New(Root))
		.map_err(|Why| Why.to_string())?;

	let Producer = Hosted::Provenance::Emit::Generator::New(
		Generator, Version, Domain_ID, Regen,
	);

	Hosted::Derivation::Drift::Declaration::Verify::Fn(
		&Hosted::Derivation::Drift::Declaration::Struct::New(Root, &Producer)
			.With_Label("state-authority artifact")
			.With_Outputs(Artifacts(&Input::New(Root), &Outcome.Value))
			.With_Scopes(&[
				"Element/Common/TypeScript/Generated/StateAuthority",
			])
			.With_Findings(&Outcome.Findings),
	)
	.Into_Result()
}

use crate::Constant::Identity::Domain_ID::Const as Domain_ID;
use crate::Constant::Identity::Generator::Const as Generator;
use crate::Constant::Identity::Regen::Const as Regen;
use crate::Constant::Identity::Version::Const as Version;
use crate::Domain::Struct::Struct as Domain;
use crate::Model::Input::Struct::Struct as Input;
use crate::Render::Artifacts::Fn as Artifacts;
