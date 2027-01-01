//! # Validate::Check::Alembic_Register: Alembic Register, Alembic laws A1-A8, benchmark and projection gates
//!
//! ## Contract
//!
//! - Canonical owner: `Substrate/Carrier/Source/AlembicModel.rs` holds
//!   `AlembicFlow = Container<AlembicFlowSubject>`, `AlembicRegister =
//!   Container<AlembicRegisterKind>`, `AlembicBenchmark`,
//!   `AlembicBenchmarkReport = Container<AlembicBenchmarkReportKind>`, closed
//!   `AlembicTransformation`, `Seed_Rows`/`Seed_Register()` and Alembic laws
//!   A1-A8 (`LawKind` family `Alembic`).
//! - `Check_Register` validates one register through the one pure owner check
//!   `CodegenFramework::AlembicRegister::Validate_Register`: register
//!   validation, empty `Evaluate_Laws()` (A1-A8 hold), `Benchmark().Validate()`
//!   and `Is_Aligned()`, disjoint-set additivity of the
//!   travel/genetic-distance/reuse ratios and consolidation/deletion counts,
//!   ContainerMeasure count/weight/coverage/fulfillment/disabled equality,
//!   benchmark aggregate equality and benchmark report validity.
//! - `Check_No_Parallel_Registers` proves the single owner statically: no other
//!   scanned source defines an alembic seed table, seed function,
//!   flow/benchmark/register row type, and no other TypeScript file under
//!   Interface/Function defines an alembic mirror row.
//! - `Run` reports register laws, single-owner scan and the generated
//!   projection freshness of `Documentation/GitHub/AlembicRegister.md`,
//!   `Element/Common/TypeScript/Interface/Alembic.ts` and
//!   `Element/Common/TypeScript/Function/Alembic.ts` against
//!   `CodegenFramework::AlembicRegister::{Render_Register,
//!   Render_TypeScript_Interface, Render_TypeScript_Function}` (fresh, derived
//!   from `Seed_Register()` and the closed transformation family; never
//!   hand-authored).
//! - Negative controls inject a violated Alembic law (missing preservation
//!   witness, missing generalized type/framework) and an out-of-range ratio and
//!   prove the check refuses both while accepting the seed register.
//!
//! ## Limits
//!
//! - Static register evaluation and file freshness only; no compile,
//!   regeneration or runtime probe. Regeneration belongs to the authorized
//!   verification phase (`Maintain Codegen Alembic`, task-161).

/// One generated projection path with its fresh render.
pub fn Projections() -> Vec<(&'static str, String)> {
	vec![
		(
			::CodegenFramework::AlembicRegister::Register_Path,
			::CodegenFramework::AlembicRegister::Render_Register(),
		),
		(
			::CodegenFramework::AlembicRegister::Interface_Path,
			::CodegenFramework::AlembicRegister::Render_TypeScript_Interface(),
		),
		(
			::CodegenFramework::AlembicRegister::Function_Path,
			::CodegenFramework::AlembicRegister::Render_TypeScript_Function(),
		),
	]
}

/// Enforces the Alembic register laws over one typed register: validates,
/// requires every Alembic law A1-A8 to hold, validates and aligns the
/// benchmark, proves ratio additivity and measure/benchmark/report equality.
pub fn Check_Register(
	Register: &Common::Notice::AlembicRegister,
) -> Vec<String> {
	match ::CodegenFramework::AlembicRegister::Validate_Register(Register) {
		Ok(()) => Vec::new(),

		Err(Why) => vec![Why],
	}
}

/// Repository-relative canonical owner of the Alembic Register rows.
pub const Canonical_Owner: &str = "Substrate/Carrier/Source/AlembicModel.rs";

/// This validator's own source, whose token tables name the refused parallel
/// declarations.
pub const Validator_File: &str =
	"Element/Maintain/Configuration/Source/Validate/Check/Alembic_Register.rs";

/// Source roots scanned for a parallel alembic register or seed table.
pub const Scan_Roots: &[&str] = &[
	"Substrate/Carrier/Source",
	"Substrate/Store/Source",
	"Element/Maintain/Configuration/Source",
	"Element/Maintain/CodegenFramework/Source",
	"Element/Maintain/GeneratorRegistry/Source",
];

