//! # CodegenFramework::AlembicRegister: render the Alembic Register document and TypeScript mirror
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: validates the canonical
//!   `Carrier::AlembicModel::Seed_Register()` through `Validate_Register`
//!   (register laws, Alembic laws A1-A8, benchmark validation/alignment, ratio
//!   additivity and measure equality), renders
//!   `Documentation/GitHub/AlembicRegister.md` from the typed register rows,
//!   `Element/Common/TypeScript/Interface/Alembic.ts` from the closed
//!   transformation family and the typed row schema, and
//!   `Element/Common/TypeScript/Function/Alembic.ts` from the typed
//!   constructor/register/benchmark mirror; writes each file only when its
//!   bytes differ and `DryRun` is false through `Emit::Skip::Verbatim` keyed by
//!   the canonical Carrier/generator source digest, and publishes the same
//!   register as typed `Store::Derived::Kind::AlembicFlow` and
//!   `AlembicBenchmarkReport` rows through `Store::Derived::Alembic::Publish`
//!   on a real run.
//! - `MUST` derive every byte from the Carrier rows: `Render_Register` reads
//!   `Seed_Register()` only; `Render_TypeScript_Interface` reads
//!   `AlembicTransformation::Enum::ALL` only; no flow, transformation label,
//!   ratio or benchmark value is repeated here.
//! - `MUST` refuse an invalid register or a write/publish failure as
//!   `Enum::Manifest`.
//! - `Validate_Register` is the one pure Alembic register law check shared by
//!   this generator and the Maintain `alembic-register` validator; injected
//!   violations and out-of-range ratios are refused (negative controls in the
//!   validator).
//!
//! ## Limits
//!
//! - Does not author rows; `Carrier::AlembicModel` owns the flows, register,
//!   benchmark and laws.
//! - No post-formatting step: every rendered output is LF-terminated text.

/// Repository-relative generated register document.
pub const Register_Path: &str = "Documentation/GitHub/AlembicRegister.md";

/// Repository-relative generated TypeScript interface mirror.
pub const Interface_Path: &str =
	"Element/Common/TypeScript/Interface/Alembic.ts";

/// Repository-relative generated TypeScript function mirror.
pub const Function_Path: &str = "Element/Common/TypeScript/Function/Alembic.ts";

/// Canonical generator identity recorded on emitted files and derived rows.
pub const Producer: &str = "Maintain Codegen Alembic";

/// Emit the Alembic Register document, TypeScript mirror and derived rows.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {

	let Register = Carrier::Seed_Register();

	Validate_Register(&Register).map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!("alembic register: {Cause}"))
	})?;

	let Material =
		::Generator::Codegen::Engine::Emit::Skip::Digest_Material(&[
			&Emit::Skip::Digest_File(
				&LandRoot.join("Substrate/Carrier/Source/AlembicModel.rs"),
			),

			&::Generator::Provenance::Digest::Directory(
				&LandRoot.join("Element/Maintain/CodegenFramework/Source"),
			)
			.map(|(SHA, _)| SHA)
			.unwrap_or_default(),
		]);

	let mut Changed = false;

	Changed |= Emit::Skip::Verbatim(
		LandRoot,

		&LandRoot.join(Register_Path),

		Producer,

		"Codegen::Generator::Alembic::Register/1",

		&Material,

		DryRun,

		"alembic-register projection",

		Render_Register,
	)?;

	Changed |= Emit::Skip::Verbatim(
		LandRoot,

		&LandRoot.join(Interface_Path),

		Producer,

		"Codegen::Generator::Alembic::Interface/1",

		&Material,

		DryRun,

		"alembic-interface projection",

		Render_TypeScript_Interface,
	)?;

	Changed |= Emit::Skip::Verbatim(
		LandRoot,

		&LandRoot.join(Function_Path),

		Producer,

		"Codegen::Generator::Alembic::Function/1",

		&Material,

		DryRun,

		"alembic-function projection",

		Render_TypeScript_Function,
	)?;

	if !DryRun {
		let Store_Path =
			LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

		Store::Derived::Alembic::Publish(&Store_Path, &Register).map_err(
			|Why| {
				RuntimeErrorEnum::Manifest(format!(
					"alembic derived store: {Why}"
				))
			},
		)?;
	}

	Ok(Changed)
}

