//! # CodegenURISchemeRegistry::URISchemeRegistry: project the URI-scheme policy table to Rust and TypeScript
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: validate
//!   `Common::URI::Scheme::Table::Rows`, render the typed Rust projection
//!   `Element/Common/Configuration/Source/Generated/URISchemeRegistry.rs`,
//!   render the TypeScript projection
//!   `Element/Common/TypeScript/Generated/URISchemeRegistry.ts` as canonical
//!   `Container<URISchemeRowKind>` rows (Body, Kind, alias, Create, packed
//!   Decode returning a Container row and Body-reading find/policy helpers),
//!   render the
//!   compact scheme-symbol and policy-predicate module
//!   `Element/Common/TypeScript/Generated/URISchemeRegistry/Constants.ts`
//!   re-exported by that projection, write each only when its bytes differ and
//!   `DryRun` is false, and return whether any file changed.
//! - `MUST` derive every output from `Common::URI::Scheme::Table::Rows` and
//!   `Common::URI::Scheme::Validate::Table` (mechanism: single table read and
//!   validation call).
//! - Each projection probes the shared `Hosted::Stage::Cache` through
//!   `Output::Batch::Bytes`/`Emit::Skip::Begin` with the canonical
//!   URI-scheme-row material, renderer identity and producer before rendering;
//!   a hit whose existing output still has its recorded SHA-256 skips rendering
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
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let Rows = Common::URI::Scheme::Table::Rows;

	Common::URI::Scheme::Validate::Table(Rows).map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!("URI-scheme table: {Cause:?}"))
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
				At: LandRoot.join(
					"Element/Common/TypeScript/Generated/URISchemeRegistry.ts",
				),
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

