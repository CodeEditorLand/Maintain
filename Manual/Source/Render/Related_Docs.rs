//! # Manual::Render::Related_Docs: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Related_Docs` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Prefix: &str) -> Vec<String> {
	let Docs = format!("{Prefix}../");

	vec![
		format!("- [Building]({Docs}GitHub/Building.md)"),
		format!("- [Build matrix]({Docs}GitHub/BuildMatrix.md)"),
		format!("- [Build pipeline]({Docs}GitHub/BuildPipeline.md)"),
		format!(
			"- [Environment variables]({Docs}GitHub/EnvironmentVariables.md)"
		),
		format!("- [Documentation index]({Docs}INDEX.md)"),
	]
}