/// Validates one alembic register against the Alembic laws A1-A8, the benchmark
/// laws, ratio additivity and the ContainerMeasure/benchmark report
/// projections.
pub fn Validate_Register(
	Register: &Carrier::AlembicRegister,
) -> Result<(), String> {

	Register.Validate()?;

	let Laws = Register.Evaluate_Laws();

	if !Laws.is_empty() {
		return Err(format!(
			"alembic-register: {} Alembic law violation(s): {}",

			Laws.len(),

			Laws.iter()
				.map(|Each| Each.As_Str())
				.collect::<Vec<_>>()
				.join(", ")
		));
	}

	let Benchmark = Register.Benchmark();

	Benchmark.Validate()?;

	if !Benchmark.Is_Aligned() {
		return Err(format!(
			"alembic-register: benchmark is not aligned (travel {}/{}, genetic distance {}/{})",

			Benchmark.Travel.Numerator.0,

			Benchmark.Travel.Denominator.0,

			Benchmark.GeneticDistance.Numerator.0,

			Benchmark.GeneticDistance.Denominator.0
		));
	}

	let (
		mut Travel_Numerator,

		mut Travel_Denominator,

		mut Distance_Numerator,

		mut Distance_Denominator,
	) = (0u64, 0u64, 0u64, 0u64);

	let (
		mut Reused,

		mut Flows,

		mut Complete,

		mut Disabled,

		mut Covered,

		mut Fulfilled,

		mut Weight,

		mut Consolidations,

		mut Deletions,
	) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64);

	for Flow in Register.Flows() {
		let Body = &Flow.Body;

		Travel_Numerator += Body.Travel.Numerator.0;

		Travel_Denominator += Body.Travel.Denominator.0;

		Distance_Numerator += Body.GeneticDistance.Numerator.0;

		Distance_Denominator += Body.GeneticDistance.Denominator.0;

		Flows += 1;

		if !Body.ReuseLinks.is_empty() {
			Reused += 1;
		}

		Weight += Body.ReuseLinks.len() as u64;

		Consolidations += Body.Consolidations.len() as u64;

		Deletions += Body.Deletions.len() as u64;

		if Body.Travel.Validate().is_ok()

			&& Body.GeneticDistance.Validate().is_ok()

			&& !Body.CanonicalRestatement.trim().is_empty()

		{
			Covered += 1;
		}

		if Flow.Is_Complete() {
			Fulfilled += 1;

			Complete += 1;
		}

		if matches!(Body.State, Carrier::NoticeStatus::Enum::Disabled) {
			Disabled += 1;
		}
	}

	let Aggregates = [
		(
			"Travel",

			Register.Travel(),

			Carrier::ContainerRatio::New(
				Carrier::ContainerCount::New(Travel_Numerator),

				Carrier::ContainerCount::New(Travel_Denominator),
			),
		),

		(
			"GeneticDistance",

			Register.Genetic_Distance(),

			Carrier::ContainerRatio::New(
				Carrier::ContainerCount::New(Distance_Numerator),

				Carrier::ContainerCount::New(Distance_Denominator),
			),
		),

		(
			"Reuse",

			Register.Reuse(),

			Carrier::ContainerRatio::New(
				Carrier::ContainerCount::New(Reused),

				Carrier::ContainerCount::New(Flows),
			),
		),
	];

	for (Name, Actual, Expected) in Aggregates {
		if Actual != Expected {
			return Err(format!(
				"alembic-register: {Name} ratio is not additive: {}/{} != {}/{}",

				Actual.Numerator.0,

				Actual.Denominator.0,

				Expected.Numerator.0,

				Expected.Denominator.0
			));
		}
	}

	if Register.Consolidations() != Carrier::ContainerCount::New(Consolidations)

	{
		return Err(String::from(
			"alembic-register: consolidation count is not additive",
		));
	}

	if Register.Deletions() != Carrier::ContainerCount::New(Deletions) {
		return Err(String::from(
			"alembic-register: deletion count is not additive",
		));
	}

	let Measure = Register.Measure();

	if Measure.Count != Carrier::ContainerCount::New(Flows) {
		return Err(format!(
			"alembic-register: measure count {} does not match {} flow(s)",

			Measure.Count.0, Flows
		));
	}

	if Measure.Weight != Carrier::ContainerWeight::New(Weight) {
		return Err(format!(
			"alembic-register: measure weight {} does not match {} reuse link(s)",

			Measure.Weight.0, Weight
		));
	}

	if Measure.Coverage
		!= Carrier::ContainerRatio::Coverage(
			Carrier::ContainerCount::New(Covered),

			Carrier::ContainerCount::New(Flows),
		) {
		return Err(String::from(
			"alembic-register: measure coverage is not the covered/required flow ratio",
		));
	}

	if Measure.Fulfillment
		!= Carrier::ContainerRatio::Fulfillment(
			Carrier::ContainerCount::New(Fulfilled),

			Carrier::ContainerCount::New(Flows),
		) {
		return Err(String::from(
			"alembic-register: measure fulfillment is not the fulfilled/required flow ratio",
		));
	}

	if Measure.Disabled != Carrier::ContainerCount::New(Disabled) {
		return Err(String::from(
			"alembic-register: measure disabled count does not match disabled flows",
		));
	}

	if Benchmark.Flows != Carrier::ContainerCount::New(Flows)

		|| Benchmark.Travel != Register.Travel()

		|| Benchmark.GeneticDistance != Register.Genetic_Distance()

		|| Benchmark.Reuse != Register.Reuse()

		|| Benchmark.Consolidations
			!= Carrier::ContainerCount::New(Consolidations)

		|| Benchmark.Deletions != Carrier::ContainerCount::New(Deletions)

		|| Benchmark.Measure != Measure
		|| Benchmark.Complete != (Complete == Flows)

	{
		return Err(String::from(
			"alembic-register: benchmark does not equal the register aggregates",
		));
	}

	let Report = Register.To_Benchmark_Report();

	Report.Validate()?;

	if Report.Body.Benchmark != Benchmark {
		return Err(String::from(
			"alembic-register: benchmark report does not carry the register benchmark",
		));
	}

	Ok(())
}

/// Escapes one Markdown table cell: pipes become `\|` and line breaks become
/// spaces.
fn Cell(Text: &str) -> String {

	Text.replace('|', "\\|").replace(['\n', '\r'], " ")
}

/// Renders one ratio as `numerator/denominator` (no floating-point formatting).
fn Ratio_Text(Ratio: &Carrier::ContainerRatio) -> String {

	format!("{}/{}", Ratio.Numerator.0, Ratio.Denominator.0)
}

/// Renders one boolean as `true`/`false`.
fn Bool_Text(Value: bool) -> &'static str {

	if Value { "true" } else { "false" }
}

/// Joins text entries with `, `.
fn Joined(Items: &[String]) -> String { Items.join(", ") }

