//! # Validate::Check::Certificate_Literals: certificates are built and rendered through the shared provenance owner
//!
//! ## Contract
//!
//! - First-party Rust consumers MUST NOT construct a certificate with a
//!   `Hosted::Derivation::Certificate { ... }` literal or serialize one with
//!   `Hosted::Certificate::JSON(...)`. Certificates are built through
//!   `Hosted::Provenance::Emit::{Draft, Attach, JSON}` so the schema, machine,
//!   generator identity, regen command and canonical row order have one owner.
//! - Scanned roots: Maintain (including all of its leaf crates), Rest, Common,
//!   Exchange, Mountain and the Store/Hosted/Eliminate Substrate sources.
//!   Generated output, tests, fixtures, documentation, vendored code and
//!   `Target`/`node_modules` are excluded.
//! - A return type (`-> Hosted::Derivation::Certificate {`) is not a literal
//!   and is not reported.
//! - `MUST` report every hit, not stop at the first.
//! - `MUST` be registered in `Validate::Registry::All` (and declared in
//!   `Validate::Check`) to run in `Maintain Validate` and `Maintain Gate`.
//!
//! ## Limits
//!
//! - Line-oriented lexical scan: a token inside a string literal on a code line
//!   is reported, and `//` inside a string literal is not parsed as a comment.
//!   This intentionally favors a simple, strict gate over AST recovery for two
//!   unambiguous fully-qualified tokens.
//! - Only certificate construction and direct certificate JSON rendering are
//!   gated; generator-specific `Metadata` and `Inputs`/`Outputs` assembly stay
//!   with each generator.
//! - This validator's own file is excluded from the scan: its lexical tokens
//!   and negative-control tests name the literal builders but never construct a
//!   certificate.

/// This validator's own source. Its lexical tokens and negative-control tests
/// name the literal builders without constructing a certificate, so the
/// machinery file is not a consumer and is excluded from the scan.
const Self_Path:&str = "Element/Maintain/Configuration/Source/Validate/Check/Certificate_Literals.rs";

