//! # KnowledgeDCE::Parse: the authored TypeScript facts read through OXC
//!
//! ## Contract
//!
//! - `Overlays`: read `Overlays.ts` into overlay name -> tier deltas and
//!   `ProductFlavor`.
//! - `Pins`: read the `new Set([...])` literal in `_IsMountainOwnedRoute.ts`
//!   into the sorted Mountain-owned prefix pins.
//! - `ShimLevels`: read the `type Type = "..." | ...` union in `ShimLevel.ts`.
//! - `MUST` parse through the shared `Syntactic::TypeScript::Parse::File`
//!   boundary, never a regex or a local `oxc_parser::Parser::new`.
//!
//! ## Limits
//!
//! - Returns an empty result when the source does not parse or the expected
//!   declaration is absent; the plan invariants then report the missing facts.
//! - Reads only the authored TypeScript facts that have no Rust source table
//!   yet; generated mirrors (Tier, ChannelRouteMap, Channel) and the profile
//!   descriptors are read from their Rust owners in `Ingest`.

use bbtree::unsync::BBTreeMap;
use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{
		Argument,
		ArrayExpressionElement,
		Expression,
		ObjectPropertyKind,
		PropertyKey,
		Statement,
		TSLiteral,
		TSType,
	},
	Parser::ParserReturn,
};

use super::Values::Overlay;

/// Parse one source through the shared OXC boundary; `None` when it has errors.
fn Parsed<'a>(
	Allocator: &'a Allocator,

	Text: &'a str,

	Name: &str,
) -> Option<ParserReturn<'a>> {
	let Parsed = Syntactic::TypeScript::Parse::File::Fn(Allocator, Text, Name);

	match Parsed.diagnostics.is_empty() {
		true => Some(Parsed),

		false => None,
	}
}

/// The string name of an object-literal property key.
fn Key_Name(Key: &PropertyKey) -> Option<String> {
	match Key {
		PropertyKey::StaticIdentifier(ID) => Some(ID.name.as_str().to_string()),

		PropertyKey::StaticStringLiteral(Literal) => {
			Some(Literal.value.as_str().unwrap_or_default().to_string())
		},

		_ => None,
	}
}

/// The value of a string-literal expression.
fn String_Value(Value: &Expression) -> Option<String> {
	match Value {
		Expression::StringLiteral(Literal) => {
			Some(Literal.value.as_str().unwrap_or_default().to_string())
		},

		Expression::ParenthesizedExpression(Inner) => {
			String_Value(&Inner.expression)
		},

		_ => None,
	}
}

/// Parse the flavor overlays from `Overlays.ts`: `{ <Name>: { Tiers: {...},
/// ProductFlavor: "..." | null } }`.
pub fn Overlays(Text: &str) -> BBTreeMap<String, Overlay> {
	let Allocator = Allocator::default();

	let Some(Parsed) = Parsed(&Allocator, Text, "Overlays.ts") else {
		return BBTreeMap::new();
	};

	let mut Out: BBTreeMap<String, Overlay> = BBTreeMap::new();

	for Statement in &Parsed.program.body {
		let Statement::VariableDeclaration(Decl) = Statement else {
			continue;
		};

		for Declarator in &Decl.declarations {
			let Some(Expression::ObjectExpression(Object)) = &Declarator.init
			else {
				continue;
			};

			for Property in &Object.properties {
				let ObjectPropertyKind::ObjectProperty(Property) = Property
				else {
					continue;
				};

				let Some(Key) = Key_Name(&Property.key) else {
					continue;
				};

				let Expression::ObjectExpression(Row) = &Property.value else {
					continue;
				};

				let mut Tiers: BBTreeMap<String, String> = BBTreeMap::new();

				let mut ProductFlavor: Option<String> = None;

				for RowProperty in &Row.properties {
					let ObjectPropertyKind::ObjectProperty(RowProperty) =
						RowProperty
					else {
						continue;
					};

					let Some(RowKey) = Key_Name(&RowProperty.key) else {
						continue;
					};

					match RowKey.as_str() {
						"Tiers" => {
							let Expression::ObjectExpression(TiersObject) =
								&RowProperty.value
							else {
								continue;
							};

							for TierProperty in &TiersObject.properties {
								let ObjectPropertyKind::ObjectProperty(
									TierProperty,
								) = TierProperty
								else {
									continue;
								};

								let (Some(Capability), Some(Value)) = (
									Key_Name(&TierProperty.key),
									String_Value(&TierProperty.value),
								) else {
									continue;
								};

								Tiers.insert(Capability, Value);
							}
						},

						"ProductFlavor" => {
							ProductFlavor = String_Value(&RowProperty.value);
						},

						_ => {},
					}
				}

				Out.insert(Key, Overlay { Tiers, ProductFlavor });
			}
		}
	}

	Out
}

/// Parse the Mountain-owned prefix pins from `_IsMountainOwnedRoute.ts`.
pub fn Pins(Text: &str) -> Vec<String> {
	let Allocator = Allocator::default();

	let Some(Parsed) = Parsed(&Allocator, Text, "_IsMountainOwnedRoute.ts")
	else {
		return Vec::new();
	};

	let mut Out: Vec<String> = Vec::new();

	for Statement in &Parsed.program.body {
		let Statement::VariableDeclaration(Decl) = Statement else {
			continue;
		};

		for Declarator in &Decl.declarations {
			let Some(Expression::NewExpression(New)) = &Declarator.init else {
				continue;
			};

			let Expression::Identifier(Callee) = &New.callee else {
				continue;
			};

			if Callee.name.as_str() != "Set" {
				continue;
			}

			let Some(Argument::ArrayExpression(Array)) = New.arguments.first()
			else {
				continue;
			};

			for Element in &Array.elements {
				if let ArrayExpressionElement::StringLiteral(Literal) = Element
				{
					Out.push(
						Literal.value.as_str().unwrap_or_default().to_string(),
					);
				}
			}
		}
	}

	Out.sort();

	Out
}

/// Parse the allowed shim levels from `Shim/Type/ShimLevel.ts`.
pub fn ShimLevels(Text: &str) -> Vec<String> {
	let Allocator = Allocator::default();

	let Some(Parsed) = Parsed(&Allocator, Text, "ShimLevel.ts") else {
		return Vec::new();
	};

	let mut Out: Vec<String> = Vec::new();

	for Statement in &Parsed.program.body {
		let Statement::TSTypeAliasDeclaration(Decl) = Statement else {
			continue;
		};

		if Decl.id.name.as_str() != "Type" {
			continue;
		}

		let TSType::TSUnionType(Union) = &Decl.type_annotation else {
			continue;
		};

		for Each in &Union.types {
			if let TSType::TSLiteralType(Literal) = Each {
				if let TSLiteral::StringLiteral(Value) = &Literal.literal {
					Out.push(
						Value.value.as_str().unwrap_or_default().to_string(),
					);
				}
			}
		}
	}

	Out
}