/// Renders the canonical Alembic Register Markdown from
/// `Carrier::Seed_Register()`.
pub fn Render_Register() -> String {

	let Register = Carrier::Seed_Register();

	let Benchmark = Register.Benchmark();

	let Measure = &Benchmark.Measure;

	let mut Out = String::new();

	Out.push_str("# Land Alembic Register\n\n");

	Out.push_str("<!-- Generated by Maintain Codegen Alembic from `Carrier::AlembicModel::Seed_Register()`; do not edit by hand. -->\n\n");

	Out.push_str("## Benchmark\n\n| Measure | Value |\n| --- | --- |\n");

	let _ = writeln!(Out, "| Flows | {} |", Benchmark.Flows.0);

	let _ = writeln!(Out, "| Travel | {} |", Ratio_Text(&Benchmark.Travel));

	let _ = writeln!(
		Out,

		"| GeneticDistance | {} |",

		Ratio_Text(&Benchmark.GeneticDistance)
	);

	let _ = writeln!(Out, "| Reuse | {} |", Ratio_Text(&Benchmark.Reuse));

	let _ =
		writeln!(Out, "| Consolidations | {} |", Benchmark.Consolidations.0);

	let _ = writeln!(Out, "| Deletions | {} |", Benchmark.Deletions.0);

	let _ = writeln!(Out, "| Complete | {} |", Bool_Text(Benchmark.Complete));

	let _ = writeln!(Out, "| MeasureCount | {} |", Measure.Count.0);

	let _ = writeln!(Out, "| MeasureWeight | {} |", Measure.Weight.0);

	let _ = writeln!(
		Out,

		"| MeasureCoverage | {} |",

		Ratio_Text(&Measure.Coverage)
	);

	let _ = writeln!(
		Out,

		"| MeasureFulfillment | {} |",

		Ratio_Text(&Measure.Fulfillment)
	);

	let _ = writeln!(Out, "| MeasureDisabled | {} |", Measure.Disabled.0);

	Out.push_str("\n## Flows\n\n| FlowID | Transformation | Owner | State | Travel | GeneticDistance | Preserved |\n| --- | --- | --- | --- | --- | --- | --- |\n");

	for Flow in Register.Flows() {
		let Body = &Flow.Body;

		let _ = writeln!(
			Out,

			"| {} | {} | {} | {} | {} | {} | {} |",

			Cell(&Body.FlowID),

			Body.Transformation.As_Str(),

			Cell(&Body.Owner),

			Body.State.As_Str(),

			Ratio_Text(&Body.Travel),

			Ratio_Text(&Body.GeneticDistance),

			Bool_Text(Body.Preserved)
		);
	}

	Out.push_str("\n## Register\n");

	for Flow in Register.Flows() {
		let Body = &Flow.Body;

		let _ = writeln!(Out, "\n### {}\n", Body.FlowID);

		let _ = writeln!(Out, "- Name: {}", Body.Name);

		let _ =
			writeln!(Out, "- Transformation: {}", Body.Transformation.As_Str());

		let _ = writeln!(Out, "- Touched: {}", Joined(&Body.Touched));

		let _ = writeln!(Out, "- Source: {}", Body.Source);

		let _ = writeln!(Out, "- Target: {}", Body.Target);

		let _ = writeln!(
			Out,

			"- Canonical restatement: {}",

			Body.CanonicalRestatement
		);

		let _ = writeln!(Out, "- Generalized: {}", Body.Generalized);

		let Links: Vec<String> = Body
			.ReuseLinks
			.iter()
			.map(|Each| {
				format!(
					"{} -> {} ({}) {}",

					Each.Source,

					Each.Target,

					Each.Relation.As_Str(),

					Each.Label
				)
			})
			.collect();

		let _ = writeln!(Out, "- Reuse links: {}", Joined(&Links));

		let _ = writeln!(Out, "- Witness: {}", Body.Witness);

		let _ = writeln!(Out, "- Preserved: {}", Bool_Text(Body.Preserved));

		let _ = writeln!(Out, "- Travel: {}", Ratio_Text(&Body.Travel));

		let _ = writeln!(
			Out,

			"- Genetic distance: {}",

			Ratio_Text(&Body.GeneticDistance)
		);

		let _ =
			writeln!(Out, "- Consolidations: {}", Joined(&Body.Consolidations));

		let _ = writeln!(Out, "- Deletions: {}", Joined(&Body.Deletions));

		let _ = writeln!(Out, "- Owner: {}", Body.Owner);

		let _ = writeln!(Out, "- Follow-ups: {}", Joined(&Body.FollowUps));

		let _ = writeln!(Out, "- State: {}", Body.State.As_Str());
	}

	Out.push_str(
		"\n## Laws\n\n| Law | Name | Held | Violated |\n| --- | --- | --- | --- |\n",
	);

	let Rows = Register.Law_Rows();

	for Law in Carrier::LawKind::Enum::ALL
		.iter()
		.copied()
		.filter(|Each| Each.Family() == Carrier::LawFamily::Enum::Alembic)

	{
		let Held = Rows
			.iter()
			.filter(|Each| Each.Body.Law == Law && Each.Body.Holds)
			.count();

		let Violated = Rows
			.iter()
			.filter(|Each| Each.Body.Law == Law && !Each.Body.Holds)
			.count();

		let _ = writeln!(
			Out,

			"| {} | {} | {} | {} |",

			Law.As_Str(),

			Law.Name(),

			Held,

			Violated
		);
	}

	Out.push_str("\n## Lifecycle\n\n");

	for State in Carrier::NoticeStatus::Enum::ALL {
		let Count = Register
			.Flows()
			.into_iter()
			.filter(|Each| Each.Body.State == *State)
			.count();

		let _ = writeln!(Out, "- {}: {}", State.As_Str(), Count);
	}

	Out.push('\n');

	Out
}

