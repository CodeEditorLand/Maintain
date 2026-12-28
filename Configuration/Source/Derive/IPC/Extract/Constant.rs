//! # Derive::IPC::Extract::Constant: The string literal one declarator binds, when it is the selected name.
//!
//! ## Contract
//!
//! - `Fn`: The string literal one declarator binds, when it is the selected
//!   name.
//!
//! ## Limits
//!
//! - One leaf of `Derive::IPC::Extract`; the parent module owns the shared
//!   contract.

/// The string literal one declarator binds, when it is the selected name.
pub(crate) fn Fn(
	Declaration:&ast::VariableDeclaration<'_>,

	Name:&str,
) -> Result<Option<String>, Vec<String>> {

	for Each in &Declaration.declarations {
		match (match &Each.id {
			ast::BindingPattern::BindingIdentifier(Identifier) => {
				Identifier.name.as_str()
			},

			_ => continue,
		}) == Name
		{
			true => {
				return Ok(Some(match &Each.init {
					Some(ast::Expression::StringLiteral(Text)) => {
						M!(Text.value.as_str() |> Map(|Each| Each.to_string()) |> Default)
					},

					_ => {
						return Err(vec![format!(
							"constant `{Name}` has no string literal \
							 initialiser"
						)]);
					},
				}));
			},

			false => {},
		}
	}

	Ok(None)
}

use Syntactic::TypeScript::Oxc::Ast::ast;
