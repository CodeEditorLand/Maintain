//! # Test::TypeScriptValidation::Support::Checked::ImplKind: A minimal artifact kind whose Verify state runs the shared tsrs gate.

impl Artifact::Kind::ArtifactKindTrait for super::SupportChecked {
	type Input = (String, String);

	type Plan = (String, String);

	fn Plan(&self, Input: &Self::Input) -> Result<Self::Plan, String> {
		Ok(Input.clone())
	}

	fn Model(&self, Plan: &Self::Plan) -> Result<String, String> {
		Ok(Plan.1.clone())
	}

	fn Render(
		&self,

		_Plan: &Self::Plan,

		Model: &str,

		_Current: &str,
	) -> Result<String, String> {
		Ok(Model.to_string())
	}

	fn Verify(&self, Plan: &Self::Plan, Text: &str) -> Result<(), String> {
		Validate::Gate::Fn("Artifact", Text, Path::new(&Plan.0))
	}

	fn Target(&self, Plan: &Self::Plan) -> String { Plan.0.clone() }

	fn Producer(&self) -> &'static str { "Checked" }
}

use std::path::Path;

use Store::Build::Generation::Artifact;
use Syntactic::TypeScript::Validate;