/// Renders the canonical TypeScript interface mirror from the closed
/// transformation family and row schema.
pub fn Render_TypeScript_Interface() -> String {

	let Labels: Vec<&'static str> = Carrier::AlembicTransformation::Enum::ALL
		.iter()
		.map(|Each| Each.As_Str())
		.collect();

	let Union = Labels
		.iter()
		.map(|Each| format!("\t| \"{Each}\""))
		.collect::<Vec<_>>()
		.join("\n");

	let Fields = Labels
		.iter()
		.map(|Each| format!("\treadonly {Each}: \"{Each}\";"))
		.collect::<Vec<_>>()
		.join("\n");

	let Values = Labels
		.iter()
		.map(|Each| format!("\t{Each}: \"{Each}\","))
		.collect::<Vec<_>>()
		.join("\n");

	let All = Labels
		.iter()
		.map(|Each| format!("\t\t\"{Each}\","))
		.collect::<Vec<_>>()
		.join("\n");

	let Template = Interface_Template();

	let Template = Hosted::Text::ReplaceCaseInsensitive::Fn(Template, "__UNION__", &Union);

	let Template = Hosted::Text::ReplaceCaseInsensitive::Fn(&Template, "__FIELDS__", &Fields);

	let Template = Hosted::Text::ReplaceCaseInsensitive::Fn(&Template, "__VALUES__", &Values);

	Hosted::Text::ReplaceCaseInsensitive::Fn(&Template, "__ALL__", &All)
}

/// Renders the canonical TypeScript function mirror (constructors, register
/// views and benchmark).
pub fn Render_TypeScript_Function() -> String {

	String::from(Function_Template())
}

fn Interface_Template() -> &'static str {

	r#"/**
 * # Common/TypeScript/Interface/Alembic: alembic flows, the Alembic Register and the travel/genetic-distance benchmark.
 *
 * @module Interface/Alembic
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::AlembicModel (Substrate/Carrier/Source/AlembicModel.rs): every concept is a
 *   Container row over the Container/Carrier/Ontology algebra, never a parallel root.
 * - AlembicFlow = Container<AlembicFlowKind>; AlembicRegister = Container<AlembicRegisterKind>;
 *   AlembicBenchmarkReport = Container<AlembicBenchmarkReportKind>; AlembicTransformation is the
 *   closed transformation family; AlembicBenchmark is the typed ContainerMeasure-backed value.
 * - Typed slots only: no Record<string, string> property bags; reuse links are canonical
 *   TypeRelationRow rows from the Ontology owner.
 *
 * ## Limits
 *
 * - Type declarations and closed label constants only; runtime constructors live in
 *   @codeeditorland/common/Target/Function/Alembic.js.
 */

import type {
	Container,
	ContainerCount,
	ContainerMeasure,
	ContainerRatio,
	Kind,
	NoFacets,
	NoticeID,
	NoticeStatus,
} from "./Container.js";
import type { TypeRelationRow } from "./Ontology.js";

/** Closed alembic transformation family (mirrors Rust AlembicTransformation). */
export type AlembicTransformation =
__UNION__;

/** Closed alembic transformation labels in stable order. */
export const AlembicTransformation: {
__FIELDS__
	readonly All: readonly AlembicTransformation[];
} = {
__VALUES__
	All: [
__ALL__
	],
};

/** Alembic flow body row: touched artifacts, canonical restatement, generalized reusable type/framework, typed reuse links, preservation witness, travel and genetic-distance ratios, consolidations, deletions, owner, follow-ups and lifecycle state. */
export interface AlembicFlowRow {
	readonly FlowID: string;
	readonly Name: string;
	readonly Transformation: AlembicTransformation;
	readonly Touched: readonly string[];
	readonly Source: string;
	readonly Target: string;
	readonly CanonicalRestatement: string;
	readonly Generalized: string;
	readonly ReuseLinks: readonly TypeRelationRow[];
	readonly Witness: string;
	readonly Preserved: boolean;
	readonly Travel: ContainerRatio;
	readonly GeneticDistance: ContainerRatio;
	readonly Consolidations: readonly string[];
	readonly Deletions: readonly string[];
	readonly Owner: string;
	readonly FollowUps: readonly string[];
	readonly State: NoticeStatus;
}

/** Alembic flow Kind schema (mirrors Rust AlembicFlowSubject). */
export interface AlembicFlowKind extends Kind {
	readonly Body: AlembicFlowRow;
	readonly Status: NoticeStatus;
	readonly Name: "AlembicFlow";
	readonly Facets: NoFacets;
}

/** Canonical alembic flow row: AlembicFlow = Container<AlembicFlowKind>. */
export type AlembicFlow = Container<AlembicFlowKind>;

/** Alembic register body row: flows keyed by FlowID in one ordered map (one owner). */
export interface AlembicRegisterRow {
	readonly RegisterID: string;
	readonly Name: string;
	readonly Flows: ReadonlyMap<NoticeID, AlembicFlow>;
}

/** Alembic register Kind schema (mirrors Rust AlembicRegisterKind). */
export interface AlembicRegisterKind extends Kind {
	readonly Body: AlembicRegisterRow;
	readonly Status: NoticeStatus;
	readonly Name: "AlembicRegister";
	readonly Facets: NoFacets;
}

/** Canonical alembic register view: AlembicRegister = Container<AlembicRegisterKind>. */
export type AlembicRegister = Container<AlembicRegisterKind>;

/** Typed travel/genetic-distance benchmark value in Container measurement units (1 flow = 1 C). */
export interface AlembicBenchmark {
	readonly Flows: ContainerCount;
	readonly Travel: ContainerRatio;
	readonly GeneticDistance: ContainerRatio;
	readonly Reuse: ContainerRatio;
	readonly Consolidations: ContainerCount;
	readonly Deletions: ContainerCount;
	readonly Measure: ContainerMeasure;
	readonly Complete: boolean;
}