/// First-party Rust source roots scanned for literal certificate builders.
const Roots:&[&str] = &[
	"Element/Maintain/Configuration/Source",

	"Element/Maintain/Boundary/Source",

	"Element/Maintain/TelemetryStack/Source",

	"Element/Maintain/DecisionPolicy/Source",

	"Element/Maintain/Dependency/Source",

	"Element/Maintain/Facts/Source",

	"Element/Maintain/Fixture/Source",

	"Element/Maintain/Manifest/Source",

	"Element/Maintain/Manual/Source",

	"Element/Maintain/Mine/Source",

	"Element/Maintain/Plan/Source",

	"Element/Maintain/Receipt/Source",

	"Element/Maintain/Reconcile/Source",

	"Element/Maintain/Resolve/Source",

	"Element/Maintain/Serve/Source",

	"Element/Maintain/ServiceGraph/Source",

	"Element/Maintain/StateAuthority/Source",

	"Element/Maintain/Transfer/Source",

	"Element/Maintain/ValidateModel/Source",

	"Element/Maintain/Verify/Source",

	"Element/Maintain/Viewer/Source",

	"Element/Maintain/Watch/Source",

	"Element/Maintain/Derive/Source",

	"Element/Maintain/DeriveEditor/Source",

	"Element/Maintain/DeriveChannel/Source",

	"Element/Maintain/DeriveSkyChannel/Source",

	"Element/Maintain/DeriveHandler/Source",

	"Element/Maintain/DeriveDTO/Source",

	"Element/Maintain/DeriveReverse/Source",

	"Element/Maintain/DeriveTransport/Source",

	"Element/Maintain/DeriveImplementation/Source",

	"Element/Maintain/DeriveRun/Source",

	"Element/Maintain/DeriveFactKeys/Source",

	"Element/Maintain/DeriveDiscard/Source",

	"Element/Maintain/DeriveRuntime/Source",

	"Element/Maintain/DeriveTrack/Source",

	"Element/Maintain/Implementation/Source",

	"Element/Maintain/Generator/Source",

	"Element/Maintain/GeneratorRegistry/Source",

	"Element/Maintain/Runtime/Source",

	"Element/Maintain/CodegenEngine/Source",

	"Element/Maintain/CodegenOutput/Source",

	"Element/Maintain/CodegenProduct/Source",

	"Element/Maintain/CodegenSync/Source",

	"Element/Maintain/CodegenContract/Source",

	"Element/Maintain/CodegenDTO/Source",

	"Element/Maintain/CodegenDTOModel/Source",

	"Element/Maintain/CodegenTier/Source",

	"Element/Maintain/CodegenTransport/Source",

	"Element/Maintain/CodegenDiagnosticRegistry/Source",

	"Element/Maintain/CodegenDirectoryFence/Source",

	"Element/Maintain/CodegenEndpoint/Source",

	"Element/Maintain/CodegenEnvironmentDescriptor/Source",

	"Element/Maintain/CodegenEnvironmentRegistry/Source",

	"Element/Maintain/CodegenFramework/Source",

	"Element/Maintain/CodegenIdentity/Source",

	"Element/Maintain/CodegenLanguageFeatureSurface/Source",

	"Element/Maintain/CodegenMainThreadProtocol/Source",

	"Element/Maintain/CodegenObjectOwnership/Source",

	"Element/Maintain/CodegenPathLayout/Source",

	"Element/Maintain/CodegenProtocol/Source",

	"Element/Maintain/CodegenReverse/Source",

	"Element/Maintain/CodegenServices/Source",

	"Element/Maintain/CodegenSkyBridgeAdapters/Source",

	"Element/Maintain/CodegenTransport/Source",

	"Element/Maintain/CodegenTerminalRegistry/Source",

	"Element/Maintain/CodegenURISchemeRegistry/Source",

	"Element/Maintain/CodegenValueConverters/Source",

	"Element/Maintain/FeatureCore/Source",

	"Element/Maintain/Format/Source",

	"Element/Maintain/Icon/Source",

	"Element/Maintain/Knowledge/Source",

	"Element/Maintain/KnowledgeCore/Source",

	"Element/Maintain/PerformanceDocumentation/Source",

	"Element/Maintain/TemplateCore/Source",

	"Element/Maintain/ToolsCore/Source",

	"Element/Maintain/ConfigurationCore/Source",

	"Element/Maintain/PerformanceCore/Source",

	"Element/Maintain/Census/Source",

	"Element/Maintain/CLIEliminate/Source",

	"Element/Maintain/MaintainDeclaration/Source",

	"Element/Maintain/DocumentationCore/Source",

	"Element/Maintain/RunFallback/Source",

	"Element/Maintain/RunVariable/Source",

	"Element/Maintain/RunArgument/Source",

	"Element/Maintain/RunSwitch/Source",

	"Element/Maintain/BuildVariable/Source",

	"Element/Maintain/BuildFallback/Source",

	"Element/Maintain/BuildTarget/Source",

	"Element/Maintain/BuildEnvironment/Source",

	"Element/Maintain/BuildManifest/Source",

	"Element/Maintain/BuildError/Source",

	"Element/Maintain/BuildArgument/Source",

	"Element/Maintain/RunError/Source",

	"Element/Maintain/RunRender/Source",

	"Element/Maintain/RunWorkbench/Source",

	"Element/Maintain/RunMerge/Source",

	"Element/Maintain/RunProfileModel/Source",

	"Element/Maintain/RunResolve/Source",

	"Element/Maintain/RunLog/Source",

	"Element/Maintain/RunWatcher/Source",

	"Element/Maintain/RunConfig/Source",

	"Element/Maintain/RunProfile/Source",

	"Element/Maintain/LanguageAssociations/Source",

	"Element/Maintain/AssetTables/Source",

	"Element/Maintain/ContributionGraph/Source",

	"Element/Maintain/VerificationMatrix/Source",

	"Element/Maintain/FeatureMatrix/Source",

	"Element/Maintain/WorkspaceTopology/Source",

	"Element/Maintain/Compile/Source",

	"Element/Maintain/Grammar/Source",

	"Element/Maintain/Intake/Configuration/Source",

	"Element/Maintain/Oracle/Source",

	"Element/Maintain/Query/Source",

	"Element/Maintain/Release/Source",

	"Element/Maintain/Repository/Source",

	"Element/Maintain/Scenario/Source",

	"Element/Rest/Configuration/Source",

	"Element/Common/Configuration/Source",

	"Element/Exchange/Configuration/Source",

	"Element/Mountain/Configuration/Source",

	"Substrate/Store/Source",

	"Substrate/Hosted/Source",

	"Substrate/Eliminate/Source",
];

