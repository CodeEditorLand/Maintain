//! # CodegenEndpoint::Endpoint: project the fixed endpoint table to Rust and TypeScript
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: validate
//!   `Common::Endpoint::Table::Rows`, render the typed Rust projection
//!   `Element/Common/Configuration/Source/Generated/Endpoint.rs`, render the
//!   TypeScript projection `Element/Common/TypeScript/Generated/Endpoint.ts`
//!   and the compact scalar constants module
//!   `Element/Common/TypeScript/Generated/Endpoint/Constants.ts` re-exported by
//!   that projection, write each only when its bytes differ and `DryRun` is
//!   false, and return whether any file changed. Consumers import the
//!   TypeScript projection through
//!   `@codeeditorland/common/Generated/Endpoint.js`; constant-only consumers
//!   import `@codeeditorland/common/Generated/Endpoint/Constants.js`.
//! - `MUST` derive every output from `Common::Endpoint::Table::Rows` and
//!   `Common::Endpoint::Validate::Fn` (mechanism: single table read and
//!   validation call).
//! - Each projection probes the shared `Hosted::Stage::Cache` through
//!   `Output::Batch::Bytes`/`Emit::Skip::Begin` with the canonical endpoint-row
//!   material, renderer identity and producer before rendering; a hit whose
//!   existing output still has its recorded SHA-256 skips rendering and
//!   writing, missed outputs render concurrently on the bounded ordered pool,
//!   then write through the one write stage in declaration order and record
//!   their pre-render markers on a real run.
//! - Refuses an invalid table or a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not bind or resolve ports at generation time;
//!   `Common::Endpoint::Resolve` owns runtime override resolution.

/// Emit the Rust and TypeScript endpoint constants.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let Rows = Common::Endpoint::Table::Rows;

	Common::Endpoint::Validate::Fn(Rows).map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!("Endpoint table: {Cause:?}"))
	})?;

	let Producer = "Maintain Codegen Endpoint";

	let Material = Emit::Skip::Digest_Rows("endpoint", Rows);

	::CodegenOutput::Output::Batch::Bytes(
		LandRoot,
		DryRun,
		vec![
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(
					"Element/Common/Configuration/Source/Generated/Endpoint.rs",
				),
				Producer,
				Renderer: "Codegen::Generator::Endpoint::RenderRust/1",
				Material: Material.clone(),
				Render: Box::new(move || Ok(Render_Rust(Rows).into_bytes())),
			},
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot
					.join("Element/Common/TypeScript/Generated/Endpoint.ts"),
				Producer,
				Renderer: "Codegen::Generator::Endpoint::RenderTypeScript/1",
				Material: Material.clone(),
				Render: Box::new(move || {
					Ok(Render_TypeScript(Rows).into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(
					"Element/Common/TypeScript/Generated/Endpoint/Constants.ts",
				),
				Producer,
				Renderer: "Codegen::Generator::Endpoint::RenderTypeScriptConstants/1",
				Material,
				Render: Box::new(move || {
					Ok(Render_TypeScript_Constants(Rows).into_bytes())
				}),
			},
		],
	)
}

fn Render_Rust(Rows: &[Common::Endpoint::Row::Row]) -> String {
	let mut Out = String::from(
		"//! # Endpoint: generated fixed-endpoint constants\n//!\n//! Projected from `Common::Endpoint::Table` by `Maintain Codegen Endpoint`;\n//! consume through `Common::Generated::Endpoint`. Do not edit by hand.\n\n",
	);

	for Each in Rows {
		let _ = write!(
			Out,
			"/// `{}` ({}) default port owned by {}.\npub const {}_DefaultPort:u16 = {};\n\n",
			Each.Service,
			Each.Protocol,
			Each.Owner,
			Each.Service,
			Each.DefaultPort
		);

		let _ = write!(
			Out,
			"/// `{}` default loopback host.\npub const {}_DefaultHost:&str = {:?};\n\n",
			Each.Service, Each.Service, Each.Host
		);

		let _ = write!(
			Out,
			"/// `{}` default loopback address (`host:port`).\npub const {}_DefaultAddress:&str = {:?};\n\n",
			Each.Service,
			Each.Service,
			format!("{}:{}", Each.Host, Each.DefaultPort)
		);

		let _ = write!(
			Out,
			"/// `{}` loopback IPv6 address (`[::1]:port`).\npub const {}_LoopbackV6Address:&str = {:?};\n\n",
			Each.Service,
			Each.Service,
			format!("[::1]:{}", Each.DefaultPort)
		);

		let _ = write!(
			Out,
			"/// `{}` primary environment override.\npub const {}_EnvironmentOverride:&str = {:?};\n\n",
			Each.Service, Each.Service, Each.EnvironmentOverride
		);
	}

	let _ = write!(
		Out,
		"/// Number of fixed endpoints.\npub const Count:usize = {};\n",
		Rows.len()
	);

	Out
}