/** Alembic benchmark report body row. */
export interface AlembicBenchmarkReportRow {
	readonly ReportID: string;
	readonly Owner: string;
	readonly Benchmark: AlembicBenchmark;
	readonly Evidence: string;
	readonly State: NoticeStatus;
}

/** Alembic benchmark report Kind schema (mirrors Rust AlembicBenchmarkReportKind). */
export interface AlembicBenchmarkReportKind extends Kind {
	readonly Body: AlembicBenchmarkReportRow;
	readonly Status: NoticeStatus;
	readonly Name: "AlembicBenchmarkReport";
	readonly Facets: NoFacets;
}

/** Canonical benchmark report row: AlembicBenchmarkReport = Container<AlembicBenchmarkReportKind>. */
export type AlembicBenchmarkReport = Container<AlembicBenchmarkReportKind>;
"#
}

fn Function_Template() -> &'static str {

	r#"/**
 * # Common/TypeScript/Function/Alembic: runtime constructors and views for alembic flows, the Alembic Register and the benchmark.
 *
 * @module Function/Alembic
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::AlembicModel: CreateAlembicFlow builds one
 *   Container<AlembicFlowKind> over CreateContainer with default ratios and Declared state;
 *   WithTouched/WithRestatement/WithGeneralized/WithReuseLink/WithWitness/WithTravel/
 *   WithGeneticDistance/WithConsolidation/WithDeletion/WithFollowUp/WithState return updated flows.
 * - CreateAlembicRegister builds the one ordered register view keyed by FlowID;
 *   RegisterAlembicFlow/GetAlembicFlow/ContainsAlembicFlow/AlembicRegisterLength/
 *   AlembicRegisterIsEmpty/AlembicRegisterFlows/AlembicRegisterIDs/
 *   AlembicFlowsByTransformation/AlembicFlowsByOwner/AlembicFlowsByState are its typed operations.
 * - AlembicRegisterTravel/AlembicRegisterGeneticDistance/AlembicRegisterReuse/
 *   AlembicRegisterConsolidations/AlembicRegisterDeletions/AlembicRegisterMeasure/
 *   AlembicRegisterBenchmark/ToAlembicBenchmarkReport project the same ratios and 1 flow = 1 C
 *   ContainerMeasure the Rust owner computes; AlembicScore and AlembicBenchmarkIsAligned derive
 *   the same travel-weighted score and alignment predicate.
 * - ValidateAlembicFlow/ValidateAlembicRegister/ValidateAlembicBenchmark and
 *   ValidateAlembicBenchmarkReport enforce the same structural and ratio laws as Rust.
 * - All rows reuse Function/Container.ts and Interface/Alembic.ts; no parallel table or root exists.
 *
 * ## Limits
 *
 * - Pure constructors and in-memory views; no persistence, timers or transport.
 * - The closed Alembic law rows A1-A8 stay with Rust Carrier::LawModel; this mirror validates
 *   structure, ratios and benchmark alignment only.
 */

import {
	CreateContainer,
	CreateContainerMeasure,
	CreateContainerRatio,
	CreateContainerScore,
	ToContainerCount,
	ToContainerWeight,
} from "./Container.js";

import type {
	ContainerCount,
	ContainerMeasure,
	ContainerRatio,
	ContainerScore,
	NoticeStatus,
} from "../Interface/Container.js";

import type {
	AlembicBenchmark,
	AlembicBenchmarkReport,
	AlembicBenchmarkReportKind,
	AlembicFlow,
	AlembicFlowKind,
	AlembicFlowRow,
	AlembicRegister,
	AlembicRegisterKind,
	AlembicTransformation as AlembicTransformationType,
} from "../Interface/Alembic.js";

import type { TypeRelationRow } from "../Interface/Ontology.js";

/** Zero Container ratio (0/0). */
const ZeroRatio = (): ContainerRatio =>
	CreateContainerRatio(ToContainerCount(0), ToContainerCount(0));

/** Ratio value; zero for an empty denominator (mirrors Rust ContainerRatio::Ratio). */
export const AlembicRatioValue = (Ratio: ContainerRatio): number =>
	Ratio.Denominator === 0 ? 0 : Ratio.Numerator / Ratio.Denominator;

/** Build one alembic flow with default ratios and Declared state (mirrors AlembicFlow::New). */
export const CreateAlembicFlow = (
	FlowID: string,
	Name: string,
	Transformation: AlembicTransformationType,
	Source: string,
	Target: string,
	Owner: string,
): AlembicFlow =>
	CreateContainer<AlembicFlowKind>(
		FlowID,
		{
			FlowID,
			Name,
			Transformation,
			Touched: [],
			Source,
			Target,
			CanonicalRestatement: "",
			Generalized: "",
			ReuseLinks: [],
			Witness: "",
			Preserved: false,
			Travel: ZeroRatio(),
			GeneticDistance: ZeroRatio(),
			Consolidations: [],
			Deletions: [],
			Owner,
			FollowUps: [],
			State: "Declared",
		},
		{ Status: "Declared" },
	);

/** Return a flow with a patched body row, preserving identity and lifecycle status. */
const UpdateAlembicFlow = (Flow: AlembicFlow, Patch: Partial<AlembicFlowRow>): AlembicFlow =>
	CreateContainer<AlembicFlowKind>(
		Flow.NoticeID,
		{ ...Flow.Body, ...Patch },
		{ Status: Flow.Status },
	);

/** Add one touched file/type/flow identity. */
export const WithTouched = (Flow: AlembicFlow, Touched: string): AlembicFlow =>
	UpdateAlembicFlow(Flow, { Touched: [...Flow.Body.Touched, Touched] });

