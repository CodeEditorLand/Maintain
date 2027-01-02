//! # StateAuthority::Render::Artifacts: build the generated artifact under the input root

/// Build the generated artifact under `Input.Root`.
pub fn Fn(
	Input: &Input,

	Output: &Output,
) -> Vec<Hosted::Derivation::Artifact> {
	vec![Hosted::Derivation::Artifact::New(
		Input.Root.join(TS_Artifact),
		TypeScript(Output),
	)]
}

use crate::Constant::Identity::TS_Artifact::Const as TS_Artifact;
use crate::Model::Input::Struct::Struct as Input;
use crate::Model::Report::Output::Struct::Struct as Output;
use crate::Render::TypeScript::Fn as TypeScript;
