//! # CodegenReverse::Reverse::RenderPolicy: render the `RouteFacts` section
//!
//! ## Contract
//!
//! - `Fn(Rows:&[Route::Struct], Current:&str) -> Type<String>`: render the
//!   `RouteFacts` initialiser as a shared string pool over `Shape`/`Proxy` plus
//!   positional rows (`[Key, Kind, ShapeIndex, ProxyIndex]`) decoded at load,
//!   and splice only that initialiser span through
//!   `Syntactic::TypeScript::Rewrite::Fn::Fn`, so every authored policy section
//!   stays byte-identical. The exported `RouteFacts` name, declared type, row
//!   order and values are unchanged.
//! - Refuses a policy text that does not parse or does not carry a `RouteFacts`
//!   declaration with an initialiser.
//!
//! ## Limits
//!
//! - Replaces only the `RouteFacts` initialiser; the authored sections are left
//!   untouched.

/// Render the `RouteFacts` section through the AST-located source rewrite.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the policy text does not parse, does not
/// carry a `RouteFacts` declaration with an initialiser, or the rewritten
/// module does not round-trip.
pub fn Fn(Rows:&[Route], Current:&str) -> ErrorResultType<String> {

	let mut Pool:Vec<String> = Vec::new();

	let mut Pool_Index:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Indexed:Vec<(&str, u8, usize, usize)> =
		Vec::with_capacity(Rows.len());

	for Row in Rows {
		let Shape = Intern(&mut Pool, &mut Pool_Index, &Row.Shape);

		let Proxy = Intern(&mut Pool, &mut Pool_Index, &Row.Proxy);

		let Kind = if Row.Kind == "Notification" { 0 } else { 1 };

		Indexed.push((Row.Key.as_str(), Kind, Shape, Proxy));
	}

	let Values:Vec<String> = ::Runtime::Pool::Ordered::Fn::Fn(
		&Indexed,

		|Entry:&(&str, u8, usize, usize)| -> ErrorResultType<String> {
			let (Key, Kind, Shape, Proxy) = *Entry;

			Ok(format!(
				"\t[{}, {}, {}, {}],",

				Quote(Key),

				Kind,

				Shape,

				Proxy,
			))
		},
	)?;

	let Pool_Lines:Vec<String> =
		Pool.iter().map(|Each| format!("\t{},", Quote(Each))).collect();

	let Initializer = format!(
		"((Strings: readonly string[]) => ([\n{}\n] as const).map(([Key, Kind, Shape, Proxy]) => ({{ Key, Kind: Kind === 0 ? \"Notification\" : \"Request\", Shape: Strings[Shape]!, Proxy: Strings[Proxy]! }})))([\n{}\n])",

		Values.join("\n"),

		Pool_Lines.join("\n"),
	);

	let Rewritten = Syntactic::TypeScript::Rewrite::Fn::Fn(
		Current,

		"ReversePolicy.ts",

		|Program, Edits| {
			let Span = Find_RouteFacts(Program).ok_or_else(|| {
				Syntactic::TypeScript::Rewrite::Fault::RewriteFaultEnum::Missing(
					"RouteFacts initializer".to_string(),
				)
			})?;

			Edits.Replace(Span, Initializer.clone())
		},
	)
	.map_err(|Each| RuntimeErrorEnum::Manifest(format!("reverse: {Each}")))?;

	Ok(Rewritten)
}

/// Locate the initialiser span of the `RouteFacts` declaration.
fn Find_RouteFacts(
	Program:&Syntactic::TypeScript::Oxc::Ast::ast::Program<'_>,
) -> Option<Syntactic::TypeScript::Oxc::Span> {

	for Statement in &Program.body {
		let Declaration = match Statement {
			Syntactic::TypeScript::Oxc::Ast::ast::Statement::VariableDeclaration(
				Value,
			) => Some(Value),

			Syntactic::TypeScript::Oxc::Ast::ast::Statement::ExportDeclaration(
				Export,
			) => match &Export.declaration {
				Syntactic::TypeScript::Oxc::Ast::ast::Declaration::VariableDeclaration(
					Value,
				) => Some(Value),

				_ => None,
			},

			_ => None,
		};

		let Some(Declaration) = Declaration else {
			continue;
		};

		for Declarator in &Declaration.declarations {
			let Name = match &Declarator.id {
				Syntactic::TypeScript::Oxc::Ast::ast::BindingPattern::BindingIdentifier(
					Identifier,
				) => Identifier.name.as_str(),

				_ => continue,
			};

			if Name != "RouteFacts" {
				continue;
			}

			return Declarator.init.as_ref().map(|Each| Each.span());
		}
	}

	None
}

/// Intern one string in the shared pool, returning its index.
fn Intern(
	Pool:&mut Vec<String>,

	Index:&mut BBTreeMap<String, usize>,

	Text:&str,
) -> usize {

	if let Some(At) = Index.get(Text) {
		return *At;
	}

	let At = Pool.len();

	Pool.push(Text.to_string());

	Index.insert(Text.to_string(), At);

	At
}

/// Quote one string as a JSON/TypeScript string literal.
fn Quote(Text:&str) -> String {

	serde_json::to_string(Text).unwrap_or_else(|_| "\"\"".to_string())
}

use bbtree::unsync::BBTreeMap;

use Syntactic::TypeScript::Oxc::GetSpan;

use ::DeriveReverse::Reverse::Project::Route::Struct::ProjectRoute as Route;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