/** Set the canonical Container/Carrier/Ontology restatement. */
export const WithRestatement = (Flow: AlembicFlow, Restatement: string): AlembicFlow =>
	UpdateAlembicFlow(Flow, { CanonicalRestatement: Restatement });

/** Set the generalized reusable type/framework. */
export const WithGeneralized = (Flow: AlembicFlow, Generalized: string): AlembicFlow =>
	UpdateAlembicFlow(Flow, { Generalized });

/** Add one typed reuse link row. */
export const WithReuseLink = (Flow: AlembicFlow, Relation: TypeRelationRow): AlembicFlow =>
	UpdateAlembicFlow(Flow, { ReuseLinks: [...Flow.Body.ReuseLinks, Relation] });

/** Set the preservation witness and preserved flag. */
export const WithWitness = (Flow: AlembicFlow, Preserved: boolean, Witness: string): AlembicFlow =>
	UpdateAlembicFlow(Flow, { Preserved, Witness });

/** Set the travel ratio (reused realizations / possible contexts). */
export const WithTravel = (Flow: AlembicFlow, Numerator: number, Denominator: number): AlembicFlow =>
	UpdateAlembicFlow(Flow, { Travel: CreateContainerRatio(ToContainerCount(Numerator), ToContainerCount(Denominator)) });

/** Set the genetic-distance ratio (divergent or duplicated concepts / total concepts). */
export const WithGeneticDistance = (Flow: AlembicFlow, Numerator: number, Denominator: number): AlembicFlow =>
	UpdateAlembicFlow(Flow, { GeneticDistance: CreateContainerRatio(ToContainerCount(Numerator), ToContainerCount(Denominator)) });

/** Add one consolidation entry. */
export const WithConsolidation = (Flow: AlembicFlow, Consolidation: string): AlembicFlow =>
	UpdateAlembicFlow(Flow, { Consolidations: [...Flow.Body.Consolidations, Consolidation] });

/** Add one deletion entry. */
export const WithDeletion = (Flow: AlembicFlow, Deletion: string): AlembicFlow =>
	UpdateAlembicFlow(Flow, { Deletions: [...Flow.Body.Deletions, Deletion] });

/** Add one shared follow-up task identity. */
export const WithFollowUp = (Flow: AlembicFlow, FollowUp: string): AlembicFlow =>
	UpdateAlembicFlow(Flow, { FollowUps: [...Flow.Body.FollowUps, FollowUp] });

/** Set the canonical lifecycle state. */
export const WithState = (Flow: AlembicFlow, State: NoticeStatus): AlembicFlow =>
	UpdateAlembicFlow(Flow, { State });

/** Whether the flow is preserved and implemented/reachable/verified (mirrors AlembicFlow::Is_Complete). */
export const AlembicFlowIsComplete = (Flow: AlembicFlow): boolean =>
	Flow.Body.Preserved &&
	(Flow.Body.State === "Implemented" || Flow.Body.State === "Reachable" || Flow.Body.State === "Verified");

/** Count this flow as one Container unit (1 C). */
export const AlembicFlowContainerCount = (_Flow: AlembicFlow): ContainerCount => ToContainerCount(1);

/** Build the empty canonical alembic register view (mirrors AlembicRegister::New). */
export const CreateAlembicRegister = (): AlembicRegister =>
	CreateContainer<AlembicRegisterKind>("AlembicRegister:Land", {
		RegisterID: "AlembicRegister:Land",
		Name: "Alembic",
		Flows: new Map<string, AlembicFlow>(),
	});

/** Insert or replace one alembic flow keyed by its FlowID. */
export const RegisterAlembicFlow = (Register: AlembicRegister, Flow: AlembicFlow): AlembicRegister => {
	const Flows = new Map<string, AlembicFlow>(Register.Body.Flows);
	Flows.set(Flow.Body.FlowID, Flow);
	return CreateContainer<AlembicRegisterKind>(Register.NoticeID, { ...Register.Body, Flows }, { Status: Register.Status });
};

/** Builder form of RegisterAlembicFlow. */
export const WithAlembicFlow = RegisterAlembicFlow;

/** Look up one alembic flow by FlowID. */
export const GetAlembicFlow = (Register: AlembicRegister, FlowID: string): AlembicFlow | undefined =>
	Register.Body.Flows.get(FlowID);

/** Whether one alembic flow exists for a FlowID. */
export const ContainsAlembicFlow = (Register: AlembicRegister, FlowID: string): boolean =>
	Register.Body.Flows.has(FlowID);

/** Number of alembic flows. */
export const AlembicRegisterLength = (Register: AlembicRegister): number => Register.Body.Flows.size;

/** Whether the register holds no alembic flows. */
export const AlembicRegisterIsEmpty = (Register: AlembicRegister): boolean => Register.Body.Flows.size === 0;

/** Every alembic flow in ordered FlowID order. */
export const AlembicRegisterFlows = (Register: AlembicRegister): readonly AlembicFlow[] =>
	[...Register.Body.Flows.values()].sort((Left, Right) =>
		Left.Body.FlowID < Right.Body.FlowID ? -1 : Left.Body.FlowID > Right.Body.FlowID ? 1 : 0,
	);

/** Every registered FlowID in ordered order. */
export const AlembicRegisterIDs = (Register: AlembicRegister): readonly string[] =>
	AlembicRegisterFlows(Register).map((Flow) => Flow.Body.FlowID);

/** Flows applying one closed alembic transformation. */
export const AlembicFlowsByTransformation = (
	Register: AlembicRegister,
	Transformation: AlembicTransformationType,
): readonly AlembicFlow[] =>
	AlembicRegisterFlows(Register).filter((Flow) => Flow.Body.Transformation === Transformation);