/// Tokens that would declare a parallel alembic seed table, seed function or
/// row type.
pub const Parallel_Tokens: &[&str] = &[
	"AlembicSeedRow {",
	"const Seed_Rows",
	"static Seed_Rows",
	"fn Seed_Rows",
	"fn Seed_Flows",
	"fn Seed_Register",
	"struct AlembicFlowRow",
	"struct AlembicRegisterRow",
	"struct AlembicBenchmarkReportRow",
	"struct AlembicBenchmark",
];

/// TypeScript mirror row tokens that only the two generated mirror files may
/// carry.
pub const Parallel_TS_Tokens: &[&str] = &[
	"AlembicFlowRow",
	"AlembicRegisterRow",
	"AlembicBenchmarkReportRow",
	"AlembicSeedRow",
	"SeedRows",
];

/// Static single-owner scan: refuses any parallel alembic seed table, register
/// table or mirror row.
pub fn Check_No_Parallel_Registers(Root: &std::path::Path) -> Vec<String> {
	let mut Errors: Vec<String> = Vec::new();

	let Files =
		match super::Container_Scan::Read_Tree(Root, Scan_Roots, &|Relative| {
			!super::Container_Scan::Is_Test_Path(Relative)
		}) {
			Ok(Files) => Files,

			Err(Why) => {
				return vec![format!(
					"alembic-register: canonical source roots cannot be read: {Why}"
				)];
			},
		};

	for File in &Files {
		if File.Relative == Canonical_Owner
			|| File.Relative == Validator_File
			|| super::Container_Scan::Is_Generated(&File.Text)
		{
			continue;
		}

		for Token in Parallel_Tokens {
			if File.Text.contains(*Token) {
				Errors.push(format!("alembic-register: '{}' declares a parallel alembic table/type token `{Token}`; the one owner is {Canonical_Owner}", File.Relative));
			}
		}
	}

	let Options = Walk_Options {
		Extensions: Some(&[".ts"]),

		Ignore_Directories: super::Container_Scan::Ignore_Directories,

		Ignore_File: None,

		Max_Bytes: None,
	};

	for Root_Relative in [
		"Element/Common/TypeScript/Interface",
		"Element/Common/TypeScript/Function",
	] {
		let Start = Root.join(Root_Relative);

		if !Is_Directory(&Start) {
			continue;
		}

		for At in Walk(&Start, &Options) {
			let Relative = Relative_To(Root, &At);

			if Relative == ::CodegenFramework::AlembicRegister::Interface_Path
				|| Relative
					== ::CodegenFramework::AlembicRegister::Function_Path
			{
				continue;
			}

			let Text = match Read_Text(&At) {
				Ok(Text) => Text,

				Err(Why) => {
					Errors.push(format!(
						"alembic-register: {Relative} cannot be read: {Why}"
					));

					continue;
				},
			};

			for Token in Parallel_TS_Tokens {
				if Text.contains(*Token) {
					Errors.push(format!("alembic-register: '{Relative}' declares a parallel alembic TypeScript row `{Token}`; the mirror owner is {} + {}", ::CodegenFramework::AlembicRegister::Interface_Path, ::CodegenFramework::AlembicRegister::Function_Path));
				}
			}
		}
	}

	Errors
}

/// Compares one generated projection with its fresh render.
pub fn Check_Fresh(
	Path: &str,

	Actual: Result<String, String>,

	Fresh: &str,
) -> Option<String> {
	match Actual {
		Ok(Text) if Text == Fresh => None,

		Ok(_) => {
			Some(format!(
				"alembic-register: '{Path}' differs from its fresh render; run `cargo run -q -p Maintain -- Codegen Alembic` in the authorized verification phase (task-161), never hand-edit"
			))
		},

		Err(Why) => {
			Some(format!("alembic-register: '{Path}' is unreadable: {Why}"))
		},
	}
}

