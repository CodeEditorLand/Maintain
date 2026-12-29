//! # Codegen::Generator::Reverse::RenderProtocol: render the typed ExtHost protocol projection
//!
//! ## Contract
//!
//! - `Fn(Protocol:&Project::Protocol::Struct) -> Type<String>`: render the
//!   typed `ReverseProtocolProxyRow`, `ReverseProtocolShapeRow`,
//!   `ReverseProtocolProxies` and `ReverseProtocolShapes` projection from the
//!   derived ExtHost protocol projection and validate the emitted TypeScript
//!   through `Codegen::Engine::Table::Validate`.
//! - `MUST` render rows in the deterministic order the derivation produced and
//!   never re-filter, re-order or de-duplicate them (mechanism: one pass over
//!   the projection).
//! - Refuses invalid TypeScript as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Renders only the ExtHost proxy rows and `$` method names; MainThread
//!   shapes, signatures, holes and inherited members stay out of the
//!   projection.

/// Render the typed ExtHost protocol projection.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the emitted TypeScript does not parse or
/// type-check.
pub fn Fn(Protocol:&Projection) -> Type<String> {
	let mut Out = String::new();

	Out.push_str(
		"// Source facts: Target/Knowledge.redb#Store::Contract::Proxy and Target/Knowledge.redb#Store::Contract::Schema\n",
	);

	Out.push_str(
		"// Do not edit by hand; edit the Reverse generator and run `Maintain Codegen Reverse`.\n\n",
	);

	Out.push_str("export interface ReverseProtocolProxyRow {\n");

	Out.push_str("\treadonly ID: string;\n\n");

	Out.push_str("\treadonly Interface: string;\n");

	Out.push_str("}\n\n");

	Out.push_str("export interface ReverseProtocolShapeRow {\n");

	Out.push_str("\treadonly Name: string;\n\n");

	Out.push_str("\treadonly Methods: readonly string[];\n");

	Out.push_str("}\n\n");

	Out.push_str(
		"export const ReverseProtocolProxies: readonly ReverseProtocolProxyRow[] = [\n",
	);

	for Row in &Protocol.Proxies {
		Out.push_str("\t{\n");

		let _ = write!(Out, "\t\t\"ID\": \"{}\",\n", Row.ID);

		let _ = write!(Out, "\t\t\"Interface\": \"{}\"\n", Row.Interface);

		Out.push_str("\t},\n");
	}

	Out.push_str("] as const;\n\n");

	Out.push_str(
		"export const ReverseProtocolShapes: readonly ReverseProtocolShapeRow[] = [\n",
	);

	for Row in &Protocol.Shapes {
		Out.push_str("\t{\n");

		let _ = write!(Out, "\t\t\"Name\": \"{}\",\n", Row.Name);

		Out.push_str("\t\t\"Methods\": [\n");

		for (Index, Method) in Row.Methods.iter().enumerate() {
			let Comma = match Index + 1 < Row.Methods.len() {
				true => ",",

				false => "",
			};

			let _ = write!(Out, "\t\t\t\"{Method}\"{Comma}\n");
		}

		Out.push_str("\t\t]\n");

		Out.push_str("\t},\n");
	}

	Out.push_str("] as const;\n");

	::Generator::Codegen::Engine::Table::Validate::Fn("ReverseProtocol", &Out)
}

use std::fmt::Write as _;

use ::Derive::Reverse::Project::Protocol::Struct::Struct as Projection;
use ::Generator::Runtime::Error::Result::Type;
