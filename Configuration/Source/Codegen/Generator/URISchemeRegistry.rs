//! # Codegen::Generator::URISchemeRegistry: project the URI-scheme policy table to Rust and TypeScript
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: validate
//!   `Common::URI::Scheme::Table::Rows`, render the typed Rust projection
//!   `Element/Common/Configuration/Source/Generated/URISchemeRegistry.rs`,
//!   render the TypeScript projection
//!   `Element/Common/TypeScript/Generated/URISchemeRegistry.ts`, write each
//!   only when its bytes differ and `DryRun` is false, and return whether any
//!   file changed.
//! - `MUST` derive every output from `Common::URI::Scheme::Table::Rows` and
//!   `Common::URI::Scheme::Validate::Table` (mechanism: single table read and
//!   validation call).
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

	let RustText = Render_Rust(Rows);

	let TypeScriptText = Render_TypeScript(Rows);

	let Producer = "Maintain Codegen URISchemeRegistry";

	let RustPath =
		"Element/Common/Configuration/Source/Generated/URISchemeRegistry.rs";

	let TypeScriptPath =
		"Element/Common/TypeScript/Generated/URISchemeRegistry.ts";

	let mut Changed = Emit::Write::Fn(
		&LandRoot.join(RustPath),
		&RustText,
		Producer,
		DryRun,
		None,
	)?
	.Changed;

	Changed |= Emit::Write::Fn(
		&LandRoot.join(TypeScriptPath),
		&TypeScriptText,
		Producer,
		DryRun,
		None,
	)?
	.Changed;

	Ok(Changed)
}

fn Render_Rust(Rows:&[Common::URI::Scheme::Row::Row]) -> String {
	let mut Out = String::from(
		"//! # URISchemeRegistry: generated URI-scheme constants\n//!\n//! Projected from `Common::URI::Scheme::Table` by `Maintain Codegen URISchemeRegistry`;\n//! consume through `Common::Generated::URISchemeRegistry`. Do not edit by hand.\n\n",
	);

	for Each in Rows {
		Out.push_str(&format!(
			"/// `{}` ({}) owned by {}.\npub const {}:&str = {:?};\n\n",
			Each.Scheme,
			format!("{:?}", Each.Family),
			Each.Owner,
			Each.Symbol,
			Each.Scheme
		));
	}

	Out.push_str(&format!(
		"/// Number of URI-scheme rows.\npub const Count:usize = {};\n",
		Rows.len()
	));

	Out
}

const TypeScriptPreamble:&str = r#"/**
 * # URISchemeRegistry: generated URI-scheme, authority/path, handler and origin policy table
 *
 * Projected from `Common::URI::Scheme::Table` by `Maintain Codegen URISchemeRegistry`.
 * Do not edit by hand.
 */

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

const TypeScriptSuffix:&str = r#"];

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

export const IsURISchemeSyntax = (Scheme: string): boolean =>
	/^[A-Za-z][A-Za-z0-9+.-]*$/.test(Scheme);

export const IsWebviewReservedScheme = (Scheme: string): boolean =>
	FindExact(Scheme.toLowerCase())?.Reserved === true;

export const IsExternalOpenScheme = (Scheme: string): boolean =>
	FindExact(Scheme.toLowerCase())?.Capabilities.includes("ExternalOpen") ===
	true;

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

fn Render_TypeScript(Rows:&[Common::URI::Scheme::Row::Row]) -> String {
	let mut Out = String::from(TypeScriptPreamble);

	for Each in Rows {
		let Capabilities = Each
			.Capabilities
			.iter()
			.map(|Capability| format!("{:?}", Capability))
			.collect::<Vec<_>>()
			.join(", ");

		let Origins = Each
			.Origins
			.iter()
			.map(|Origin| format!("{:?}", Origin))
			.collect::<Vec<_>>()
			.join(", ");

		Out.push_str(&format!(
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
		));
	}

	Out.push_str(TypeScriptSuffix);

	Out
}

use std::path::Path;

use crate::{
	Codegen::Engine::Emit,
	Runtime::Error::{Enum, Result::Type},
};