fn Render_TypeScript(Rows: &[Common::Endpoint::Row::Row]) -> String {
	let mut Out = String::from(
		"/**\n * # Endpoint: generated fixed-endpoint Container rows and resolvers\n *\n * Projected from `Common::Endpoint::Table` by `Maintain Codegen Endpoint`.\n * Do not edit by hand. Canonical `Container<EndpointKind>` rows: NoticeID + Body.\n * The scalar endpoint constants live in `Endpoint/Constants.ts` and are\n * re-exported here for existing consumers.\n */\n\nexport * from \"./Endpoint/Constants.js\";\n\n",
	);

	Out.push_str(::Generator::Projection::TS_Container_Import);

	Out.push_str("export interface EndpointBody {\n\treadonly Service: string;\n\n\treadonly DefaultPort: number;\n\n\treadonly Host: string;\n\n\treadonly EnvironmentOverride: string;\n\n\treadonly Aliases: readonly string[];\n\n\treadonly Protocol: string;\n\n\treadonly Owner: string;\n}\n\n");

	Out.push_str("export interface EndpointKind extends Kind {\n\treadonly Body: EndpointBody;\n\treadonly Name: \"Endpoint\";\n\treadonly Facets: NoFacets;\n}\n\n");

	Out.push_str("export type Endpoint = Container<EndpointKind>;\nexport type EndpointRow = Endpoint;\n\n");

	Out.push_str("export const CreateEndpoint = (NoticeID: NoticeID, Body: EndpointBody, Slots: ContainerSlots<EndpointKind> = {}): Endpoint => CreateContainer<EndpointKind>(NoticeID, Body, Slots);\n\n");

	Out.push_str("export const Endpoints: readonly EndpointRow[] = [\n");

	for Each in Rows {
		let Aliases = Each
			.Aliases
			.iter()
			.map(|Name| format!("{Name:?}"))
			.collect::<Vec<_>>()
			.join(", ");

		let _ = write!(
			Out,
			"\tCreateEndpoint({:?}, {{ Service: {:?}, DefaultPort: {}, Host: {:?}, EnvironmentOverride: {:?}, Aliases: [{}], Protocol: {:?}, Owner: {:?} }}),\n",
			format!("Endpoint:{}", Each.Service),
			Each.Service,
			Each.DefaultPort,
			Each.Host,
			Each.EnvironmentOverride,
			Aliases,
			Each.Protocol,
			Each.Owner
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("const Find = (Service: string): EndpointRow => {\n\tconst Row = Endpoints.find((Each) => Each.Body.Service === Service);\n\n\tif (Row === undefined) {\n\t\tthrow new Error(`Endpoint:Unknown:${Service}`);\n\t}\n\n\treturn Row;\n};\n\nexport const EndpointDefaultPort = (Service: string): number =>\n\tFind(Service).Body.DefaultPort;\n\nexport const EndpointEnvironmentOverride = (Service: string): string =>\n\tFind(Service).Body.EnvironmentOverride;\n");

	Out
}

/// Render the compact scalar constants module re-exported by the main
/// projection.
fn Render_TypeScript_Constants(Rows: &[Common::Endpoint::Row::Row]) -> String {
	let mut Out = String::from(
		"/**\n * # Endpoint/Constants: generated fixed-endpoint scalar constants\n *\n * Projected from `Common::Endpoint::Table` by `Maintain Codegen Endpoint`.\n * Do not edit by hand. The main `Endpoint.ts` projection re-exports this module\n * so existing consumers keep one import path.\n */\n\n",
	);

	for Each in Rows {
		let _ = write!(
			Out,
			"export const {}_DefaultPort = {};\n\nexport const {}_DefaultHost = {:?};\n\nexport const {}_DefaultAddress = {:?};\n\nexport const {}_LoopbackV6Address = {:?};\n\nexport const {}_EnvironmentOverride = {:?};\n\n",
			Each.Service,
			Each.DefaultPort,
			Each.Service,
			Each.Host,
			Each.Service,
			format!("{}:{}", Each.Host, Each.DefaultPort),
			Each.Service,
			format!("[::1]:{}", Each.DefaultPort),
			Each.Service,
			Each.EnvironmentOverride
		);
	}

	Out
}

use std::{fmt::Write as _, path::Path};

use ::Generator::{
	Codegen::Engine::Emit,
	Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum},
};