/** Flows owned by one owner. */
export const AlembicFlowsByOwner = (Register: AlembicRegister, Owner: string): readonly AlembicFlow[] =>
	AlembicRegisterFlows(Register).filter((Flow) => Flow.Body.Owner === Owner);

/** Flows in one canonical lifecycle state. */
export const AlembicFlowsByState = (Register: AlembicRegister, State: NoticeStatus): readonly AlembicFlow[] =>
	AlembicRegisterFlows(Register).filter((Flow) => Flow.Body.State === State);

/** Sum one ratio slot over every flow (disjoint-set additivity). */
const SumAlembicRatio = (
	Flows: readonly AlembicFlow[],
	Pick: (Flow: AlembicFlow) => ContainerRatio,
): ContainerRatio => {
	let Numerator = 0;
	let Denominator = 0;
	for (const Flow of Flows) {
		const Ratio = Pick(Flow);
		Numerator += Ratio.Numerator;
		Denominator += Ratio.Denominator;
	}
	return CreateContainerRatio(ToContainerCount(Numerator), ToContainerCount(Denominator));
};

/** Aggregate travel ratio: reused realizations / possible contexts. */
export const AlembicRegisterTravel = (Register: AlembicRegister): ContainerRatio =>
	SumAlembicRatio(AlembicRegisterFlows(Register), (Flow) => Flow.Body.Travel);

/** Aggregate genetic-distance ratio: divergent or duplicated concepts / total concepts. */
export const AlembicRegisterGeneticDistance = (Register: AlembicRegister): ContainerRatio =>
	SumAlembicRatio(AlembicRegisterFlows(Register), (Flow) => Flow.Body.GeneticDistance);

/** Reuse ratio: flows carrying at least one typed reuse link / all flows. */
export const AlembicRegisterReuse = (Register: AlembicRegister): ContainerRatio => {
	const Flows = AlembicRegisterFlows(Register);
	const Reused = Flows.filter((Flow) => Flow.Body.ReuseLinks.length > 0).length;
	return CreateContainerRatio(ToContainerCount(Reused), ToContainerCount(Flows.length));
};

/** Total consolidations recorded across flows. */
export const AlembicRegisterConsolidations = (Register: AlembicRegister): ContainerCount =>
	ToContainerCount(AlembicRegisterFlows(Register).reduce((Total, Flow) => Total + Flow.Body.Consolidations.length, 0));

/** Total deletions recorded across flows. */
export const AlembicRegisterDeletions = (Register: AlembicRegister): ContainerCount =>
	ToContainerCount(AlembicRegisterFlows(Register).reduce((Total, Flow) => Total + Flow.Body.Deletions.length, 0));

/** Measure the register in Container units (1 flow = 1 C). */
export const AlembicRegisterMeasure = (Register: AlembicRegister): ContainerMeasure => {
	const Flows = AlembicRegisterFlows(Register);
	const Total = Flows.length;
	const Covered = Flows.filter(
		(Flow) =>
			Flow.Body.Travel.Numerator <= Flow.Body.Travel.Denominator &&
			Flow.Body.GeneticDistance.Numerator <= Flow.Body.GeneticDistance.Denominator &&
			Flow.Body.CanonicalRestatement.trim().length > 0,
	).length;
	const Fulfilled = Flows.filter((Flow) => AlembicFlowIsComplete(Flow)).length;
	const Disabled = Flows.filter((Flow) => Flow.Body.State === "Disabled").length;
	const Weight = Flows.reduce((Sum, Flow) => Sum + Flow.Body.ReuseLinks.length, 0);
	const Travel = AlembicRegisterTravel(Register);
	const Distance = AlembicRegisterGeneticDistance(Register);
	const Score = Math.min(100, Math.max(0, AlembicRatioValue(Travel) * (1 - AlembicRatioValue(Distance)) * 100));
	return CreateContainerMeasure(
		ToContainerCount(Total),
		ToContainerWeight(Weight),
		CreateContainerRatio(ToContainerCount(Covered), ToContainerCount(Total)),
		CreateContainerRatio(ToContainerCount(Fulfilled), ToContainerCount(Total)),
		CreateContainerScore(Score, ToContainerWeight(Weight)),
		ToContainerCount(Disabled),
	);
};

/** Compute the travel/genetic-distance benchmark over every flow. */
export const AlembicRegisterBenchmark = (Register: AlembicRegister): AlembicBenchmark => {
	const Flows = AlembicRegisterFlows(Register);
	return {
		Flows: ToContainerCount(Flows.length),
		Travel: AlembicRegisterTravel(Register),
		GeneticDistance: AlembicRegisterGeneticDistance(Register),
		Reuse: AlembicRegisterReuse(Register),
		Consolidations: AlembicRegisterConsolidations(Register),
		Deletions: AlembicRegisterDeletions(Register),
		Measure: AlembicRegisterMeasure(Register),
		Complete: Flows.every((Flow) => AlembicFlowIsComplete(Flow)),
	};
};

/** Project the benchmark to a typed report Container row. */
export const ToAlembicBenchmarkReport = (Register: AlembicRegister): AlembicBenchmarkReport =>
	CreateContainer<AlembicBenchmarkReportKind>(
		"AlembicBenchmarkReport:Land",
		{
			ReportID: "AlembicBenchmarkReport:Land",
			Owner: "AlembicRegister",
			Benchmark: AlembicRegisterBenchmark(Register),
			Evidence: "static alembic register benchmark (verification deferred)",
			State: "Implemented",
		},
		{ Status: "Implemented" },
	);