fn Render_Rust(Rows: &[Common::URI::Scheme::Row::Row]) -> String {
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

fn Render_TypeScript(Rows: &[Common::URI::Scheme::Row::Row]) -> String {
	let mut Out = String::from({
		let Eliminated: &str = r#"/**
 * # URISchemeRegistry: generated URI-scheme, authority/path, handler and origin policy table
 *
 * Projected from `Common::URI::Scheme::Table` by `Maintain Codegen URISchemeRegistry`.
 * Do not edit by hand. Canonical `Container<URISchemeRowKind>` rows: NoticeID + Body.
 * The scheme symbol constants and compact policy predicate sets live in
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

export interface URISchemeBody {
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

export interface URISchemeRowKind extends Kind {
	readonly Body: URISchemeBody;
	readonly Name: "URISchemeRow";
	readonly Facets: NoFacets;
}

export type URISchemeRow = Container<URISchemeRowKind>;

export const CreateURISchemeRow = (NoticeID: NoticeID, Body: URISchemeBody, Slots: ContainerSlots<URISchemeRowKind> = {}): URISchemeRow => CreateContainer<URISchemeRowKind>(NoticeID, Body, Slots);

"#;
		format!("{}{}", Common::Generated::TS_Container_Import, Eliminated)
	});

	let mut Pool: Vec<String> = Vec::new();

	let mut Scheme_Index: Vec<u16> = Vec::new();

	let mut Symbol_Index: Vec<u16> = Vec::new();

	let mut Family_Index: Vec<u16> = Vec::new();

	let mut Match_Index: Vec<u16> = Vec::new();

	let mut Authority_Index: Vec<u16> = Vec::new();

	let mut Path_Index: Vec<u16> = Vec::new();

	let mut Owner_Index: Vec<u16> = Vec::new();

	let mut Capabilities_Index: Vec<Vec<u16>> = Vec::new();

	let mut Origins_Index: Vec<Vec<u16>> = Vec::new();

	let mut Navigation_Index: Vec<u16> = Vec::new();

	let mut Reserved_Index: Vec<u16> = Vec::new();

	let mut Docs_Index: Vec<u16> = Vec::new();

	for Each in Rows {
		Scheme_Index.push(Intern(&mut Pool, Each.Scheme));

		Symbol_Index.push(Intern(&mut Pool, Each.Symbol));

		Family_Index.push(Intern(&mut Pool, &format!("{:?}", Each.Family)));

		Match_Index.push(Intern(&mut Pool, &format!("{:?}", Each.Match)));

		Authority_Index
			.push(Intern(&mut Pool, &format!("{:?}", Each.Authority)));

		Path_Index.push(Intern(&mut Pool, &format!("{:?}", Each.Path)));

		Owner_Index.push(Intern(&mut Pool, Each.Owner));

		let mut Capability_Row: Vec<u16> = Vec::new();

		for Capability in Each.Capabilities.iter() {
			Capability_Row
				.push(Intern(&mut Pool, &format!("{:?}", Capability)));
		}

		Capabilities_Index.push(Capability_Row);

		let mut Origin_Row: Vec<u16> = Vec::new();

		for Origin in Each.Origins.iter() {
			Origin_Row.push(Intern(&mut Pool, &format!("{:?}", Origin)));
		}

		Origins_Index.push(Origin_Row);

		Navigation_Index
			.push(Intern(&mut Pool, &format!("{:?}", Each.Navigation)));

		Reserved_Index.push(if Each.Reserved { 1 } else { 0 });

		Docs_Index.push(Intern(&mut Pool, Each.Docs));
	}

	Out.push_str("const URISchemeStrings = [\n");

	for Value in &Pool {
		let _ = write!(Out, "\t{:?},\n", Value);
	}

	Out.push_str("] as const;\n\n");

	Out.push_str("const URISchemeRowsValues: readonly (readonly [number, number, number, number, number, number, number, readonly number[], readonly number[], number, 0 | 1, number])[] = [\n");

	for (Index, Each) in Rows.iter().enumerate() {
		let Capabilities: Vec<String> = Capabilities_Index[Index]
			.iter()
			.map(|One| One.to_string())
			.collect();

		let Origins: Vec<String> =
			Origins_Index[Index].iter().map(|One| One.to_string()).collect();

		let _ = write!(
			Out,
			"\t[{}, {}, {}, {}, {}, {}, {}, [{}], [{}], {}, {}, {}],\n",
			Scheme_Index[Index],
			Symbol_Index[Index],
			Family_Index[Index],
			Match_Index[Index],
			Authority_Index[Index],
			Path_Index[Index],
			Owner_Index[Index],
			Capabilities.join(", "),
			Origins.join(", "),
			Navigation_Index[Index],
			Reserved_Index[Index],
			Docs_Index[Index]
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("const DecodeURISchemeRow = (Values: readonly [number, number, number, number, number, number, number, readonly number[], readonly number[], number, 0 | 1, number]): URISchemeRow => {\n\tconst [Scheme, Symbol, Family, Match, Authority, Path, Owner, Capabilities, Origins, Navigation, Reserved, Docs] = Values;\n\n\tconst Body: URISchemeBody = {\n\t\tScheme: URISchemeStrings[Scheme]!,\n\t\tSymbol: URISchemeStrings[Symbol]!,\n\t\tFamily: URISchemeStrings[Family]! as URISchemeFamily,\n\t\tMatch: URISchemeStrings[Match]! as URISchemeMatch,\n\t\tAuthority: URISchemeStrings[Authority]! as URISchemeAuthority,\n\t\tPath: URISchemeStrings[Path]! as URISchemePath,\n\t\tOwner: URISchemeStrings[Owner]!,\n\t\tCapabilities: Capabilities.map((Each) => URISchemeStrings[Each]! as URISchemeCapability),\n\t\tOrigins: Origins.map((Each) => URISchemeStrings[Each]! as URISchemeOrigin),\n\t\tNavigation: URISchemeStrings[Navigation]! as URISchemeNavigation,\n\t\tReserved: Reserved === 1,\n\t\tDocs: URISchemeStrings[Docs]!,\n\t};\n\n\treturn CreateURISchemeRow(`URIScheme:${Body.Scheme}`, Body);\n};\n\nexport const URISchemes: readonly URISchemeRow[] = URISchemeRowsValues.map(DecodeURISchemeRow);\n\n");

	let mut Exact_Order: Vec<usize> = (0..Rows.len())
		.filter(|Index| format!("{:?}", Rows[*Index].Match) == "Exact")
		.collect();

	Exact_Order
		.sort_by(|Left, Right| Rows[*Left].Scheme.cmp(Rows[*Right].Scheme));

	let Prefix_Order: Vec<usize> = (0..Rows.len())
		.filter(|Index| format!("{:?}", Rows[*Index].Match) == "Prefix")
		.collect();

	let Fallback_Index = (0..Rows.len())
		.find(|Index| format!("{:?}", Rows[*Index].Match) == "Fallback")
		.unwrap_or(0);

	Out.push_str("const URISchemeExactOrder: readonly number[] = [\n");

	for Index in &Exact_Order {
		let _ = writeln!(Out, "\t{Index},");
	}

	Out.push_str("];\n\nconst URISchemePrefixOrder: readonly number[] = [\n");

	for Index in &Prefix_Order {
		let _ = writeln!(Out, "\t{Index},");
	}

	Out.push_str("];\n\n");

	let _ = writeln!(Out, "const URISchemeFallbackIndex = {Fallback_Index};\n");

	Out.push_str({
		let Eliminated:&str = r#"const FindExact = (Scheme: string): URISchemeRow | undefined => {
	let Low = 0;
	let High = URISchemeExactOrder.length - 1;
	while (Low <= High) {
		const Middle = (Low + High) >>> 1;
		const Row = URISchemes[URISchemeExactOrder[Middle]!]!;
		if (Row.Body.Scheme === Scheme) return Row;
		if (Row.Body.Scheme < Scheme) Low = Middle + 1;
		else High = Middle - 1;
	}
	return undefined;
};

const FindPrefix = (Scheme: string): URISchemeRow | undefined => {
	for (const Index of URISchemePrefixOrder) {
		const Row = URISchemes[Index]!;
		if (Row.Body.Match === "Prefix" && Row.Body.Scheme.endsWith("*") && Scheme.startsWith(Row.Body.Scheme.slice(0, -1))) return Row;
	}
	return undefined;
};

const FindFallback = (): URISchemeRow => URISchemes[URISchemeFallbackIndex]!;

export const FindURISchemeRow = (Scheme: string): URISchemeRow => {
	const Lower = Scheme.toLowerCase();

	return FindExact(Lower) ?? FindPrefix(Lower) ?? FindFallback();
};

export const URISchemeOriginAllows = (
	Scheme: string,
	Origin: URISchemeOrigin,
): boolean => FindURISchemeRow(Scheme).Body.Origins.includes(Origin);

export const URISchemeNavigationAllows = (
	Scheme: string,
	Host: string | undefined,
	CustomProtocols: readonly string[],
): boolean => {
	const Normalized = Scheme.toLowerCase();

	const Row = FindURISchemeRow(Normalized);

	if (Row.Body.Navigation === "Allow") return true;

	if (Row.Body.Navigation === "LoopbackOnly") {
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

	if (Row.Body.Authority === "Required" && Authority.length === 0) return false;

	if (Row.Body.Authority === "Forbidden" && Authority.length > 0) return false;

	if (Row.Body.Path === "Absolute") {
		return Path.startsWith("/") || /^[A-Za-z]:[\\/]/.test(Path);
	}

	if (Row.Body.Path === "Opaque") {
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
	Rows: &[Common::URI::Scheme::Row::Row],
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
					== Common::URI::Scheme::Capability::SchemeCapabilityEnum::ExternalOpen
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

/// Intern one string into the shared pool and return its `u16` index.
fn Intern(Pool: &mut Vec<String>, Value: &str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| Each == Value) {
		return Index as u16;
	}

	Pool.push(Value.to_string());

	(Pool.len() - 1) as u16
}
use std::{fmt::Write as _, path::Path};

use ::Generator::{
	Codegen::Engine::Emit,
	Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum},
};
