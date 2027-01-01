//! # Test::GenerationEffect::Support::Echo::ImplKind: A minimal artifact kind that echoes its model into a comment.

impl Artifact::Kind::ArtifactKindTrait for super::SupportEchoRow {
	type Input = String;

	type Plan = String;

	fn Plan(&self, Input: &String) -> Result<String, String> {
		Ok(Input.clone())
	}

	fn Model(&self, Plan: &String) -> Result<String, String> {
		Ok(format!("model:{Plan}"))
	}

	fn Render(
		&self,

		_Plan: &String,

		Model: &str,

		_Current: &str,
	) -> Result<String, String> {
		Ok(format!("// {Model}\n"))
	}

	fn Verify(&self, _Plan: &String, _Text: &str) -> Result<(), String> {
		Ok(())
	}

	fn Target(&self, Plan: &String) -> String { Plan.clone() }

	fn Producer(&self) -> &'static str { "Echo" }
}

use Store::Build::Generation::Artifact;
