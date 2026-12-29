//! # Gate: re-runnable checks over the shared models
//!
//! ## Contract
//!
//! - `Outcome::Struct`: one named gate result with `Name`, `Passed` and
//!   `Detail`.
//! - `Outcome::New(&str, Result<(), String>) -> Self`: build one outcome;
//!   success sets `Detail` to `"ok"` and failure copies the error text.
//! - `Fn() -> Vec<Outcome>`: run every shared-model gate and return one named
//!   outcome per check; `CatalogueCount` requires 48 addresses. The final gates
//!   are `CodegenCheck` (R19), `Check::Surface::Services_Parity::Fn` (the
//!   authored Services manifest and committed `Services.d.ts` agree, every fact
//!   row resolves and every `FactMember` exists upstream), `FixtureEnvironment`
//!   (the store fixture's determinism, provenance, digests, poison table and
//!   test-fixture exclusion), `WaterSelfcheck` (R19/R17: Water is the canonical
//!   inference owner and its Selfcheck must pass) and
//!   `MountainSourceGeneratedCheck` (the store-derived
//!   `Configuration/Generated/Rest` tree equals a fresh emit from the facts
//!   tree plus compiled-in defaults, `Route` included).
//!   `MountainEffectClaimsCheck` compares the committed
//!   `Configuration/Generated/Rest/EffectClaims.rs` with a fresh
//!   `Rest::Fact::Upstream::EffectClaims::Fn::Fn` reflection rendered through
//!   `Build::Transaction::Mountain::Fact::EffectClaims::Fn::Fn`, and
//!   `TrackModelCheck` compares the committed
//!   `Configuration/Generated/Rest/TrackModel.rs` with a fresh
//!   `Lower::Track::Pipeline::Emit::Fn::Fn` derivation carrying its
//!   `TrackModel.md` header. The generation checks are
//!   `GenerationRegistryCheck` (every discovered generator appears once in the
//!   typed `Registry` ledger view with an existing `Source`, no stale rows, one
//!   producer per output and owner roots spelled through
//!   `Common::Surface::Path`), `GenerationCollisionCheck` (one producer per
//!   output path/section, with the report-mode findings validated),
//!   `GenerationSpliceCheck` (`format!`/`push_str`/`replace`/`find` splice
//!   scan, explicitly allowlisted per source in the generation ledger) and
//!   `GenerationProvenanceCheck` (generated `.rs`/`.ts`/`.md` outputs carry the
//!   producer banner) and `TypeScriptValidity` (every generated `.ts` file,
//!   including `.ts`/`.d.ts` below a directory output, type-checks through the
//!   shared tsrs gate at its real path). `DTOParity` (the Mountain DTO
//!   classification covers every serde site, every Mapped target resolves with
//!   field parity, every Pending row names an owner and missing shape, every
//!   Allow row names a reason, and the generated Sky/Mountain DTO outputs are
//!   fresh). `TemplateCheck` runs the template projection in dry-run form so
//!   the generated Element index, `.npmrc`, `.config/land/generated/{profiles,
//!   pairings.toml,aliases.toml}`, Cargo config and tsconfig check must equal
//!   what their authored sources render (same call as `Maintain Template
//!   --Check`). `ProfileMatrixCheck` runs the single pure
//!   `Build::Resolution::Profile_Descriptor::Invariants` module over the
//!   generated descriptor table and refuses combinations no build can honour:
//!   descriptor coverage and name/base/reactor/icon agreement, the canonical
//!   feature composition (`ReactorBackend`, route gates, Rest-kind reactor
//!   `RestReactorBuild`, `DevLog`), route gates vs host dimensions, Tauri/
//!   Electron/Browser/Node host and packaging mapping, feature declaration by
//!   the owning Mountain/Rest manifest, the `ReactorBackend` umbrella, resolved
//!   source vs generated descriptor coverage, shell vs build-branch
//!   classification (`Is_Server_Shell`), Tauri capability/plugin facts consumed
//!   from `Tools::TauriSurface` and `Validate::Check::Tauri_Config`, and
//!   contradictory overlay declarations. `KnowledgeDCEServicesCheck` runs the
//!   typed static service graph (`ServiceGraph::Validate`) and checks Rest's
//!   one disable witness (`Rest::Disable::Witness`) against it: no stale
//!   witness module, every `DisabledImpact` registrant withheld by
//!   `Rest::Disable::Retained`, every zero-dependent prune candidate a real
//!   module outside the disabled set. `KnowledgeDCEProfileCheck` resolves every
//!   generated profile through `Build::Resolution::Host::Resolve` (which
//!   consumes the typed `KnowledgeDCE::Decide::ResolveHostOf`) and requires the
//!   build host, embedded-assets flag and `frontendDist` shape to equal the
//!   typed `Decide::Decision`. `KnowledgeDCERouteCheck` requires every typed
//!   `Decision.RouteDispatch`/`__LAND_ROUTE_DISPATCH__` define, the
//!   `Plan::IPC_Tiers` view and the generated Wind `RouteDispatch.ts` to agree.
//! - `MUST` fail a source-derived gate when the fact cannot be derived instead
//!   of reusing committed bytes (mechanism: `Result`).
//! - `Shell::Fn(<LandRoot>) -> Vec<Outcome>`: check the explicit shell
//!   decisions (allowlisted `.sh` names, sh shebang, `sh` package invocations)
//!   and return one named outcome per check.
//! - `MUST` return a named outcome for every check and never stop at the first
//!   failure (mechanism: `Fn` pushes every `Outcome::New` call).
//! - Refuses a hidden failure: a failed check is an `Outcome::Struct` with
//!   `Passed:false` and the error detail (mechanism: `Outcome::New` match).
//!
//! ## Limits
//!
//! - Does not aggregate the outcomes into one pass/fail; the caller decides.
//! - Does not stop on a failing check or re-run it; every check runs once.
//! - Does not promise that `CatalogueCount` tracks the catalogue; the expected
//!   count 48 is a literal in this file.
//!
//! Because: a spike is closed by a re-runnable gate that prints a receipt
//! instead of prose.

