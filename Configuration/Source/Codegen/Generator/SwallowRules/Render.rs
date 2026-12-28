//! # Codegen::Generator::SwallowRules::Render: render the TypeScript module text
//!
//! ## Contract
//!
//! - `Fn(Providers:&[Store::Inventory::Provider::Type]) -> Result<String,
//!   String>`: patch the authored `SwallowRules.ts` skeleton's `Rules` array
//!   through the TypeScript machine with one typed inline object per
//!   `Store::Inventory::Provider::Swallow_Rules::Fn` row.
//! - Refuses the TypeScript parse or round-trip as a plain `String`.
//!
//! ## Limits
//!
//! - Does not validate the providers; `Fn::Fn` owns that loop.
//! - Does not write or compare the file.

/// Render the TypeScript module text from the provider rows.
///
/// # Errors
///
/// Returns the TypeScript parse or round-trip refusal.
pub fn Fn(
	Providers:&[Store::Inventory::Provider::Type],
) -> Result<String, String> {

	let Patches:[(String, Syntactic::TypeScript::Model::Value::Enum); 1] = [(
		"Rules".to_string(),

		Syntactic::TypeScript::Model::Value::Enum::Array_Inline({
			let Eliminated: Vec<Syntactic::TypeScript::Model::Value::Enum> = Store::Inventory::Provider::Swallow_Rules::Fn(Providers)
			.into_iter()
			.map(|(Pattern, Action, Redirect)| {
				Syntactic::TypeScript::Model::Value::Enum::InlineObject(vec![
					("pattern".to_string(), Syntactic::TypeScript::Model::Value::Enum::String(Pattern)),

					("action".to_string(), Syntactic::TypeScript::Model::Value::Enum::String(Action)),

					("redirectTo".to_string(), Syntactic::TypeScript::Model::Value::Enum::String(Redirect)),
				])
			})
			.collect();

			Eliminated
		}),
	)];

	Syntactic::TypeScript::Machine::Entry::Run::Fn(
		super::Constants::Skeleton::Const,

		&Patches,
	)
}
