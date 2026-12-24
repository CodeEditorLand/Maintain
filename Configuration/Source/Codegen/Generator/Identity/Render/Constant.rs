//! # Codegen::Generator::Identity::Render::Constant: one documented `export const` section
//!
//! ## Contract
//!
//! - `Fn(Comment:&str, Name:&str, Type:Option<&str>, Value:Value) -> Section`:
//!   one documented `export const` declaration section.

use Syntactic::TypeScript::Model::{Kind, Patch, Section, Value};

/// One documented `export const` declaration section.
pub fn Fn(
	Comment:&str,

	Name:&str,

	Type:Option<&str>,

	Value:Value,
) -> Section {
	Section::Declaration(Patch {
		Name:Name.to_string(),
		Value,
		Kind:Kind::Const,
		Export:true,
		Doc:Some(format!("/** {Comment} */")),
		Type:Type.map(|Each| Each.to_string()),
		Members:Vec::new(),
	})
}
