//! # Codegen::Generator::URISchemeRegistry: project the URI-scheme policy table to Rust and TypeScript
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: validate
//!   `Common::URI::Scheme::Table::Rows`, render the typed Rust projection
//!   `Element/Common/Configuration/Source/Generated/URISchemeRegistry.rs`,
//!   render the TypeScript projection
//!   `Element/Common/TypeScript/Generated/URISchemeRegistry.ts`, render the
//!   compact scheme-symbol and policy-predicate module
//!   `Element/Common/TypeScript/Generated/URISchemeRegistry/Constants.ts`
//!   re-exported by that projection, write each only when its bytes differ and
//!   `DryRun` is false, and return whether any file changed.
//! - `MUST` derive every output from `Common::URI::Scheme::Table::Rows` and
//!   `Common::URI::Scheme::Validate::Table` (mechanism: single table read and
//!   validation call).
//! - Each projection probes the shared `Hosted::Stage::Cache` through
//!   `Output::Batch::Bytes`/`Emit::Skip::Begin` with the canonical
//!   URI-scheme-row material, renderer identity and producer before rendering; a
//!   hit whose existing output still has its recorded SHA-256 skips rendering
//!   and writing, missed outputs render concurrently on the bounded ordered
//!   pool, then write through the one write stage in declaration order and
//!   record their pre-render markers on a real run.
//! - Refuses an invalid table or a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not resolve runtime provider handles; `Common::URI::Scheme::Resolve`
//!   and the generated TypeScript helpers own lookup and policy checks.

/// Emit the Rust and TypeScript URI-scheme registry projections.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Rows = Common::URI::Scheme::Table::Rows;

	Common::URI::Scheme::Validate::Table(Rows).map_err(|Cause| {
		Enum::Manifest(format!("URI-scheme table: {Cause:?}"))
	})?;

	let Producer = "Maintain Codegen URISchemeRegistry";

	let Material = Emit::Skip::Digest_Rows("uri-scheme", Rows);

	::CodegenOutput::Output::Batch::Bytes(
		LandRoot,
		DryRun,
		vec![
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(
					"Element/Common/Configuration/Source/Generated/URISchemeRegistry.rs",
				),
				Producer,
				Renderer: "Codegen::Generator::URISchemeRegistry::RenderRust/1",
				Material: Material.clone(),
				Render: Box::new(move || Ok(Render_Rust(Rows).into_bytes())),
			},
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot
					.join("Element/Common/TypeScript/Generated/URISchemeRegistry.ts"),
				Producer,
				Renderer: "Codegen::Generator::URISchemeRegistry::RenderTypeScript/1",
				Material: Material.clone(),
				Render: Box::new(move || {
					Ok(Render_TypeScript(Rows).into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(
					"Element/Common/TypeScript/Generated/URISchemeRegistry/Constants.ts",
				),
				Producer,
				Renderer: "Codegen::Generator::URISchemeRegistry::RenderTypeScriptConstants/1",
				Material,
				Render: Box::new(move || {
					Ok(Render_TypeScript_Constants(Rows).into_bytes())
				}),
			},
		],
	)
}

fn Render_Rust(Rows:&[Common::URI::Scheme::Row::Row]) -> String {
	let mut Out = String::from(
		"//! # URISchemeRegistry: generated URI-scheme constants\n//!\n//! Projected from `Common::URI::Scheme::Table` by `Maintain Codegen URISchemeRegistry`;\n//! consume through `Common::Generated::URISchemeRegistry`. Do not edit by hand.\n\n",
	);

	for Each in Rows {
		let _ = write!(
			Out,
			"/// `{}` ({}) owned by {}.\npub const {}:&str = {:?};\n\n",
			Each.Scheme,
			format!("{:?}", Each.Family),
			Each.Owner,
			Each.Symbol,
			Each.Scheme
		);
	}

	let _ = write!(
		Out,
		"/// Number of URI-scheme rows.\npub const Count:usize = {};\n",
		Rows.len()
	);

	Out
}