/// Runs the Alembic Register law, single-owner and projection freshness gates.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("alembic-register");

	let Seed = Common::Notice::Seed_Register();

	let Errors = Check_Register(&Seed);

	if Errors.is_empty() {
		let Benchmark = Seed.Benchmark();

		Out.Pass("register-laws", &format!("{} alembic flow(s) validate; Alembic laws A1-A8 hold; benchmark travel {}/{} genetic distance {}/{} reuse {}/{} is valid and aligned; ratios are additive; measure counts {} flow(s) in Container units", Seed.Len(), Benchmark.Travel.Numerator.0, Benchmark.Travel.Denominator.0, Benchmark.GeneticDistance.Numerator.0, Benchmark.GeneticDistance.Denominator.0, Benchmark.Reuse.Numerator.0, Benchmark.Reuse.Denominator.0, Benchmark.Measure.Count.0));
	} else {
		for Error in &Errors {
			Out.Error("register-laws", Error);
		}
	}

	let Parallel = Check_No_Parallel_Registers(&Root);

	if Parallel.is_empty() {
		Out.Pass("single-owner", &format!("no parallel alembic seed table, register or TypeScript mirror row exists outside {Canonical_Owner} and the two generated mirror files"));
	} else {
		for Error in &Parallel {
			Out.Error("single-owner", Error);
		}
	}

	for (Path, Fresh) in Projections() {
		let Actual = std::fs::read_to_string(Root.join(Path))
			.map_err(|Why| format!("{Why}"));

		match Check_Fresh(Path, Actual, &Fresh) {
			None => {
				Out.Pass(
					"projection-fresh",
					&format!("{Path} equals the fresh Alembic projection"),
				)
			},

			Some(Error) => Out.Error("projection-fresh", &Error),
		}
	}

	Out
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn NegativeControlRejectsViolatedLawAndOutOfRangeRatio() {
		let Seed = Common::Notice::Seed_Register();

		assert!(Seed.Validate().is_ok());

		assert!(Check_Register(&Seed).is_empty());

		let mut Unfinished = Common::Notice::AlembicRegister::New();

		let mut Body = Seed.Flows()[0].Body.clone();

		Body.State = Common::Notice::NoticeStatus::Enum::Owned;

		Body.FollowUps.clear();

		Unfinished.Register(Common::Notice::AlembicFlow::From_Body(
			Body.FlowID.clone(),
			Body,
		));

		assert!(Unfinished.Validate().is_ok());

		assert!(!Unfinished.Evaluate_Laws().is_empty());

		assert!(!Check_Register(&Unfinished).is_empty());

		let mut Hidden_Distance = Common::Notice::AlembicRegister::New();

		let mut Body = Seed.Flows()[0].Body.clone();

		Body.GeneticDistance = Common::Notice::ContainerRatio::New(
			Common::Notice::ContainerCount::New(1),
			Common::Notice::ContainerCount::New(4),
		);

		Body.FollowUps.clear();

		Hidden_Distance.Register(Common::Notice::AlembicFlow::From_Body(
			Body.FlowID.clone(),
			Body,
		));

		assert!(Hidden_Distance.Validate().is_ok());

		assert!(!Hidden_Distance.Evaluate_Laws().is_empty());

		assert!(!Check_Register(&Hidden_Distance).is_empty());

		let mut Out_Of_Range = Common::Notice::AlembicRegister::New();

		let mut Body = Seed.Flows()[0].Body.clone();

		Body.Travel = Common::Notice::ContainerRatio::New(
			Common::Notice::ContainerCount::New(9),
			Common::Notice::ContainerCount::New(8),
		);

		Out_Of_Range.Register(Common::Notice::AlembicFlow::From_Body(
			Body.FlowID.clone(),
			Body,
		));

		assert!(!Check_Register(&Out_Of_Range).is_empty());

		let mut Bad_Benchmark = Seed.Benchmark();

		Bad_Benchmark.Travel = Common::Notice::ContainerRatio::New(
			Common::Notice::ContainerCount::New(9),
			Common::Notice::ContainerCount::New(8),
		);

		assert!(Bad_Benchmark.Validate().is_err());

		assert!(!Bad_Benchmark.Is_Aligned());
	}

	#[test]
	fn NegativeControlRejectsStaleProjection() {
		assert!(Check_Fresh("x", Ok(String::from("old")), "new").is_some());

		assert!(Check_Fresh("x", Ok(String::from("new")), "new").is_none());

		assert!(
			Check_Fresh("x", Err(String::from("missing")), "new").is_some()
		);
	}
}

use ::ValidateModel::{
	Options,
	Report,
	Repository::{Is_Directory, Read_Text, Relative_To, Walk, Walk_Options},
};