pub mod Shell;

pub mod Outcome;

pub mod Check;

pub mod Generation;

pub mod Derivation;

/// Run every shared-model gate.
pub fn Fn() -> Vec<crate::Gate::Outcome::Struct> {
	let (Outcome, Measured) = Hosted::Stage::Measure(Gate_Inner);

	let Passed = Outcome.iter().filter(|Each| Each.Passed).count();

	let Failed = Outcome.len().saturating_sub(Passed);

	let Names:Vec<&str> =
		Outcome.iter().map(|Each| Each.Name.as_str()).collect();

	let Rows:Vec<String> = Outcome
		.iter()
		.map(|Each| format!("{}:{}:{}", Each.Name, Each.Passed, Each.Detail))
		.collect();

	let Row_Refs:Vec<&str> = Rows.iter().map(String::as_str).collect();

	let Detail = Hosted::Stage::Detail::New(
		Hosted::Stage::Cache_Status::Uncached,
		Hosted::Stage::Why_Rebuilt::Always_Run,
	)
	.With_Input(Hosted::Stage::Digest_Parts(&Names))
	.With_Output(Hosted::Stage::Digest_Parts(&Row_Refs))
	.With_Success(Failed == 0);

	::Generator::Stage::Record(
		"Maintain.Gate",
		"Element/Maintain/Configuration/Source/Gate.rs",
		Measured,
		Detail,
	);

	Outcome
}