/** Alembicness score (0..=100): travel weighted by preserved generality (1 - genetic distance). */
export const AlembicScore = (Benchmark: AlembicBenchmark): ContainerScore =>
	CreateContainerScore(
		Math.min(100, Math.max(0, AlembicRatioValue(Benchmark.Travel) * (1 - AlembicRatioValue(Benchmark.GeneticDistance)) * 100)),
		Benchmark.Measure.Weight,
	);

/** Whether travel is high and genetic distance is low in ContainerRatio terms. */
export const AlembicBenchmarkIsAligned = (Benchmark: AlembicBenchmark): boolean =>
	AlembicRatioValue(Benchmark.Travel) >= 0.5 &&
	AlembicRatioValue(Benchmark.GeneticDistance) <= 0.5 &&
	ValidateAlembicBenchmark(Benchmark).length === 0;

/** Validate one alembic flow body: required slots, preservation witness, ratio laws and typed links. */
export const ValidateAlembicFlow = (Flow: AlembicFlow): readonly string[] => {
	const Errors: string[] = [];
	const Body = Flow.Body;
	if (Body.FlowID.trim().length === 0) Errors.push("alembic-flow: FlowID must not be empty");
	if (Body.Name.trim().length === 0) Errors.push("alembic-flow: Name must not be empty");
	if (Body.Owner.trim().length === 0) Errors.push("alembic-flow: Owner must not be empty");
	if (Body.Source.trim().length === 0 || Body.Target.trim().length === 0) Errors.push(`alembic-flow: ${Body.FlowID} needs Source and Target identities`);
	if (Body.CanonicalRestatement.trim().length === 0) Errors.push(`alembic-flow: ${Body.FlowID} needs a canonical restatement`);
	if (Body.Generalized.trim().length === 0) Errors.push(`alembic-flow: ${Body.FlowID} needs a generalized reusable type/framework`);
	if (Body.Touched.length === 0) Errors.push(`alembic-flow: ${Body.FlowID} touches no file/type/flow`);
	if (Body.Preserved && Body.Witness.trim().length === 0) Errors.push(`alembic-flow: ${Body.FlowID} cannot preserve semantics without a witness`);
	if (Body.Travel.Numerator > Body.Travel.Denominator) Errors.push(`alembic-flow: ${Body.FlowID} travel numerator exceeds denominator`);
	if (Body.GeneticDistance.Numerator > Body.GeneticDistance.Denominator) Errors.push(`alembic-flow: ${Body.FlowID} genetic-distance numerator exceeds denominator`);
	if (Body.Consolidations.some((Each) => Each.trim().length === 0)) Errors.push(`alembic-flow: ${Body.FlowID} has an empty consolidation entry`);
	if (Body.Deletions.some((Each) => Each.trim().length === 0)) Errors.push(`alembic-flow: ${Body.FlowID} has an empty deletion entry`);
	if (Body.FollowUps.some((Each) => Each.trim().length === 0)) Errors.push(`alembic-flow: ${Body.FlowID} has an empty follow-up entry`);
	if ((Body.State === "Missing" || Body.State === "Stub") && Body.FollowUps.length === 0) Errors.push(`alembic-flow: ${Body.FlowID} is unresolved and names no shared follow-up`);
	return Errors;
};

/** Validate one alembic register: non-empty identity/name, keyed flows and every flow valid. */
export const ValidateAlembicRegister = (Register: AlembicRegister): readonly string[] => {
	const Errors: string[] = [];
	if (Register.Body.RegisterID.trim().length === 0) Errors.push("alembic-register: RegisterID must not be empty");
	if (Register.Body.Name.trim().length === 0) Errors.push("alembic-register: Name must not be empty");
	for (const [Key, Flow] of Register.Body.Flows) {
		if (Key !== Flow.Body.FlowID) Errors.push(`alembic-register: flow ${Flow.Body.FlowID} is keyed by ${Key}`);
		Errors.push(...ValidateAlembicFlow(Flow));
	}
	return Errors;
};

/** Validate one benchmark value: ratios, ratio laws, measure count and score. */
export const ValidateAlembicBenchmark = (Benchmark: AlembicBenchmark): readonly string[] => {
	const Errors: string[] = [];
	if (Benchmark.Travel.Numerator > Benchmark.Travel.Denominator) Errors.push("alembic-benchmark: travel numerator exceeds denominator");
	if (Benchmark.GeneticDistance.Numerator > Benchmark.GeneticDistance.Denominator) Errors.push("alembic-benchmark: genetic-distance numerator exceeds denominator");
	if (Benchmark.Reuse.Numerator > Benchmark.Reuse.Denominator) Errors.push("alembic-benchmark: reuse numerator exceeds denominator");
	if (Benchmark.Measure.Count !== Benchmark.Flows) Errors.push(`alembic-benchmark: measure count ${Benchmark.Measure.Count} does not match flows ${Benchmark.Flows}`);
	const Score = AlembicScore(Benchmark);
	if (!Number.isFinite(Score.Score) || Score.Score < 0 || Score.Score > 100) Errors.push("container-score: score must be finite and within 0..=100");
	return Errors;
};

/** Validate one benchmark report row. */
export const ValidateAlembicBenchmarkReport = (Report: AlembicBenchmarkReport): readonly string[] => {
	const Errors: string[] = [];
	if (Report.Body.ReportID.trim().length === 0) Errors.push("alembic-benchmark-report: ReportID must not be empty");
	if (Report.Body.Owner.trim().length === 0) Errors.push("alembic-benchmark-report: Owner must not be empty");
	Errors.push(...ValidateAlembicBenchmark(Report.Body.Benchmark));
	return Errors;
};
"#
}

use std::{fmt::Write as _, path::Path};

use ::Generator::{
	Codegen::Engine::Emit,
	Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum},
};