fn Render_TypeScript(Rows:&[Common::URI::Scheme::Row::Row]) -> String {
	let mut Out = String::from({
		let Eliminated:&str = r#"/**
 * # URISchemeRegistry: generated URI-scheme, authority/path, handler and origin policy table
 *
 * Projected from `Common::URI::Scheme::Table` by `Maintain Codegen URISchemeRegistry`.
 * Do not edit by hand. The scheme symbol constants and compact policy predicate sets live in
 * `URISchemeRegistry/Constants.ts` and are re-exported here for existing consumers.
 */

export * from "./URISchemeRegistry/Constants.js";

export type URISchemeFamily =
	| "File"
	| "Untitled"
	| "Sky"
	| "Cocoon"
	| "VSCode"
	| "Webview"
	| "External"
	| "Product"
	| "Custom";

export type URISchemeMatch = "Exact" | "Prefix" | "Fallback";

export type URISchemeAuthority = "Forbidden" | "Optional" | "Required";

export type URISchemePath = "Any" | "Absolute" | "Opaque";

export type URISchemeCapability =
	| "Read"
	| "Write"
	| "Hierarchical"
	| "Document"
	| "ExternalOpen"
	| "WebviewHost"
	| "WebviewResource"
	| "WebviewAsset"
	| "WebviewInternal"
	| "DeepLink"
	| "Channel"
	| "ExtensionOwned";

export type URISchemeOrigin = "extHost" | "wind" | "mountain" | "test" | "native";

export type URISchemeNavigation = "Allow" | "LoopbackOnly" | "CustomRegistered";

export interface URISchemeRow {
	readonly Scheme: string;

	readonly Symbol: string;

	readonly Family: URISchemeFamily;

	readonly Match: URISchemeMatch;

	readonly Authority: URISchemeAuthority;

	readonly Path: URISchemePath;

	readonly Owner: string;

	readonly Capabilities: readonly URISchemeCapability[];

	readonly Origins: readonly URISchemeOrigin[];

	readonly Navigation: URISchemeNavigation;

	readonly Reserved: boolean;

	readonly Docs: string;
}

export const URISchemes: readonly URISchemeRow[] = [
"#;
		Eliminated
	});

	for Each in Rows {
		let Capabilities = Each
			.Capabilities
			.iter()
			.map(|Capability| format!("\"{:?}\"", Capability))
			.collect::<Vec<_>>()
			.join(", ");

		let Origins = Each
			.Origins
			.iter()
			.map(|Origin| format!("{:?}", Origin))
			.collect::<Vec<_>>()
			.join(", ");

		let _ = write!(
			Out,
			"\t{{ Scheme: {:?}, Symbol: {:?}, Family: {:?}, Match: {:?}, Authority: {:?}, Path: {:?}, Owner: {:?}, Capabilities: [{}], Origins: [{}], Navigation: {:?}, Reserved: {}, Docs: {:?} }},\n",
			Each.Scheme,
			Each.Symbol,
			format!("{:?}", Each.Family),
			format!("{:?}", Each.Match),
			format!("{:?}", Each.Authority),
			format!("{:?}", Each.Path),
			Each.Owner,
			Capabilities,
			Origins,
			format!("{:?}", Each.Navigation),
			Each.Reserved,
			Each.Docs
		);
	}

	Out.push_str({
		let Eliminated:&str = r#"];

const FindExact = (Scheme: string): URISchemeRow | undefined =>
	URISchemes.find(
		(Each) => Each.Match === "Exact" && Each.Scheme === Scheme,
	);

const FindPrefix = (Scheme: string): URISchemeRow | undefined =>
	URISchemes.find(
		(Each) =>
			Each.Match === "Prefix" &&
			Each.Scheme.endsWith("*") &&
			Scheme.startsWith(Each.Scheme.slice(0, -1)),
	);

const FindFallback = (): URISchemeRow =>
	URISchemes.find((Each) => Each.Match === "Fallback") as URISchemeRow;

export const FindURISchemeRow = (Scheme: string): URISchemeRow => {
	const Lower = Scheme.toLowerCase();

	return FindExact(Lower) ?? FindPrefix(Lower) ?? FindFallback();
};

export const URISchemeOriginAllows = (
	Scheme: string,
	Origin: URISchemeOrigin,
): boolean => FindURISchemeRow(Scheme).Origins.includes(Origin);

export const URISchemeNavigationAllows = (
	Scheme: string,
	Host: string | undefined,
	CustomProtocols: readonly string[],
): boolean => {
	const Normalized = Scheme.toLowerCase();

	const Row = FindURISchemeRow(Normalized);

	if (Row.Navigation === "Allow") return true;

	if (Row.Navigation === "LoopbackOnly") {
		return Host === "localhost" || Host === "127.0.0.1" || Host === "::1";
	}

	return CustomProtocols.includes(Normalized);
};

export const ValidateURISchemeAuthorityPath = (
	Scheme: string,
	Authority: string,
	Path: string,
): boolean => {
	const Row = FindURISchemeRow(Scheme);

	if (Row.Authority === "Required" && Authority.length === 0) return false;

	if (Row.Authority === "Forbidden" && Authority.length > 0) return false;

	if (Row.Path === "Absolute") {
		return Path.startsWith("/") || /^[A-Za-z]:[\\/]/.test(Path);
	}

	if (Row.Path === "Opaque") {
		return Path.length > 0 && !Path.startsWith("/");
	}

	return true;
};
"#;
		Eliminated
	});

	Out
}

/// Render the compact scheme-symbol constants and policy predicate module.
fn Render_TypeScript_Constants(
	Rows:&[Common::URI::Scheme::Row::Row],
) -> String {
	let mut Out = String::from(
		"/**\n * # URISchemeRegistry/Constants: generated URI-scheme symbols and compact policy sets\n *\n * Projected from `Common::URI::Scheme::Table` by `Maintain Codegen URISchemeRegistry`.\n * Do not edit by hand. The main `URISchemeRegistry.ts` projection re-exports this\n * module so existing consumers keep one import path; constant-only and predicate\n * consumers import this compact module directly.\n */\n\n",
	);

	for Each in Rows {
		let _ = write!(
			Out,
			"export const {} = {:?};\n\n",
			Each.Symbol, Each.Scheme
		);
	}

	Out.push_str("export const ExternalOpenSchemes: readonly string[] = [\n");

	for Each in Rows {
		if Each.Match == Common::URI::Scheme::Row::Match::Exact
			&& Each.Capabilities.iter().any(|Capability| {
				*Capability
					== Common::URI::Scheme::Capability::Enum::ExternalOpen
			}) {
			let _ = write!(Out, "\t{:?},\n", Each.Scheme);
		}
	}

	Out.push_str("];\n\n");

	Out.push_str("export const ReservedSchemes: readonly string[] = [\n");

	for Each in Rows {
		if Each.Match == Common::URI::Scheme::Row::Match::Exact && Each.Reserved
		{
			let _ = write!(Out, "\t{:?},\n", Each.Scheme);
		}
	}

	Out.push_str("];\n\n");

	Out.push_str("export const IsURISchemeSyntax = (Scheme: string): boolean =>\n\t/^[A-Za-z][A-Za-z0-9+.-]*$/.test(Scheme);\n\n");

	Out.push_str("export const IsWebviewReservedScheme = (Scheme: string): boolean =>\n\tReservedSchemes.includes(Scheme.toLowerCase());\n\n");

	Out.push_str("export const IsExternalOpenScheme = (Scheme: string): boolean =>\n\tExternalOpenSchemes.includes(Scheme.toLowerCase());\n\n");

	Out
}

use std::{fmt::Write as _, path::Path};

use ::Generator::{
	Codegen::Engine::Emit,
	Runtime::Error::{Enum, Result::Type},
};