/// Directory names never descended into while scanning source roots.
const Ignore_Directories:&[&str] = &[
	"node_modules",

	"Target",

	"target",

	"Generated",

	"generated",

	"Documentation",

	"Test",

	"tests",

	"dist",

	".git",

	"Dependency",
];

/// Report every literal certificate construction and direct certificate JSON
/// rendering outside the shared provenance owner.
pub fn Run(Options:&Options::ValidateModelOptionsRow) -> Report::Report {

	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("certificate-literals");

	let mut Hits:Vec<String> = Vec::new();

	let mut Scanned:usize = 0;

	let Walk_Options = Walk_Options {
		Extensions:Some(&[".rs"]),

		Ignore_Directories,

		Ignore_File:None,

		Max_Bytes:None,
	};

	for Base in Roots {
		for File in Walk(&Root.join(Base), &Walk_Options) {
			let Relative = Relative_To(&Root, &File);

			if Relative == Self_Path {
				continue;
			}

			let Text = match Hosted::Scan::File::Text(&File) {
				Ok(Text) => Text,

				Err(_) => continue,
			};

			Scanned += 1;

			Hits.extend(Scan(&Relative, &Text));
		}
	}

	if Hits.is_empty() {
		Out.Pass(
			"no-literal-certificate-builders",

			&format!(
				"{Scanned} source file(s) scanned; certificates use Hosted::Provenance::Emit"
			),
		);
	} else {
		for Hit in &Hits {
			Out.Error("no-literal-certificate-builders", Hit);
		}
	}

	Out
}

/// Scan one source text and return one message per literal certificate site.
fn Scan(Relative:&str, Text:&str) -> Vec<String> {

	let mut Hits:Vec<String> = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		if Line.trim_start().starts_with("//") {
			continue;
		}

		let Literal = Line.contains("Hosted::Derivation::Certificate {")

			&& !Line.contains("-> Hosted::Derivation::Certificate {");

		if !Literal && !Line.contains("Hosted::Certificate::JSON(") {
			continue;
		}

		let Token = match Literal {
			true => "Hosted::Derivation::Certificate {",

			false => "Hosted::Certificate::JSON(",
		};

		Hits.push(format!(
			"{Relative}:{}: `{Token}`; build and render certificates through Hosted::Provenance::Emit::{{Draft, Attach, JSON}}",

			Index + 1
		));
	}

	Hits
}

#[cfg(test)]
mod Tests {
	use super::Scan;

	#[test]
	fn ScanFlagsLiteralBuilderAndDirectJSON() {
		let Hits = Scan(
			"Sample.rs",

			"let Certificate = Hosted::Derivation::Certificate {\nlet Text = Hosted::Certificate::JSON(&Certificate)?;\n",
		);

		assert_eq!(Hits.len(), 2, "{Hits:?}");

		assert!(Hits[0].contains("Hosted::Derivation::Certificate {"));

		assert!(Hits[1].contains("Hosted::Certificate::JSON("));
	}

	#[test]
	fn ScanAllowsReturnTypeAndEmitCalls() {
		assert!(Scan("Sample.rs", "fn Certificate() -> Hosted::Derivation::Certificate {\nlet mut Certificate = Hosted::Provenance::Emit::Draft(&Generator, &Key, &[]);\nlet Text = Hosted::Provenance::Emit::JSON(&Certificate)?;\n// Hosted::Derivation::Certificate { in a comment\n").is_empty());
	}
}

use ::ValidateModel::{
	Options,
	Report,
	Repository::{Relative_To, Walk, Walk_Options},
};