fn Gate_Inner() -> Vec<crate::Gate::Outcome::Struct> {
	let mut Out = Vec::new();

	Out.push(crate::Gate::Outcome::Struct::New(
		"Catalogue",
		Composite::Vocabulary::Catalogue::Validate::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"CatalogueCount",
		match Composite::Vocabulary::Catalogue::Lookup::Count::Fn() == 48 {
			true => Ok(()),

			false => {
				Err(format!(
					"catalogue has {} addresses, expected 48",
					Composite::Vocabulary::Catalogue::Lookup::Count::Fn()
				))
			},
		},
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"AssemblyDeclaration",
		Assembly::Declaration().Check(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"AssemblyGraph",
		Assembly::Graph().map(|_| ()),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"ConnectiveFold",
		crate::Gate::Check::State::Connective_Fold::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"FactoryManifest",
		crate::Gate::Check::State::Factory_Manifest::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"CfgRoundTrip",
		crate::Gate::Check::State::Cfg_Round_Trip::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"ProviderQualified",
		crate::Gate::Check::State::Provider_Qualified::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"ReportMessage",
		crate::Gate::Check::State::Report_Message::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"PulseRing",
		crate::Gate::Check::State::Pulse_Ring::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"ErrorDeclarations",
		crate::Gate::Check::State::Error_Declarations::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"ConnectiveRoundTrip",
		crate::Gate::Check::Contract::Connective_Round_Trip::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"CellRoundTrip",
		crate::Gate::Check::Contract::Cell_Round_Trip::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"ActivationRoundTrip",
		crate::Gate::Check::Contract::Activation_Round_Trip::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"BuildRoundTrip",
		crate::Gate::Check::Contract::Build_Round_Trip::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"CompositePure",
		crate::Gate::Check::Contract::Composite_Pure::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"ReportWords",
		crate::Gate::Check::Contract::Report_Words::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"PulseWatchSpan",
		crate::Gate::Check::State::Pulse_Watch_Span::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"StoreDigest",
		crate::Gate::Check::State::Store_Digest::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"Declarations",
		crate::Gate::Check::Contract::Declarations::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"StoreEmit",
		crate::Gate::Check::Contract::Store_Emit::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"CfgCheckLines",
		crate::Gate::Check::Contract::Cfg_Check_Lines::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"AssemblyRoundTrip",
		crate::Gate::Check::Contract::Assembly_Round_Trip::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"ReportErrorLine",
		crate::Gate::Check::Contract::Report_Error_Line::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"FactoryLocal",
		crate::Gate::Check::Surface::Factory_Local::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"CodegenCheck",
		crate::Gate::Check::Surface::Codegen_Check::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"ImplementationStateCheck",
		crate::Gate::Check::Surface::Implementation_State_Check::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"Services_Parity",
		crate::Gate::Check::Surface::Services_Parity::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"FixtureEnvironment",
		crate::Gate::Check::Surface::Fixture_Environment::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"WaterSelfcheck",
		crate::Gate::Check::Surface::Water_Check::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"WaterEmitCheck",
		crate::Gate::Check::Surface::Water_Emit_Check::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"MountainSourceGeneratedCheck",
		crate::Gate::Check::Surface::Mountain_Source_Generated_Check::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"MountainEffectClaimsCheck",
		crate::Gate::Check::Surface::Mountain_Effect_Claims_Check::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"TrackModelCheck",
		crate::Gate::Check::Surface::Track_Model_Check::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"GenerationRegistryCheck",
		crate::Gate::Generation::Check::Generation_Registry_Check::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"GenerationCollisionCheck",
		crate::Gate::Generation::Check::Generation_Collision_Check::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"GenerationSpliceCheck",
		crate::Gate::Generation::Check::Generation_Splice_Check::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"GenerationProvenanceCheck",
		crate::Gate::Generation::Check::Generation_Provenance_Check::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"TypeScriptValidity",
		crate::Gate::Generation::Check::TypeScript_Validity_Check::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"DTOParity",
		crate::Gate::Check::State::DTO_Parity::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"TemplateCheck",
		crate::Gate::Check::Surface::Template_Check::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"ProfileMatrixCheck",
		crate::Gate::Check::Surface::Profile_Matrix_Check::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"KnowledgeDCEServicesCheck",
		crate::Gate::Check::Surface::Knowledge_DCE_Services_Check::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"KnowledgeDCEProfileCheck",
		crate::Gate::Check::Surface::Knowledge_DCE_Profile_Check::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"KnowledgeDCERouteCheck",
		crate::Gate::Check::Surface::Knowledge_DCE_Route_Check::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"ContributionGraphCheck",
		crate::Gate::Check::Surface::Contribution_Graph_Check::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"BuildEnvReadCheck",
		crate::Gate::Check::Surface::Build_Env_Read_Check::Fn(),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"VerificationMatrixCheck",
		match ::Runtime::Root::Fn::Fn() {
			Ok(LandRoot) => crate::VerificationMatrix::Gate::Check(&LandRoot),

			Err(Why) => Err(Why.to_string()),
		},
	));

	Out.extend(crate::Gate::Derivation::Fn());

	Out
}

use crate::Assembly;
