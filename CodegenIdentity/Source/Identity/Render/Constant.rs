//! # CodegenIdentity::Identity::Render::Constant: one documented `export const` section
//!
//! ## Contract
//!
//! - `Fn(Comment:&str, Name:&str, Type:Option<&str>, Value:Value) -> Section`:
//!   one documented `export const` declaration section.

/// One documented `export const` declaration section.
pub fn Fn(
	Comment: &str,

	Name: &str,

	Type: Option<&str>,

	Value: Value,
) -> Section {
	Section::Declaration(New_Patch(Patch_Body {
		Name: Name.to_string(),
		Value,
		Kind: Kind::Const,
		Export: true,
		Doc: Some(format!("/** {Comment} */")),
		Type: Type.map(|Each| Each.to_string()),
		Members: Vec::new(),
	}))
}

use Syntactic::TypeScript::Model::{
	Declare::{
		Kind::DeclareKindEnum as Kind,
		Patch::{Body as Patch_Body, New as New_Patch},
	},
	Module::Section::ModuleSection as Section,
	Value::ModelValueEnum as Value,
};
