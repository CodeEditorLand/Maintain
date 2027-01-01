//! # VerificationMatrix::Registry: the authored invariant, gate, test, probe, evidence and negative-control table
//!
//! ## Contract
//!
//! - `Rows()`: the authored invariant rows. Each one maps an ownership
//!   invariant, contract invariant or bug-class rule to the structural gates,
//!   tests, packaged probes, evidence and negative controls that verify it;
//!   rows also cover the Rest fact families and the generated VS Code
//!   absorption consumers (Rest.Fact.* and Mountain.Consumer.* ledger rows).
//! - `Generated_Rows(Descriptors)`: the procedural coverage rows for every
//!   registered validator and derivation gate, derived from the canonical
//!   registry descriptors (`::Validate::Registry::Validators` and
//!   `::Validate::Registry::Derivation_Gates` through Maintain's
//!   `VerificationMatrix::Rows`). Coverage never depends on a hand-maintained
//!   validator/gate list: a new registered validator or derivation gate is
//!   covered the moment it is registered.
//! - `Gate_Inputs()`: explicit input declarations (files, owners, digests) for
//!   every named `Gate::Fn` gate referenced by the matrix rows or ledger gates,
//!   so change-impact selection maps changed files and generator rows to those
//!   gates without falling back to the full matrix.
//! - `Gaps()`: known bug-class rules whose validator module exists but is not
//!   registered yet, or whose validator does not exist yet. These are reported
//!   as missing-check findings by the validator and are not claimed as covered
//!   matrix rows.
//! - `MUST` name only real owners: `Validate::Registry` validators, `Gate::Fn`
//!   gates, built-in scenarios in `Scenario::Builtin`, test anchors that exist
//!   on disk, and evidence artifacts that exist or are output templates written
//!   by `Maintain Test --Scenario`.
//!
//! ## Limits
//!
//! - Static authored rows only; the gate validates references against the tree.
//!   Adding a validator or packaged conformance scenario without adding its row
//!   makes `VerificationMatrix::Gate::Check` fail.

const fn Validator(Name: &'static str) -> Gate_Reference {
	Gate_Reference { Kind: Gate_Kind::Validator, Name }
}

const fn Gate(Name: &'static str) -> Gate_Reference {
	Gate_Reference { Kind: Gate_Kind::Gate, Name }
}

const fn Test(Path: &'static str, Name: &'static str) -> Test_Reference {
	Test_Reference { Path, Name }
}

const fn Scenario_Control(Reference: &'static str) -> Negative_Control {
	Negative_Control { Kind: Control_Kind::Scenario, Reference }
}

const fn Unit_Control(Reference: &'static str) -> Negative_Control {
	Negative_Control { Kind: Control_Kind::Unit_Test, Reference }
}

const fn Vitest_Control(Reference: &'static str) -> Negative_Control {
	Negative_Control { Kind: Control_Kind::Vitest_Test, Reference }
}

const fn Evidence(
	Schema: &'static str,

	Path: &'static str,
) -> Evidence_Reference {
	Evidence_Reference { Schema, Path }
}

const fn Probe(
	Scenario: &'static str,

	Token: &'static str,

	Evidence: &'static [Evidence_Reference],

	Negative_Controls: &'static [Negative_Control],
) -> Probe_Reference {
	Probe_Reference { Scenario, Token, Evidence, Negative_Controls }
}

const OWNERSHIP_EVIDENCE: &[Evidence_Reference] = &[Evidence(
	"Land.Ownership/1",
	".config/land/generated/ownership/Ownership.toml",
)];

const PROBE_EVIDENCE: &[Evidence_Reference] = &[
	Evidence("land.verification.outcome/1", "<Output stem>.outcomes.json"),
	Evidence("land.scenario-runner.report/1", "<Output>"),
];

const REPORT_EVIDENCE: &[Evidence_Reference] =
	&[Evidence("land.scenario-runner.report/1", "<Output>")];

const PLAN_EVIDENCE: &[Evidence_Reference] = &[
	Evidence("land.scenario-runner.report/1", "<Output>"),
	Evidence("land.production-parity.report/1", "<Output stem>.parity.json"),
];

const RUNNER_NEGATIVE: &[Negative_Control] =
	&[Scenario_Control("runner-negative-control")];

const CONFORMANCE_NEGATIVE: &[Negative_Control] = &[
	Scenario_Control("runner-negative-control"),
	Unit_Control(
		"Element/Maintain/Test/Scenario.rs#Evaluates_Conformance_Invariants",
	),
	Unit_Control(
		"Element/Maintain/Test/Scenario.rs#Evaluates_Conformance_Effect_And_Exact_Identity_Invariants",
	),
];

const ASSERTION_NEGATIVE: &[Negative_Control] = &[
	Scenario_Control("runner-negative-control"),
	Unit_Control(
		"Element/Maintain/Test/Scenario.rs#Evaluates_Typed_Assertion_Rules",
	),
];

const PROBE_STATUS_ITEM: &[Probe_Reference] = &[Probe(
	"conformance-statusbar-prettier",
	"status-item-once",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_STATUSBAR_DUPLICATES: &[Probe_Reference] = &[Probe(
	"conformance-statusbar-prettier",
	"statusbar-duplicates-absent",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_DOM_IDS: &[Probe_Reference] = &[Probe(
	"conformance-dom-identity",
	"dom.ids.unique",
	PROBE_EVIDENCE,
	ASSERTION_NEGATIVE,
)];

const PROBE_SCM_PROVIDER: &[Probe_Reference] = &[Probe(
	"conformance-scm-git-changes",
	"scm-provider-once",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_SCM_ROWS: &[Probe_Reference] = &[Probe(
	"conformance-scm-git-changes",
	"scm-rows-match-git",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_GIT_ROUND_TRIP: &[Probe_Reference] = &[Probe(
	"conformance-scm-git-changes",
	"git-action-round-trip",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_EDIT_ONCE: &[Probe_Reference] = &[Probe(
	"conformance-extension-roundtrip",
	"edit.marker.once",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_FORMAT_ONCE: &[Probe_Reference] = &[Probe(
	"conformance-prettier-format-once",
	"editors.format.exact-text",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_TOAST_ONCE: &[Probe_Reference] = &[Probe(
	"conformance-extension-roundtrip",
	"toast-once-per-request",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_DIALOG_ONCE: &[Probe_Reference] = &[Probe(
	"conformance-extension-roundtrip",
	"dialog-once-per-request",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_COMMAND_ONCE: &[Probe_Reference] = &[Probe(
	"conformance-extension-roundtrip",
	"command-executed-once",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_LANGUAGE_PROVIDERS: &[Probe_Reference] = &[Probe(
	"conformance-language-providers",
	"language-providers-unique",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_EXTENSION_HOST_CLEAN: &[Probe_Reference] = &[Probe(
	"conformance-extension-host-log",
	"extension-host-clean",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_EXTENSION_SUITES: &[Probe_Reference] = &[Probe(
	"conformance-extension-suites",
	"extension-suites.passed-all",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_SESSION_SCOPE_RESTART: &[Probe_Reference] = &[Probe(
	"conformance-session-scope-restart",
	"restart-two-session-scope",
	PROBE_EVIDENCE,
	ASSERTION_NEGATIVE,
)];

const PROBE_TERMINAL: &[Probe_Reference] = &[Probe(
	"conformance-terminal",
	"terminal.marker.once",
	PROBE_EVIDENCE,
	ASSERTION_NEGATIVE,
)];

const PROBE_RUNTIME_ATTACH: &[Probe_Reference] = &[Probe(
	"runtime-probe-attach",
	"repl-ready",
	REPORT_EVIDENCE,
	RUNNER_NEGATIVE,
)];

const PROBE_PRODUCTION_PARITY: &[Probe_Reference] = &[Probe(
	"production-parity-plan",
	"parity-package",
	PLAN_EVIDENCE,
	RUNNER_NEGATIVE,
)];

const PROBE_PACKAGE_BINDING: &[Probe_Reference] = &[Probe(
	"conformance-package-binding",
	"package.binding",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const SCENARIO_TESTS: &[Test_Reference] = &[
	Test(
		"Element/Maintain/Test/Scenario.rs",
		"Evaluates_Conformance_Invariants",
	),
	Test(
		"Element/Maintain/Test/Scenario.rs",
		"Runs_The_Typed_Assertion_Negative_Control",
	),
];

const SCENARIO_PARSE_TESTS: &[Test_Reference] = &[
	Test("Element/Maintain/Test/Scenario.rs", "Parses_Every_Builtin_Scenario"),
	Test(
		"Element/Maintain/Test/Scenario.rs",
		"Parses_The_Conformance_Scenarios",
	),
];

const OWNERSHIP_TESTS: &str =
	"Element/Maintain/Configuration/Source/Ownership/Tests.rs";

const SIZE_BUDGET_TESTS: &str =
	"Element/Maintain/Configuration/Source/Ownership/Size/Tests.rs";

const VALIDATE_TESTS: &str = "Element/Maintain/Test/Validate.rs";

const PROVENANCE_TESTS: &str = "Element/Maintain/Test/Provenance.rs";

const SCENARIO_TESTS_FILE: &str = "Element/Maintain/Test/Scenario.rs";

const MATRIX_TESTS: &str =
	"Element/Maintain/Configuration/Source/VerificationMatrix/Tests.rs";

/// The authored verification matrix rows.
pub fn Rows() -> &'static [Row] {
	static ROWS: &[Row] = &[
		Row {
			ID: "ownership.artifact-producer",

			Kind: Invariant_Kind::Ownership_Invariant,

			Statement: "Every generated artifact has an owner and producer row in the generation ledger.",

			Source: "Element/Maintain/Configuration/Source/Ownership/Contract.rs#Finding_Artifact_Without_Producer",

			Structural_Gates: &[Validator("ownership")],

			Unit_Tests: &[Test(
				OWNERSHIP_TESTS,
				"Check_Refuses_Artifact_Without_Producer",
			)],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: OWNERSHIP_EVIDENCE,

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Configuration/Source/Ownership/Tests.rs#Check_Refuses_Artifact_Without_Producer",
			)],
		},
		Row {
			ID: "ownership.missing-artifact",

			Kind: Invariant_Kind::Ownership_Invariant,

			Statement: "Every declared checked-in generated output exists on disk.",

			Source: "Element/Maintain/Configuration/Source/Ownership/Contract.rs#Finding_Missing_Artifact",

			Structural_Gates: &[Validator("ownership")],

			Unit_Tests: &[Test(
				VALIDATE_TESTS,
				"ownership_flags_declared_checked_in_output_missing_on_disk",
			)],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: OWNERSHIP_EVIDENCE,

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/Validate.rs#ownership_flags_declared_checked_in_output_missing_on_disk",
			)],
		},
		Row {
			ID: "ownership.write-outside-owned-path",

			Kind: Invariant_Kind::Ownership_Invariant,

			Statement: "A producer source references only its declared generated outputs and declared inputs.",

			Source: "Element/Maintain/Configuration/Source/Ownership/Contract.rs#Finding_Write_Outside_Owned_Path",

			Structural_Gates: &[Validator("ownership")],

			Unit_Tests: &[
				Test(OWNERSHIP_TESTS, "Check_Refuses_Write_Outside_Owned_Path"),
				Test(
					OWNERSHIP_TESTS,
					"Write_Reference_Refuses_Source_Relative_Literal_Outside_Owned_Paths",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: OWNERSHIP_EVIDENCE,

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Configuration/Source/Ownership/Tests.rs#Check_Refuses_Write_Outside_Owned_Path",
			)],
		},
		Row {
			ID: "ownership.consumer-read-undeclared",

			Kind: Invariant_Kind::Ownership_Invariant,

			Statement: "A consumer reads only artifacts declared for it as producer inputs or declared consumers.",

			Source: "Element/Maintain/Configuration/Source/Ownership/Contract.rs#Finding_Consumer_Read_Undeclared",

			Structural_Gates: &[Validator("ownership")],

			Unit_Tests: &[Test(
				OWNERSHIP_TESTS,
				"Check_Refuses_Consumer_Read_Undeclared",
			)],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: OWNERSHIP_EVIDENCE,

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Configuration/Source/Ownership/Tests.rs#Check_Refuses_Consumer_Read_Undeclared",
			)],
		},
		Row {
			ID: "ownership.internal-json",

			Kind: Invariant_Kind::Ownership_Invariant,

			Statement: "No new internal JSON artifact exists under an owned generated path; legacy JSON stays ratcheted.",

			Source: "Element/Maintain/Configuration/Source/Ownership/Contract.rs#Finding_Internal_JSON",

			Structural_Gates: &[
				Validator("ownership"),
				Validator("json-boundary"),
			],

			Unit_Tests: &[Test(OWNERSHIP_TESTS, "Check_Refuses_Internal_JSON")],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: OWNERSHIP_EVIDENCE,

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Configuration/Source/Ownership/Tests.rs#Check_Refuses_Internal_JSON",
			)],
		},
		Row {
			ID: "ownership.ratchet-shrink-only",

			Kind: Invariant_Kind::Ownership_Invariant,

			Statement: "The ownership ratchet has no legacy findings left, stays sorted and unique, and blocks every new finding.",

			Source: "Element/Maintain/Configuration/Source/Ownership/Ratchet.rs",

			Structural_Gates: &[Validator("ownership")],

			Unit_Tests: &[
				Test(
					OWNERSHIP_TESTS,
					"Check_Blocks_Declared_Internal_JSON_And_New_Orphan",
				),
				Test(
					OWNERSHIP_TESTS,
					"Check_Allows_Clean_Declared_Projections",
				),
				Test(
					OWNERSHIP_TESTS,
					"Ratchet_Is_Sorted_Unique_And_Shrink_Only",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: OWNERSHIP_EVIDENCE,

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Configuration/Source/Ownership/Tests.rs#Check_Blocks_Declared_Internal_JSON_And_New_Orphan",
			)],
		},
		Row {
			ID: "ownership.map-projection",

			Kind: Invariant_Kind::Ownership_Invariant,

			Statement: "The ownership map and its TOML artifact are deterministic and fresh.",

			Source: "Element/Maintain/Configuration/Source/Ownership/Render.rs",

			Structural_Gates: &[
				Validator("ownership"),
				Validator("provenance"),
			],

			Unit_Tests: &[
				Test(OWNERSHIP_TESTS, "Render_Is_Deterministic_And_Typed"),
				Test(OWNERSHIP_TESTS, "Emit_Writes_Only_Changed_Projections"),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: OWNERSHIP_EVIDENCE,

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Configuration/Source/Ownership/Tests.rs#Check_Refuses_Artifact_Without_Producer",
			)],
		},
		Row {
			ID: "ownership.size-budget",

			Kind: Invariant_Kind::Ownership_Invariant,

			Statement: "Generated Rust/TS tables, manifests, bundles, packages, databases and shared cache outputs stay within portable relative size ratchets; growth above tolerance requires an explicit relative allowance or baseline acceptance.",

			Source: "Element/Maintain/Configuration/Source/Ownership/Size/Contract.rs",

			Structural_Gates: &[Validator("ownership")],

			Unit_Tests: &[
				Test(
					SIZE_BUDGET_TESTS,
					"Evaluate_Flags_Unexplained_Growth_And_Accepts_Explained_Allowance",
				),
				Test(
					SIZE_BUDGET_TESTS,
					"Baseline_Rejects_Tampered_Digest_And_Unknown_Category",
				),
				Test(
					SIZE_BUDGET_TESTS,
					"Collect_Classifies_Generated_Artifacts_Bundles_Packages_Databases_And_Cache",
				),
				Test(
					SIZE_BUDGET_TESTS,
					"Allowance_Rejects_Missing_Reason_Invalid_Expiry_And_Expired_Rows",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/Configuration/Source/Ownership/Size/Tests.rs#Evaluate_Flags_Unexplained_Growth_And_Accepts_Explained_Allowance",
				),
				Unit_Control(
					"Element/Maintain/Configuration/Source/Ownership/Size/Tests.rs#Baseline_Rejects_Tampered_Digest_And_Unknown_Category",
				),
			],
		},
		Row {
			ID: "ownership.build-order",

			Kind: Invariant_Kind::Ownership_Invariant,

			Statement: "The producer/stage build-order graph is acyclic and declares every generated input.",

			Source: "Element/Maintain/Configuration/Source/Build/Order.rs",

			Structural_Gates: &[Validator("build-order")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Configuration/Source/Build/Order/Tests.rs",
					"Stages_Derive_Export_And_Legacy_Order_From_Declarations",
				),
				Test(
					"Element/Maintain/Configuration/Source/Build/Order/Tests.rs",
					"Build_Orders_Producers_By_Declared_Inputs_And_Aggregates",
				),
				Test(
					"Element/Maintain/Configuration/Source/Build/Order/Tests.rs",
					"Build_Maps_Facts_And_Derive_Producers_To_Stages",
				),
				Test(
					"Element/Maintain/Configuration/Source/Build/Order/Tests.rs",
					"Check_Refuses_Producer_Cycle",
				),
				Test(
					"Element/Maintain/Configuration/Source/Build/Order/Tests.rs",
					"Check_Refuses_Unowned_Generated_Input",
				),
				Test(
					"Element/Maintain/Configuration/Source/Build/Order/Tests.rs",
					"Check_Blocks_Unowned_Legacy_Input_After_Ratchet_Burndown",
				),
				Test(
					"Element/Maintain/Configuration/Source/Build/Order/Tests.rs",
					"Allowlisted_Duplicate_Producer_Read_Write_Path_Does_Not_Cycle",
				),
				Test(
					"Element/Maintain/Configuration/Source/Build/Order/Tests.rs",
					"Reader_Of_Allowlisted_Output_Keeps_Producer_Dependency",
				),
				Test(
					"Element/Maintain/Configuration/Source/Build/Order/Tests.rs",
					"Non_Allowlisted_Duplicate_Producer_Read_Write_Path_Still_Cycles",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/Configuration/Source/Build/Order/Tests.rs#Check_Refuses_Producer_Cycle",
				),
				Unit_Control(
					"Element/Maintain/Configuration/Source/Build/Order/Tests.rs#Check_Refuses_Unowned_Generated_Input",
				),
				Unit_Control(
					"Element/Maintain/Configuration/Source/Build/Order/Tests.rs#Non_Allowlisted_Duplicate_Producer_Read_Write_Path_Still_Cycles",
				),
			],
		},
		Row {
			ID: "ownership.workspace-topology",

			Kind: Invariant_Kind::Ownership_Invariant,

			Statement: "Workspace package exports, dependencies, tsconfig paths, source aliases and Cargo members agree with the topology projection.",

			Source: "Element/Maintain/WorkspaceTopology/Source/Library.rs",

			Structural_Gates: &[Validator("workspace-topology")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/WorkspaceTopology/Source/Tests.rs",
					"Relative_Path_Resolves_Source_Alias_Targets",
				),
				Test(
					"Element/Maintain/WorkspaceTopology/Source/Tests.rs",
					"Splice_Replaces_Nested_JSON_Member_And_Keeps_External_Entries",
				),
				Test(
					"Element/Maintain/WorkspaceTopology/Source/Tests.rs",
					"Splice_Inserts_Missing_Dependency_Member_Into_Existing_Group",
				),
				Test(
					"Element/Maintain/WorkspaceTopology/Source/Tests.rs",
					"Splice_Extracts_And_Replaces_Marked_Alias_Block",
				),
				Test(
					"Element/Maintain/WorkspaceTopology/Source/Tests.rs",
					"Owner_Declarations_Are_Internally_Consistent",
				),
				Test(
					"Element/Maintain/WorkspaceTopology/Source/Tests.rs",
					"Discovered_Crates_Expose_Internal_Members_And_Edges",
				),
				Test(
					VALIDATE_TESTS,
					"workspace_topology_audit_flags_export_tsconfig_cargo_member_and_workspace_dependency_drift",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/Validate.rs#workspace_topology_audit_flags_export_tsconfig_cargo_member_and_workspace_dependency_drift",
			)],
		},
		Row {
			ID: "ownership.service-graph",

			Kind: Invariant_Kind::Ownership_Invariant,

			Statement: "The static workbench DI, service bag and Tauri state graph resolve with no unowned registration.",

			Source: "Element/Maintain/ServiceGraph/Source/Check.rs",

			Structural_Gates: &[Validator("service-graph")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/ServiceGraph.rs",
					"Disabled_Impact_Reports_Service_Left_Without_Registrant",
				),
				Test(
					"Element/Maintain/Test/ServiceGraph.rs",
					"Validate_Land_Root_Reports_Summary",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/ServiceGraph.rs#Disabled_Impact_Reports_Service_Left_Without_Registrant",
			)],
		},
		Row {
			ID: "ownership.dependency-graph",

			Kind: Invariant_Kind::Ownership_Invariant,

			Statement: "Dependency graph policy and layering hold, with only recorded legacy debt.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Dependency_Graph.rs",

			Structural_Gates: &[Validator("dependency-graph")],

			Unit_Tests: &[Test(
				VALIDATE_TESTS,
				"dependency_graph_reports_unused_test_only_feature_workspace_and_legacy_debt",
			)],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/Validate.rs#dependency_graph_reports_unused_test_only_feature_workspace_and_legacy_debt",
			)],
		},
		Row {
			ID: "ownership.generator-scripts",

			Kind: Invariant_Kind::Ownership_Invariant,

			Statement: "No maintained generator or thin wrapper script lives under Element.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Generator_Scripts.rs",

			Structural_Gates: &[Validator("generator-scripts")],

			Unit_Tests: &[Test(
				VALIDATE_TESTS,
				"generator_scripts_flags_maintained_generators_and_wrappers_and_skips_generated_and_tests",
			)],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/Validate.rs#generator_scripts_flags_maintained_generators_and_wrappers_and_skips_generated_and_tests",
			)],
		},
		Row {
			ID: "ownership.shared-test-fixtures",

			Kind: Invariant_Kind::Ownership_Invariant,

			Statement: "Test targets across every Element and Substrate crate Test tree at any crate depth (including newly split Maintain leaf crates such as Dependency, ServiceGraph, KnowledgeCore, PerformanceDocumentation, PerformanceCore, TemplateCore, Manual, Facts, ToolsCore, ConfigurationCore, Census, CLIEliminate, MaintainDeclaration, DocumentationCore, RunFallback, RunVariable, RunArgument, RunSwitch, BuildVariable, BuildFallback, BuildTarget, BuildEnvironment, BuildManifest, BuildError, BuildArgument, RunError, RunRender, RunWorkbench, RunMerge, RunProfileModel, RunResolve, RunLog, RunWatcher, RunConfig, RunProfile, LanguageAssociations, AssetTables, ContributionGraph, VerificationMatrix, FeatureMatrix, WorkspaceTopology, ValidateModel and the Codegen/Derive clusters, Exchange, Vine, Cache, Mountain, Eliminate, Constructive and Connective) and inline Source unit tests in Maintain leaf crates (including nested Test/Tests directories, external #[cfg(test)] mod/path modules, nested external mod declarations and literal include! targets from test files or regions, and same-line or attribute-decorated #[cfg(test)], #[test] or #[tokio::test] modules, functions and other items) reuse the shared TestSupport environment, serial, capture, scratch and write owners instead of redefining local guards or ad-hoc temp_dir roots.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Duplicate_Guard.rs",

			Structural_Gates: &[Validator("duplicate-guard")],

			Unit_Tests: &[Test(
				VALIDATE_TESTS,
				"duplicate_guard_reports_local_guards_and_accepts_shared_owners",
			)],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/Validate.rs#duplicate_guard_reports_local_guards_and_accepts_shared_owners",
			)],
		},
		Row {
			ID: "contract.whole-file-read-guard",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Whole-file reads in Element and Substrate Source feed streaming owners (Digest::Stream, File::Same, CopyChanged, WriteChanged, BufReader parsers) instead of buffering purely to hash, compare or copy; contract-required bytes/text APIs are allowlisted with reasons.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Whole_File_Read.rs",

			Structural_Gates: &[Validator("whole-file-read")],

			Unit_Tests: &[Test(
				VALIDATE_TESTS,
				"whole_file_read_guard_flags_hash_compare_reads_and_accepts_streaming_owners",
			)],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/Validate.rs#whole_file_read_guard_flags_hash_compare_reads_and_accepts_streaming_owners",
			)],
		},
		Row {
			ID: "contract.feature-matrix",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Profile descriptors, route presets, icon variants, pairings, aliases, runtime defines and bundle DCE decisions agree with their authored owners.",

			Source: "Element/Maintain/Configuration/Source/FeatureMatrix.rs",

			Structural_Gates: &[
				Gate("TemplateCheck"),
				Gate("ProfileMatrixCheck"),
				Validator("defines"),
				Validator("bundle-dce"),
			],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/FeatureMatrix.rs",
					"cargo_features_of_maps_declared_tiers_and_flags",
				),
				Test(
					"Element/Maintain/Test/FeatureMatrix.rs",
					"mountain_manifest_declares_reactor_umbrella_and_cfg_refs",
				),
				Test(
					"Element/Maintain/Test/FeatureMatrix.rs",
					"matrix_derives_all_profiles_features_capabilities_and_knowledge",
				),
				Test(
					"Element/Maintain/Test/FeatureMatrix.rs",
					"matrix_is_deterministic_and_artifacts_are_stable",
				),
				Test(
					"Element/Maintain/Test/FeatureMatrix.rs",
					"domain_adapter_fingerprints_round_trips_and_renders_artifacts",
				),
				Test(
					"Element/Maintain/Test/FeatureMatrix.rs",
					"facts_reader_reports_sides_and_slices",
				),
				Test(
					"Element/Maintain/Test/FeatureMatrix.rs",
					"feature_matrix_validate_rejects_tampered_capability_and_missing_feature",
				),
				Test(
					VALIDATE_TESTS,
					"defines_flags_forbidden_client_environment_reads_and_missing_define_owners",
				),
				Test(
					VALIDATE_TESTS,
					"bundle_dce_flags_markers_and_budgets_in_built_assets",
				),
				Test(
					VALIDATE_TESTS,
					"template_profile_validation_folds_the_preset_and_icon_checks",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/Test/FeatureMatrix.rs#feature_matrix_validate_rejects_tampered_capability_and_missing_feature",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#defines_flags_forbidden_client_environment_reads_and_missing_define_owners",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#bundle_dce_flags_markers_and_budgets_in_built_assets",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#template_profile_validation_folds_the_preset_and_icon_checks",
				),
			],
		},
		Row {
			ID: "contract.tauri-surface",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Tauri commands, ACL, CSP, MIME, embedded scripts, lazy global API, vendored patches and config agree with generated facts.",

			Source: "Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",

			Structural_Gates: &[
				Validator("tauri-config"),
				Validator("tauri-surface"),
				Validator("tauri-scripts"),
				Validator("tauri-global-api"),
				Validator("tauri-patch-boundary"),
			],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Configuration/Source/Tools/TauriSurface/Tests.rs",
					"CapabilityPermissionsRejectUnknownAndRedundantGrants",
				),
				Test(
					"Element/Maintain/Configuration/Source/Tools/TauriSurface/Tests.rs",
					"ValidateCspRejectsUnknownDirectivesAndMalformedSources",
				),
				Test(
					"Element/Maintain/Configuration/Source/Tools/TauriSurface/Tests.rs",
					"ValidateMIMERowsRequiresUniqueSortedCanonicalRows",
				),
				Test(
					"Element/Maintain/Configuration/Source/Tools/TauriSurface/Tests.rs",
					"ProfileProjectionMapsFeaturesToExactCommandsAndCsp",
				),
				Test(
					"Element/Maintain/Configuration/Source/Tools/TauriSurface/Tests.rs",
					"AggregateDefaultArtifactsStillListEveryRegisteredCommand",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/Configuration/Source/Tools/TauriSurface/Tests.rs#CapabilityPermissionsRejectUnknownAndRedundantGrants",
				),
				Unit_Control(
					"Element/Maintain/Configuration/Source/Tools/TauriSurface/Tests.rs#ValidateCspRejectsUnknownDirectivesAndMalformedSources",
				),
				Unit_Control(
					"Element/Maintain/Configuration/Source/Tools/TauriSurface/Tests.rs#ValidateMIMERowsRequiresUniqueSortedCanonicalRows",
				),
			],
		},
		Row {
			ID: "contract.build-config",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Cargo and Tauri build configuration invariants hold.",

			Source: "Element/Maintain/ToolsCore/Source/BuildConfig.rs",

			Structural_Gates: &[Validator("build-config")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/ToolsCore/Source/BuildConfig/Tests.rs",
					"RepositoryBuildConfigPasses",
				),
				Test(
					"Element/Maintain/ToolsCore/Source/BuildConfig/Tests.rs",
					"ConfigProfileJobsAndLtoAreReported",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/ToolsCore/Source/BuildConfig/Tests.rs#ConfigProfileJobsAndLtoAreReported",
			)],
		},
		Row {
			ID: "contract.facts",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "The Rest fact snapshot exists, is fresh, and its derived fact key tables agree with protocol facts and Route.rs.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Facts.rs",

			Structural_Gates: &[Validator("facts"), Validator("fact-keys")],

			Unit_Tests: &[Test(
				"Element/Maintain/Configuration/Source/Validate/Check/Facts.rs",
				"Contribution_Registry_Accepts_Fresh_Artifacts_And_Refuses_Stale",
			)],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Configuration/Source/Validate/Check/Facts.rs#Contribution_Registry_Accepts_Fresh_Artifacts_And_Refuses_Stale",
			)],
		},
		Row {
			ID: "contract.knowledge-dce",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Knowledge DCE plan, certificate, state and route dispatch agree with their owners.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Knowledge_DCE_Parity.rs",

			Structural_Gates: &[Validator("knowledge-dce")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/KnowledgeDCE.rs",
					"overlays_parse_nested_tiers_and_product_flavor",
				),
				Test(
					"Element/Maintain/Test/KnowledgeDCE.rs",
					"pins_and_shim_levels_parse_the_authored_typescript",
				),
				Test(
					"Element/Maintain/Test/KnowledgeDCE.rs",
					"ingest_reuses_the_rust_tables_and_compiled_descriptors",
				),
				Test(
					"Element/Maintain/Test/KnowledgeDCE.rs",
					"machine_is_deterministic_complete_and_internally_consistent",
				),
				Test(
					"Element/Maintain/Test/KnowledgeDCE.rs",
					"stage_keys_change_when_a_decision_changes",
				),
				Test(
					"Element/Maintain/Test/KnowledgeDCE.rs",
					"canonical_and_pretty_json_are_sorted_key_deterministic",
				),
				Test(
					"Element/Maintain/Test/KnowledgeDCE.rs",
					"knowledge_dce_validator_skips_without_artifacts_and_flags_partial_artifacts",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/Test/KnowledgeDCE.rs#stage_keys_change_when_a_decision_changes",
				),
				Unit_Control(
					"Element/Maintain/Test/KnowledgeDCE.rs#knowledge_dce_validator_skips_without_artifacts_and_flags_partial_artifacts",
				),
			],
		},
		Row {
			ID: "contract.shared-framework",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Shared-framework hard rules and ratchet baselines hold.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Shared_Framework.rs",

			Structural_Gates: &[Validator("shared-framework")],

			Unit_Tests: &[
				Test(
					VALIDATE_TESTS,
					"fcd_scan_flags_authored_legacy_paths_and_ignores_generated_or_validator_owned_ones",
				),
				Test(
					VALIDATE_TESTS,
					"fcd_scan_reports_no_legacy_reference_in_the_authored_tree",
				),
				Test(
					VALIDATE_TESTS,
					"shared_framework_flags_fcd_placeholder_layering_and_ratchet_regressions",
				),
				Test(
					VALIDATE_TESTS,
					"shared_framework_update_baseline_locks_in_the_measured_counts",
				),
				Test(
					VALIDATE_TESTS,
					"shared_framework_extended_ratchets_flag_debt_and_respect_allowlists",
				),
				Test(
					VALIDATE_TESTS,
					"shared_framework_update_baseline_is_removal_only",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#fcd_scan_flags_authored_legacy_paths_and_ignores_generated_or_validator_owned_ones",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#shared_framework_flags_fcd_placeholder_layering_and_ratchet_regressions",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#shared_framework_extended_ratchets_flag_debt_and_respect_allowlists",
				),
			],
		},
		Row {
			ID: "contract.derivations",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Derivation catalog metadata, certificates and profile/feature matrix agree with the committed derivations.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Derivations.rs",

			Structural_Gates: &[Validator("derivations")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/Derivation/Registration.rs",
					"RegistryDrivesValidatorsGatesAndCLIVerbs",
				),
				Test(
					VALIDATE_TESTS,
					"derivations_flags_missing_ledger_and_fact_problems",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/Validate.rs#derivations_flags_missing_ledger_and_fact_problems",
			)],
		},
		Row {
			ID: "contract.provenance",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Generated-artifact provenance manifest digests and certificate coverage are fresh; declared generated outputs, output directories, JSON certificates, TOML metadata, protocol and npm configuration outputs carry no stale source/module paths, retired crate/module markers or template markers, with ledger producer/row regeneration guidance; registry metadata paths and cross-owner prefixes stay current.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Provenance.rs",

			Structural_Gates: &[Validator("provenance")],

			Unit_Tests: &[
				Test(PROVENANCE_TESTS, "LedgerRowsAreCertificateOrGateCovered"),
				Test(
					PROVENANCE_TESTS,
					"CertificateCoveredRowCountsAsCertificateCovered",
				),
				Test(
					PROVENANCE_TESTS,
					"CheckReportsTypedCoverageAndCertificateKinds",
				),
				Test(
					VALIDATE_TESTS,
					"provenance_generated_marker_scan_flags_stale_paths_and_markers_with_regen_guidance",
				),
				Test(
					VALIDATE_TESTS,
					"provenance_generated_scan_negative_controls_cover_directories_json_toml_and_module_siblings",
				),
				Test(
					VALIDATE_TESTS,
					"provenance_generated_scan_flags_retired_module_markers_with_regen_guidance",
				),
				Test(
					VALIDATE_TESTS,
					"provenance_generated_scan_flags_markers_in_json_and_toml_outputs",
				),
				Test(
					VALIDATE_TESTS,
					"provenance_generated_regen_commands_skip_empty_and_preserve_finding_order",
				),
				Test(
					VALIDATE_TESTS,
					"provenance_generated_regen_clause_guides_empty_command_to_producer_and_row",
				),
				Test(
					VALIDATE_TESTS,
					"provenance_generated_scan_leaves_std_map_code_tokens_to_bbtree_adoption",
				),
				Test(
					VALIDATE_TESTS,
					"provenance_generated_scan_covers_css_html_yaml_yml_outputs",
				),
				Test(
					VALIDATE_TESTS,
					"provenance_generated_scan_covers_tsx_outputs",
				),
				Test(
					VALIDATE_TESTS,
					"provenance_generated_scan_flags_markers_in_proto_npmrc_css_yaml_yml_outputs",
				),
				Test(
					VALIDATE_TESTS,
					"registry_metadata_paths_exist_and_have_no_retired_split_roots",
				),
				Test(
					VALIDATE_TESTS,
					"cross_owner_prefixes_exist_cover_verification_leaves_and_reject_retired_split_roots",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/Test/Provenance.rs#CoverageRequiresExplicitCertificatePolicy",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#provenance_generated_marker_scan_flags_stale_paths_and_markers_with_regen_guidance",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#provenance_generated_scan_negative_controls_cover_directories_json_toml_and_module_siblings",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#provenance_generated_scan_flags_retired_module_markers_with_regen_guidance",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#provenance_generated_scan_flags_markers_in_json_and_toml_outputs",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#provenance_generated_regen_commands_skip_empty_and_preserve_finding_order",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#provenance_generated_regen_clause_guides_empty_command_to_producer_and_row",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#provenance_generated_scan_leaves_std_map_code_tokens_to_bbtree_adoption",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#provenance_generated_scan_covers_css_html_yaml_yml_outputs",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#provenance_generated_scan_covers_tsx_outputs",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#provenance_generated_scan_flags_markers_in_proto_npmrc_css_yaml_yml_outputs",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#registry_metadata_paths_exist_and_have_no_retired_split_roots",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#cross_owner_prefixes_exist_cover_verification_leaves_and_reject_retired_split_roots",
				),
			],
		},
		Row {
			ID: "contract.dto-contracts",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "DTO wire names, aliases, optionality and certificate contracts agree with the generated contracts.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/DTO_Contracts.rs",

			Structural_Gates: &[Validator("dto-contracts")],

			Unit_Tests: &[
				Test(
					VALIDATE_TESTS,
					"dto_contracts_accepts_minimal_manifest_and_flags_structural_violations",
				),
				Test(
					"Element/Maintain/CodegenContract/Source/Contract/Tests.rs",
					"Renderers_Are_Deterministic_And_Provenanced",
				),
				Test(
					"Element/Maintain/CodegenContract/Source/Contract/Tests.rs",
					"Cross_Family_References_Stay_In_The_Shared_Module",
				),
				Test(
					"Element/Maintain/CodegenContract/Source/Contract/Tests.rs",
					"Schema_Rejects_Non_CamelCase_And_Alias_Collision",
				),
				Test(
					"Element/Maintain/Test/Codegen/DTOGenerator/Domain.rs",
					"DTO_Domain_Derives_Certified_Artifacts_And_Reuses_Memory_Cache",
				),
				Test(
					"Element/Maintain/Test/Codegen/DTOGenerator/Domain.rs",
					"SCM_And_QuickPick_Wire_Fields_Are_Derived",
				),
				Test(
					"Element/Maintain/Test/DTOManifest/Manifest/ClassificationManifestCoversEverySerdeSite.rs",
					"ClassificationManifestCoversEverySerdeSite",
				),
				Test(
					"Element/Maintain/Test/DTOManifest/Manifest/FamilyManifestIsWellFormed.rs",
					"FamilyManifestIsWellFormed",
				),
				Test(
					"Element/Maintain/Test/DTOManifest/Manifest/MappedCommonTargetsExist.rs",
					"MappedCommonTargetsExist",
				),
			],

			Vitest_Tests: &[
				Test(
					"Element/Common/tests/CrossLanguage.test.ts",
					"decodes canonical and legacy Output payloads and encodes canonical wire JSON",
				),
				Test(
					"Element/Common/tests/CrossLanguage.test.ts",
					"preserves compact runtime boundary errors and omission semantics",
				),
				Test(
					"Element/Common/tests/CrossLanguage.test.ts",
					"carries only the Output family and not other contract families",
				),
				Test(
					"Element/Common/tests/CrossLanguage.test.ts",
					"re-exports the same codec bindings as the split modules",
				),
				Test(
					"Element/Common/tests/CrossLanguage.test.ts",
					"round-trips arrays, tuples and referenced codecs through the shared runtime",
				),
				Test(
					"Element/Common/tests/CrossLanguage.test.ts",
					"omits optional nullable fields on both sides",
				),
				Test(
					"Element/Common/tests/CrossLanguage.test.ts",
					"round-trips AccessibilityInformation and the TreeView payload that embeds it",
				),
				Test(
					"Element/Common/tests/CrossLanguage.test.ts",
					"accepts null for required JSON fields and round-trips referenced codecs",
				),
				Test(
					"Element/Sky/Test/CrossLanguageSplit.test.ts",
					"loads only the Output DTO family module from the Sky bridge installer",
				),
				Test(
					"Element/Sky/Test/CrossLanguageSplit.test.ts",
					"re-exports the shared module and every family module from the compatibility barrel",
				),
			],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#dto_contracts_accepts_minimal_manifest_and_flags_structural_violations",
				),
				Unit_Control(
					"Element/Maintain/CodegenContract/Source/Contract/Tests.rs#Schema_Rejects_Non_CamelCase_And_Alias_Collision",
				),
				Vitest_Control(
					"Element/Common/tests/CrossLanguage.test.ts#preserves compact runtime boundary errors and omission semantics",
				),
			],
		},
		Row {
			ID: "contract.runtime-typescript",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Generated runtime TypeScript parses and matches its owners.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Runtime_Ts.rs",

			Structural_Gates: &[Validator("runtime-ts")],

			Unit_Tests: &[
				Test(
					VALIDATE_TESTS,
					"runtime_rust_hits_extract_use_trees_calls_and_nested_paths",
				),
				Test(
					VALIDATE_TESTS,
					"runtime_rust_hits_ignore_value_bindings_named_like_parser_crates",
				),
				Test(
					VALIDATE_TESTS,
					"runtime_ts_flags_runtime_parser_calls_and_client_imports",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#runtime_rust_hits_ignore_value_bindings_named_like_parser_crates",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#runtime_ts_flags_runtime_parser_calls_and_client_imports",
				),
			],
		},
		Row {
			ID: "contract.nls",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "NLS localization artifacts and typed projections are current.",

			Source: "Element/Maintain/ToolsCore/Source/NLS.rs",

			Structural_Gates: &[Validator("nls")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/ToolsCore/Source/NLS/Tests.rs",
					"ConsistentArtefactsPassEveryCheck",
				),
				Test(
					"Element/Maintain/ToolsCore/Source/NLS/Tests.rs",
					"MetadataMismatchAndMissingSlotAreReported",
				),
				Test(
					"Element/Maintain/ToolsCore/Source/NLS/Tests.rs",
					"LocaleMissingAndUnusedTranslationsAreReported",
				),
				Test(
					"Element/Maintain/ToolsCore/Source/NLS/Tests.rs",
					"ProjectionDriftReportsMissingAndStaleFilesWithoutWriting",
				),
				Test(
					"Element/Maintain/ToolsCore/Source/NLS/Tests.rs",
					"ProjectionRefusesMalformedUpstreamInputs",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/ToolsCore/Source/NLS/Tests.rs#MetadataMismatchAndMissingSlotAreReported",
				),
				Unit_Control(
					"Element/Maintain/ToolsCore/Source/NLS/Tests.rs#LocaleMissingAndUnusedTranslationsAreReported",
				),
				Unit_Control(
					"Element/Maintain/ToolsCore/Source/NLS/Tests.rs#ProjectionDriftReportsMissingAndStaleFilesWithoutWriting",
				),
				Unit_Control(
					"Element/Maintain/ToolsCore/Source/NLS/Tests.rs#ProjectionRefusesMalformedUpstreamInputs",
				),
			],
		},
		Row {
			ID: "contract.coverage-matrix",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Derived coverage summary tables match the authoritative coverage matrix.",

			Source: "Element/Maintain/ToolsCore/Source/CoverageMatrix.rs",

			Structural_Gates: &[Validator("coverage-matrix")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/ToolsCore/Source/CoverageMatrix/Tests.rs",
					"ConsistentFixtureHasNoErrorsOrDrifts",
				),
				Test(
					"Element/Maintain/ToolsCore/Source/CoverageMatrix/Tests.rs",
					"DriftIsDetectedAndFixedOnlyInDerivedTables",
				),
				Test(
					"Element/Maintain/ToolsCore/Source/CoverageMatrix/Tests.rs",
					"DuplicateOperationIsAStructuralError",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/ToolsCore/Source/CoverageMatrix/Tests.rs#DriftIsDetectedAndFixedOnlyInDerivedTables",
				),
				Unit_Control(
					"Element/Maintain/ToolsCore/Source/CoverageMatrix/Tests.rs#DuplicateOperationIsAStructuralError",
				),
			],
		},
		Row {
			ID: "contract.oxc-facade",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "OXC parser facade boundaries hold; no Element bypasses the shared parser owner.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Oxc_Facade.rs",

			Structural_Gates: &[Validator("oxc-facade")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/OxcFacade.rs",
					"scan_text_counts_direct_imports_ast_visit_and_qualified_paths",
				),
				Test(
					"Element/Maintain/Test/OxcFacade.rs",
					"scan_text_accepts_facade_paths_and_ignores_comments",
				),
				Test(
					"Element/Maintain/Test/OxcFacade.rs",
					"live_tree_has_no_direct_upstream_imports_outside_syntactic",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/Test/OxcFacade.rs#scan_text_counts_direct_imports_ast_visit_and_qualified_paths",
				),
				Unit_Control(
					"Element/Maintain/Test/OxcFacade.rs#scan_text_accepts_facade_paths_and_ignores_comments",
				),
			],
		},
		Row {
			ID: "contract.acronym-naming",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "First-party source and generator-emitted names use canonical acronym casing, full words and present-tense action verbs; only ratcheted legacy violations remain.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Acronym_Naming.rs",

			Structural_Gates: &[Validator("acronym-naming")],

			Unit_Tests: &[
				Test(
					VALIDATE_TESTS,
					"acronym_naming_normalizes_boundary_words_and_preserves_canonical_ones",
				),
				Test(
					VALIDATE_TESTS,
					"acronym_naming_scan_skips_comments_strings_and_environment_names",
				),
				Test(
					VALIDATE_TESTS,
					"acronym_naming_ratchet_reports_only_words_absent_from_the_baseline",
				),
				Test(
					VALIDATE_TESTS,
					"naming_full_words_flag_abbreviations_and_action_names_with_boundaries",
				),
				Test(
					VALIDATE_TESTS,
					"naming_scan_flags_abbreviations_and_action_names_but_preserves_language_names",
				),
				Test(
					VALIDATE_TESTS,
					"naming_ratchet_scans_generated_output_and_abbreviations_with_removal_only_baseline",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#acronym_naming_ratchet_reports_only_words_absent_from_the_baseline",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#naming_ratchet_scans_generated_output_and_abbreviations_with_removal_only_baseline",
				),
			],
		},
		Row {
			ID: "contract.test-applicability",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "The upstream test applicability overlay and its owners are structurally valid.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Test_Applicability.rs",

			Structural_Gates: &[Validator("test-applicability")],

			Unit_Tests: &[
				Test(
					VALIDATE_TESTS,
					"test_applicability_accepts_the_authored_profile",
				),
				Test(
					VALIDATE_TESTS,
					"test_applicability_rejects_structural_violations",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/Validate.rs#test_applicability_rejects_structural_violations",
			)],
		},
		Row {
			ID: "contract.inventory-drift",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Authored inventories do not drift from their owners.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Inventory_Drift.rs",

			Structural_Gates: &[Validator("inventory-drift")],

			Unit_Tests: &[Test(
				VALIDATE_TESTS,
				"inventory_drift_flags_swallow_policy_and_directory_fence_drift",
			)],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/Validate.rs#inventory_drift_flags_swallow_policy_and_directory_fence_drift",
			)],
		},
		Row {
			ID: "contract.main-thread-policy",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Every upstream MainThread method has an explicit contract; raw relay and Mountain forwarding are mutually exclusive and reply routes come from the generated contract.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/MainThreadPolicy.rs",

			Structural_Gates: &[Validator("main-thread-policy")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol.rs",
					"Contract_Rejects_Missing_Explicit_Contract_Fields",
				),
				Test(
					"Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol.rs",
					"Contract_Accepts_Explicit_Non_Overlapping_Split",
				),
			],

			Vitest_Tests: &[
				Test(
					"Element/Cocoon/Test/MainThreadOwnership.test.ts",
					"counts the explicit contract and classifies all 35 language registrations as StockRenderer",
				),
				Test(
					"Element/Cocoon/Test/MainThreadOwnership.test.ts",
					"keeps raw relay and Mountain forwarding mutually exclusive for every row and raw contract",
				),
				Test(
					"Element/Cocoon/Test/MainThreadOwnership.test.ts",
					"resolves reply routes only from the explicit generated contract",
				),
				Test(
					"Element/Cocoon/Test/Protocol/MainThreadProtocolGeneration.test.ts",
					"emits no implicit Split and no both-path row without an explicit side-effect contract",
				),
			],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol.rs#Contract_Rejects_Missing_Explicit_Contract_Fields",
				),
				Unit_Control(
					"Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol.rs#Contract_Rejects_Implicit_Both_Paths_And_Implicit_Split",
				),
				Vitest_Control(
					"Element/Cocoon/Test/MainThreadOwnership.test.ts#keeps raw relay and Mountain forwarding mutually exclusive for every row and raw contract",
				),
			],
		},
		Row {
			ID: "contract.environment-registry",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Environment registry rows are unique and raw environment reads stay ratcheted outside Hosted::Environment::Read and the generated EnvironmentRegistry/Reader.ts read/write helpers; generated accessor freshness is owned by CodegenCheck.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Environment_Registry.rs",

			Structural_Gates: &[
				Validator("environment-registry"),
				Gate("BuildEnvReadCheck"),
			],

			Unit_Tests: &[
				Test(
					VALIDATE_TESTS,
					"environment_registry_accepts_owner_reads_and_unique_rows",
				),
				Test(
					VALIDATE_TESTS,
					"environment_registry_flags_new_raw_reads",
				),
				Test(
					VALIDATE_TESTS,
					"environment_registry_ratchets_known_areas_below_baseline",
				),
				Test(
					"Element/Maintain/Configuration/Source/Validate/Check/Environment_Registry.rs",
					"mountain_consumers_resolve_the_generated_environment",
				),
				Test(
					"Element/Maintain/Configuration/Source/Validate/Check/Environment_Registry.rs",
					"cocoon_websocket_config_requires_mist_websocket_feature",
				),
				Test(
					"Element/Maintain/Configuration/Source/Validate/Check/Environment_Registry.rs",
					"build_script_watches_the_resolved_profile_keys",
				),
				Test(
					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Build_Environment_Read_Check.rs",
					"build_keys_are_classified",
				),
				Test(
					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Build_Environment_Read_Check.rs",
					"allowlist_rows_are_unique_and_justified",
				),
				Test(
					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Build_Environment_Read_Check.rs",
					"tree_matches_the_build_environment_read_ratchet",
				),
				Test(
					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Build_Environment_Read_Check.rs",
					"mountain_profile_reads_use_the_resolved_environment",
				),
				Test(
					VALIDATE_TESTS,
					"build_environment_read_ratchet_flags_unallowlisted_and_accepts_owner_reads",
				),
				Test(
					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Build_Environment_Read_Check.rs",
					"compare_flags_stale_and_duplicate_allow_rows",
				),
				Test(
					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Build_Environment_Read_Check.rs",
					"area_baseline_flags_new_raw_reads_and_below_baseline_areas",
				),
			],

			Vitest_Tests: &[
				Test(
					"Element/Common/tests/EnvironmentRegistry.test.ts",
					"re-exports the compact reader/writer and owner modules from the main projection",
				),
				Test(
					"Element/Common/tests/EnvironmentRegistry.test.ts",
					"writes one variable on the process environment by default",
				),
				Test(
					"Element/Common/tests/EnvironmentRegistry.test.ts",
					"replaces every entry of an explicit environment record in place",
				),
			],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#environment_registry_flags_new_raw_reads",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#environment_registry_ratchets_known_areas_below_baseline",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#build_environment_read_ratchet_flags_unallowlisted_and_accepts_owner_reads",
				),
				Unit_Control(
					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Build_Environment_Read_Check.rs#area_baseline_flags_new_raw_reads_and_below_baseline_areas",
				),
			],
		},
		Row {
			ID: "contract.dependency-pins",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "The typed dependency manifest agrees with every Cargo, package, pnpm, gitlink and upstream pin target.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Dependency_Pins.rs",

			Structural_Gates: &[Validator("dependency-pins")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Dependency/Source/Manifest.rs",
					"a_duplicate_crate_pin_is_refused",
				),
				Test(
					"Element/Maintain/Dependency/Source/Project.rs",
					"an_exact_pin_is_stripped",
				),
				Test(
					"Element/Maintain/Dependency/Source/Project.rs",
					"a_package_manager_is_split",
				),
				Test(
					"Element/Maintain/Dependency/Source/Project.rs",
					"the_pnpm_workspace_pins_are_read",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Dependency/Source/Manifest.rs#a_duplicate_crate_pin_is_refused",
			)],
		},
		Row {
			ID: "bugclass.json-boundary",

			Kind: Invariant_Kind::Bug_Class_Rule,

			Statement: "JSON is used only at wire, fixture or report boundaries; internal derivation artifacts stay in redb or typed projections.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/JSON_Boundary.rs",

			Structural_Gates: &[Validator("json-boundary")],

			Unit_Tests: &[
				Test(
					VALIDATE_TESTS,
					"json_boundary_pattern_matches_segments_and_wildcards",
				),
				Test(
					VALIDATE_TESTS,
					"json_boundary_flags_new_internal_json_and_allows_fixtures_and_external_manifests",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/Validate.rs#json_boundary_flags_new_internal_json_and_allows_fixtures_and_external_manifests",
			)],
		},
		Row {
			ID: "bugclass.bbtree-adoption",

			Kind: Invariant_Kind::Bug_Class_Rule,

			Statement: "First-party stateful and derived collections use bbtree BBTreeMap/BBTreeSet; std BTreeMap/BTreeSet/HashMap/HashSet are rejected with documented exceptions only, and generated-code templates and generated Rust outputs must emit bbtree maps.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/BBTree_Adoption.rs",

			Structural_Gates: &[Validator("bbtree-adoption")],

			Unit_Tests: &[
				Test(
					VALIDATE_TESTS,
					"bbtree_adoption_scan_text_ignores_comments_and_literals",
				),
				Test(
					VALIDATE_TESTS,
					"bbtree_adoption_flags_std_maps_and_allows_bbtree_and_strings",
				),
				Test(
					VALIDATE_TESTS,
					"bbtree_adoption_template_scan_flags_std_map_injection",
				),
				Test(
					VALIDATE_TESTS,
					"bbtree_adoption_generated_artifact_scan_flags_std_maps",
				),
				Test(
					VALIDATE_TESTS,
					"bbtree_ordering_and_serde_match_std_btree_map_and_set",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/Validate.rs#bbtree_adoption_flags_std_maps_and_allows_bbtree_and_strings",
			)],
		},
		Row {
			ID: "bugclass.boundary-tokens",

			Kind: Invariant_Kind::Bug_Class_Rule,

			Statement: "Protocol handlers decode JSON through the shared boundary runtime instead of raw JSON.parse or serde_json.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Boundary_Tokens.rs",

			Structural_Gates: &[Validator("boundary-tokens")],

			Unit_Tests: &[Test(
				VALIDATE_TESTS,
				"boundary_tokens_flags_new_raw_parses_and_ratchets_only_justified_legacy_files",
			)],

			Vitest_Tests: &[Test(
				"Element/Wind/Test/BoundaryCodec.test.ts",
				"DecodeJSON rejects malformed, forbidden and over-depth payloads",
			)],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#boundary_tokens_flags_new_raw_parses_and_ratchets_only_justified_legacy_files",
				),
				Vitest_Control(
					"Element/Wind/Test/BoundaryCodec.test.ts#DecodeJSON rejects malformed, forbidden and over-depth payloads",
				),
			],
		},
		Row {
			ID: "bugclass.certificate-literals",

			Kind: Invariant_Kind::Bug_Class_Rule,

			Statement: "Certificates are built and rendered through Hosted::Provenance::Emit, not literal builders.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Certificate_Literals.rs",

			Structural_Gates: &[Validator("certificate-literals")],

			Unit_Tests: &[
				Test(
					PROVENANCE_TESTS,
					"CoverageClassifiesCertificateGateAndDirectiveRows",
				),
				Test(
					PROVENANCE_TESTS,
					"CoverageRequiresExplicitCertificatePolicy",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/Provenance.rs#CoverageRequiresExplicitCertificatePolicy",
			)],
		},
		Row {
			ID: "bugclass.silent-failure",

			Kind: Invariant_Kind::Bug_Class_Rule,

			Statement: "No swallowed failures in first-party source; new silent-failure fingerprints fail and the baseline is explicit.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs",

			Structural_Gates: &[Validator("silent-failure")],

			Unit_Tests: &[Test(
				VALIDATE_TESTS,
				"silent_failure_ratchet_flags_regressions_and_requires_an_explicit_justified_baseline",
			)],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/Validate.rs#silent_failure_ratchet_flags_regressions_and_requires_an_explicit_justified_baseline",
			)],
		},
		Row {
			ID: "bugclass.duplicate-dom-provider-identities",

			Kind: Invariant_Kind::Bug_Class_Rule,

			Statement: "DOM ids, SCM providers, language providers and bridge listeners are unique; one owner and one effect per request.",

			Source: "Element/Maintain/Scenario/Source/Conformance.rs",

			Structural_Gates: &[Validator("duplicate-identity")],

			Unit_Tests: &[
				Test(SCENARIO_TESTS_FILE, "Evaluates_Conformance_Invariants"),
				Test(
					SCENARIO_TESTS_FILE,
					"Evaluates_Conformance_Effect_And_Exact_Identity_Invariants",
				),
			],

			Vitest_Tests: &[
				Test(
					"Element/Sky/Test/BridgeOwnership.test.ts",
					"Bridge registers one listener per channel",
				),
				Test(
					"Element/Sky/Test/LanguageFeatures.test.ts",
					"makes stock MainThreadLanguageFeatures the single owner of every provider and refresh event",
				),
				Test(
					"Element/Sky/Test/NativeExtensionHostRPC.test.ts",
					"splits sky://command/execute ownership so round-trip replies are answered once",
				),
				Test(
					"Element/Sky/Test/StatusbarBridge.test.ts",
					"leaves extension entries to stock MainThreadStatusBar",
				),
			],

			Packaged_Probes: &[
				Probe(
					"conformance-dom-identity",
					"dom.ids.unique",
					PROBE_EVIDENCE,
					ASSERTION_NEGATIVE,
				),
				Probe(
					"conformance-scm-git-changes",
					"scm-provider-once",
					PROBE_EVIDENCE,
					CONFORMANCE_NEGATIVE,
				),
				Probe(
					"conformance-language-providers",
					"language-providers-unique",
					PROBE_EVIDENCE,
					CONFORMANCE_NEGATIVE,
				),
				Probe(
					"conformance-extension-roundtrip",
					"effect-once-per-request",
					PROBE_EVIDENCE,
					CONFORMANCE_NEGATIVE,
				),
				Probe(
					"conformance-extension-roundtrip",
					"effect-counters-unique",
					PROBE_EVIDENCE,
					CONFORMANCE_NEGATIVE,
				),
			],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/Test/Scenario.rs#Evaluates_Conformance_Invariants",
				),
				Unit_Control(
					"Element/Maintain/Test/Scenario.rs#Evaluates_Conformance_Effect_And_Exact_Identity_Invariants",
				),
				Scenario_Control("runner-negative-control"),
			],
		},
		Row {
			ID: "probe.runtime-attach",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "The attach-only runtime probe reaches DebugREPL, the mounted workbench, CDP and the extension-host log without launching a process.",

			Source: "Element/Maintain/Scenario/Source/Definition/RuntimeProbe.toml",

			Structural_Gates: &[],

			Unit_Tests: SCENARIO_PARSE_TESTS,

			Vitest_Tests: &[],

			Packaged_Probes: PROBE_RUNTIME_ATTACH,

			Evidence: &[],

			Negative_Controls: RUNNER_NEGATIVE,
		},
		Row {
			ID: "probe.production-parity-plan",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "The production-parity plan inspects the package, extension directory, launch environment and log pointer and reports without launching.",

			Source: "Element/Maintain/Scenario/Source/Definition/ProductionParityPlan.toml",

			Structural_Gates: &[],

			Unit_Tests: &[Test(
				SCENARIO_TESTS_FILE,
				"Builds_And_Validates_The_Parity_Environment",
			)],

			Vitest_Tests: &[],

			Packaged_Probes: PROBE_PRODUCTION_PARITY,

			Evidence: &[],

			Negative_Controls: RUNNER_NEGATIVE,
		},
		Row {
			ID: "ui.status-item-once",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Exactly one status item has the canonical id, visible text, accessible name and codicon.",

			Source: "Element/Maintain/Scenario/Source/Conformance.rs#StatusItemOnce",

			Structural_Gates: &[],

			Unit_Tests: SCENARIO_TESTS,

			Vitest_Tests: &[],

			Packaged_Probes: PROBE_STATUS_ITEM,

			Evidence: &[],

			Negative_Controls: CONFORMANCE_NEGATIVE,
		},
		Row {
			ID: "ui.statusbar-duplicates-absent",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "No duplicate non-empty aria label, title, text or id exists across status items.",

			Source: "Element/Maintain/Scenario/Source/Conformance.rs#StatusbarDuplicatesAbsent",

			Structural_Gates: &[],

			Unit_Tests: SCENARIO_TESTS,

			Vitest_Tests: &[],

			Packaged_Probes: PROBE_STATUSBAR_DUPLICATES,

			Evidence: &[],

			Negative_Controls: CONFORMANCE_NEGATIVE,
		},
		Row {
			ID: "ui.dom-ids-unique",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Workbench DOM ids are present and unique, and required workbench part ids appear exactly once.",

			Source: "Element/Maintain/Scenario/Source/Conformance.rs#DomIDsUnique",

			Structural_Gates: &[],

			Unit_Tests: SCENARIO_TESTS,

			Vitest_Tests: &[],

			Packaged_Probes: PROBE_DOM_IDS,

			Evidence: &[],

			Negative_Controls: CONFORMANCE_NEGATIVE,
		},
		Row {
			ID: "ui.scm-provider-once",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Exactly one SCM provider is observed across service counts, context key, repository rows, handles and DOM rows.",

			Source: "Element/Maintain/Scenario/Source/Conformance.rs#SCMProviderOnce",

			Structural_Gates: &[],

			Unit_Tests: SCENARIO_TESTS,

			Vitest_Tests: &[],

			Packaged_Probes: PROBE_SCM_PROVIDER,

			Evidence: &[],

			Negative_Controls: CONFORMANCE_NEGATIVE,
		},
		Row {
			ID: "ui.scm-rows-match-git",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "SCM resource rows match the real Git porcelain status multiset.",

			Source: "Element/Maintain/Scenario/Source/Conformance.rs#SCMRowsMatchGit",

			Structural_Gates: &[],

			Unit_Tests: SCENARIO_TESTS,

			Vitest_Tests: &[],

			Packaged_Probes: PROBE_SCM_ROWS,

			Evidence: &[],

			Negative_Controls: CONFORMANCE_NEGATIVE,
		},
		Row {
			ID: "ui.git-action-round-trip",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "SCM Stage and Unstage round-trip against the real Git index.",

			Source: "Element/Maintain/Scenario/Source/Conformance.rs#GitActionRoundTrip",

			Structural_Gates: &[],

			Unit_Tests: SCENARIO_TESTS,

			Vitest_Tests: &[],

			Packaged_Probes: PROBE_GIT_ROUND_TRIP,

			Evidence: &[],

			Negative_Controls: CONFORMANCE_NEGATIVE,
		},
		Row {
			ID: "ui.edit-once",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "An extension edit is applied exactly once, with the expected marker, text and version delta.",

			Source: "Element/Maintain/Scenario/Source/Conformance.rs#EditOnce",

			Structural_Gates: &[],

			Unit_Tests: SCENARIO_TESTS,

			Vitest_Tests: &[Test(
				"Element/Sky/Test/EditorStateSingleWriter.test.ts",
				"skips legacy active/visible/tab forwarders but still applies text edits",
			)],

			Packaged_Probes: PROBE_EDIT_ONCE,

			Evidence: &[],

			Negative_Controls: CONFORMANCE_NEGATIVE,
		},
		Row {
			ID: "ui.format-once",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Formatting applies exactly once: exact formatted text, no leftover unformatted spelling, one status item and unique DOM ids.",

			Source: "Element/Maintain/Scenario/Source/Conformance.rs#FormatOnce",

			Structural_Gates: &[],

			Unit_Tests: SCENARIO_TESTS,

			Vitest_Tests: &[],

			Packaged_Probes: PROBE_FORMAT_ONCE,

			Evidence: &[],

			Negative_Controls: CONFORMANCE_NEGATIVE,
		},
		Row {
			ID: "ui.toast-once-per-request",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Exactly one toast per request is shown and exactly one ledger record exists.",

			Source: "Element/Maintain/Scenario/Source/Conformance.rs#ToastOncePerRequest",

			Structural_Gates: &[],

			Unit_Tests: SCENARIO_TESTS,

			Vitest_Tests: &[],

			Packaged_Probes: PROBE_TOAST_ONCE,

			Evidence: &[],

			Negative_Controls: CONFORMANCE_NEGATIVE,
		},
		Row {
			ID: "ui.dialog-once-per-request",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Exactly one dialog per request is shown and exactly one ledger record exists.",

			Source: "Element/Maintain/Scenario/Source/Conformance.rs#DialogOncePerRequest",

			Structural_Gates: &[],

			Unit_Tests: SCENARIO_TESTS,

			Vitest_Tests: &[],

			Packaged_Probes: PROBE_DIALOG_ONCE,

			Evidence: &[],

			Negative_Controls: CONFORMANCE_NEGATIVE,
		},
		Row {
			ID: "ui.command-executed-once",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "A registered command is executed exactly once per request.",

			Source: "Element/Maintain/Scenario/Source/Conformance.rs#CommandExecutedOnce",

			Structural_Gates: &[],

			Unit_Tests: SCENARIO_TESTS,

			Vitest_Tests: &[Test(
				"Element/Sky/Test/CommandsBridge.test.ts",
				"executes round-trip payloads and resolves the command result",
			)],

			Packaged_Probes: PROBE_COMMAND_ONCE,

			Evidence: &[],

			Negative_Controls: CONFORMANCE_NEGATIVE,
		},
		Row {
			ID: "ui.language-providers-unique",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Every language provider registry has unique provider handles, unique selector+method tuples and no anonymous providers.",

			Source: "Element/Maintain/Scenario/Source/Conformance.rs#LanguageProvidersUnique",

			Structural_Gates: &[],

			Unit_Tests: SCENARIO_TESTS,

			Vitest_Tests: &[Test(
				"Element/Sky/Test/LanguageFeatures.test.ts",
				"makes stock MainThreadLanguageFeatures the single owner of every provider and refresh event",
			)],

			Packaged_Probes: PROBE_LANGUAGE_PROVIDERS,

			Evidence: &[],

			Negative_Controls: CONFORMANCE_NEGATIVE,
		},
		Row {
			ID: "ui.extension-host-clean",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "The extension-host log is present, run-scoped and clean, with zero failed activations, errors and duplicate registrations.",

			Source: "Element/Maintain/Scenario/Source/Conformance.rs#ExtensionHostClean",

			Structural_Gates: &[],

			Unit_Tests: SCENARIO_TESTS,

			Vitest_Tests: &[],

			Packaged_Probes: PROBE_EXTENSION_HOST_CLEAN,

			Evidence: &[],

			Negative_Controls: CONFORMANCE_NEGATIVE,
		},
		Row {
			ID: "ui.extension-suites",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Every Rest-staged upstream extension-host suite starts in the packaged app with its manifest launch argv and exits with the test runner success code.",

			Source: "Element/Maintain/Scenario/Source/Builtin.rs#CONFORMANCE_EXTENSION_SUITES",

			Structural_Gates: &[],

			Unit_Tests: SCENARIO_TESTS,

			Vitest_Tests: &[],

			Packaged_Probes: PROBE_EXTENSION_SUITES,

			Evidence: &[],

			Negative_Controls: CONFORMANCE_NEGATIVE,
		},
		Row {
			ID: "ui.package-binding",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "The packaged executable hash, declared build hash, process id and effective extension root match the launch evidence.",

			Source: "Element/Maintain/Scenario/Source/Conformance.rs#PackageBinding",

			Structural_Gates: &[],

			Unit_Tests: &[
				Test(SCENARIO_TESTS_FILE, "Evaluates_Conformance_Invariants"),
				Test(SCENARIO_TESTS_FILE, "Evaluates_ProductionParity_Binding"),
				Test(
					SCENARIO_TESTS_FILE,
					"Builds_And_Validates_The_Conformance_Environment",
				),
				Test(
					SCENARIO_TESTS_FILE,
					"Generates_The_Conformance_Extension_Text",
				),
				Test(
					SCENARIO_TESTS_FILE,
					"Orders_The_Packaged_Conformance_Scenarios",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: PROBE_PACKAGE_BINDING,

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/Scenario.rs#Evaluates_ProductionParity_Binding",
			)],
		},
		Row {
			ID: "ui.terminal-output",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Exactly one terminal instance exists and the expected output marker appears exactly once in its text and lines.",

			Source: "Element/Maintain/Scenario/Source/Definition/ConformanceTerminal.toml",

			Structural_Gates: &[],

			Unit_Tests: SCENARIO_PARSE_TESTS,

			Vitest_Tests: &[],

			Packaged_Probes: PROBE_TERMINAL,

			Evidence: &[],

			Negative_Controls: ASSERTION_NEGATIVE,
		},
		Row {
			ID: "bugclass.session-scope",

			Kind: Invariant_Kind::Bug_Class_Rule,

			Statement: "Two restarts leave no stale handles, providers or terminal owners from either earlier session.",

			Source: "Element/Common/tests/SessionScope.test.ts",

			Structural_Gates: &[Validator("session-scope")],

			Unit_Tests: SCENARIO_PARSE_TESTS,

			Vitest_Tests: &[Test(
				"Element/Common/tests/SessionScope.test.ts",
				"two restarts leave no stale handles, providers or terminal owners",
			)],

			Packaged_Probes: PROBE_SESSION_SCOPE_RESTART,

			Evidence: &[],

			Negative_Controls: &[Vitest_Control(
				"Element/Common/tests/SessionScope.test.ts#two restarts leave no stale handles, providers or terminal owners",
			)],
		},
		Row {
			ID: "meta.verification-matrix",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "The verification matrix schema, coverage and references are self-consistent and the gate is reachable from Gate::Fn and Validate::Registry.",

			Source: "Element/Maintain/Configuration/Source/VerificationMatrix.rs",

			Structural_Gates: &[
				Validator("verification-matrix"),
				Gate("VerificationMatrixCheck"),
			],

			Unit_Tests: &[Test(
				MATRIX_TESTS,
				"Probe_Without_Negative_Control_Fails",
			)],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Configuration/Source/VerificationMatrix/Tests.rs#Probe_Without_Negative_Control_Fails",
			)],
		},
		Row {
			ID: "bugclass.object-ownership",

			Kind: Invariant_Kind::Bug_Class_Rule,

			Statement: "Per-object ownership families declare unique ids, DOM prefixes and runtime registries, and generated projections and command ids stay unique.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Object_Ownership.rs",

			Structural_Gates: &[Validator("object-ownership")],

			Unit_Tests: &[
				Test(
					"Element/Common/Configuration/Source/ObjectOwnership/Test.rs",
					"Authored_Table_Validates_And_Covers_Every_Family",
				),
				Test(
					"Element/Common/Configuration/Source/ObjectOwnership/Test.rs",
					"Duplicate_Prefix_And_Missing_Family_Are_Refused",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Common/Configuration/Source/ObjectOwnership/Test.rs#Duplicate_Prefix_And_Missing_Family_Are_Refused",
			)],
		},
		Row {
			ID: "bugclass.readiness-literals",

			Kind: Invariant_Kind::Bug_Class_Rule,

			Statement: "Readiness timeout and retry values resolve from the authored policy owners and raw polling timers stay ratcheted.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Readiness_Literals.rs",

			Structural_Gates: &[Validator("readiness-literals")],

			Unit_Tests: &[
				Test(
					"Substrate/Hosted/Test/Policy.rs",
					"Retries_Transient_Failure_With_Bounded_Backoff",
				),
				Test(
					"Substrate/Hosted/Test/Policy.rs",
					"Budget_Exhaustion_Bounds_Hanging_Attempts",
				),
				Test(
					"Substrate/Hosted/Test/Policy.rs",
					"Nested_Retry_Clamped_To_One_Attempt_And_Parent_Deadline",
				),
				Test(
					"Substrate/Hosted/Test/Policy.rs",
					"Cancellation_Stops_Attempts_And_Waits",
				),
				Test(
					"Substrate/Hosted/Test/Policy.rs",
					"Resolve_Classes_Have_Bounded_Defaults_And_Narrow_Clamps",
				),
				Test(
					"Substrate/Hosted/Test/Policy.rs",
					"Authored_Operation_Classes_Back_Class_Ceilings",
				),
				Test(
					"Substrate/Hosted/Test/Policy.rs",
					"Manual_Clock_Drives_Governor_Deadline_And_Wall_Jump_Does_Not_Extend_It",
				),
				Test(
					"Substrate/Hosted/Test/Policy.rs",
					"One_Policy_Per_Class_And_All_Actions_Represented",
				),
				Test(
					"Substrate/Hosted/Test/Policy.rs",
					"Idempotent_Retry_Uses_Shared_Backoff_And_Budget",
				),
				Test(
					"Substrate/Hosted/Test/Policy.rs",
					"Non_Idempotent_Class_Only_Retries_Not_Committed_Failures",
				),
				Test(
					"Substrate/Hosted/Test/Policy.rs",
					"Budget_Exhaustion_And_Remaining_Budget_Take_Exhausted_Action",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Substrate/Hosted/Test/Policy.rs#Authored_Operation_Classes_Back_Class_Ceilings",
				),
				Unit_Control(
					"Substrate/Hosted/Test/Policy.rs#Resolve_Classes_Have_Bounded_Defaults_And_Narrow_Clamps",
				),
				Unit_Control(
					"Substrate/Hosted/Test/Policy.rs#Cancellation_Stops_Attempts_And_Waits",
				),
				Unit_Control(
					"Substrate/Hosted/Test/Policy.rs#Non_Idempotent_Class_Only_Retries_Not_Committed_Failures",
				),
				Unit_Control(
					"Substrate/Hosted/Test/Policy.rs#Budget_Exhaustion_And_Remaining_Budget_Take_Exhausted_Action",
				),
			],
		},
		Row {
			ID: "bugclass.port-channel-literals",

			Kind: Invariant_Kind::Bug_Class_Rule,

			Statement: "Fixed ports and canonical channel wires come from generated owners instead of raw literals.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Port_Channel_Literals.rs",

			Structural_Gates: &[Validator("port-channel-literals")],

			Unit_Tests: &[Test(
				VALIDATE_TESTS,
				"port_channel_literals_flags_raw_literals_and_skips_tests_and_comments",
			)],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/Validate.rs#port_channel_literals_flags_raw_literals_and_skips_tests_and_comments",
			)],
		},
		Row {
			ID: "bugclass.generated-doc-links",

			Kind: Invariant_Kind::Bug_Class_Rule,

			Statement: "Generated documentation paths and links resolve to existing owned or ledger-declared artifacts.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Doc_Links.rs",

			Structural_Gates: &[Validator("doc-links")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Configuration/Source/Validate/Check/Doc_Links.rs",
					"GeneratedReferencesExcludeTemplatesAndUpstreamPaths",
				),
				Test(
					"Element/Maintain/Configuration/Source/Validate/Check/Doc_Links.rs",
					"NormalizeResolvesParentSegments",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Configuration/Source/Validate/Check/Doc_Links.rs#GeneratedReferencesExcludeTemplatesAndUpstreamPaths",
			)],
		},
		Row {
			ID: "bugclass.execution-spawn",

			Kind: Invariant_Kind::Bug_Class_Rule,

			Statement: "Raw spawn, runtime, pool and process construction live in Hosted::Execution, not per-Element sites.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Execution_Spawn.rs",

			Structural_Gates: &[Validator("execution-spawn")],

			Unit_Tests: &[
				Test(
					VALIDATE_TESTS,
					"execution_spawn_flags_new_raw_construction_and_ratchets_legacy_files",
				),
				Test(
					VALIDATE_TESTS,
					"execution_spawn_skips_cfg_test_owner_home_and_test_directories",
				),
				Test(
					"Substrate/Hosted/Test/Process.rs",
					"Captures_Stdout_And_Exit_Code",
				),
				Test(
					"Substrate/Hosted/Test/Process.rs",
					"Reports_Nonzero_Exit_As_Structured_Outcome",
				),
				Test(
					"Substrate/Hosted/Test/Process.rs",
					"Bounds_Captured_Output_And_Keeps_Draining",
				),
				Test(
					"Substrate/Hosted/Test/Process.rs",
					"Applies_Environment_And_WorkingDirectory",
				),
				Test(
					"Substrate/Hosted/Test/Process.rs",
					"Spawn_Failure_Is_An_Error",
				),
				Test(
					"Substrate/Hosted/Test/Process.rs",
					"Pre_Cancelled_Token_Wins_And_Is_Not_Success",
				),
				Test(
					"Substrate/Hosted/Test/Process.rs",
					"Times_Out_And_Kills_Grandchild",
				),
				Test(
					"Substrate/Hosted/Test/Process.rs",
					"Cancels_Running_Tree_And_Kills_Grandchild",
				),
				Test(
					"Substrate/Hosted/Test/Process.rs",
					"Dropping_Run_Future_Kills_Grandchild",
				),
				Test(
					"Substrate/Hosted/Test/Process.rs",
					"Zero_Timeout_Settles_TimedOut",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#execution_spawn_flags_new_raw_construction_and_ratchets_legacy_files",
				),
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#execution_spawn_skips_cfg_test_owner_home_and_test_directories",
				),
				Unit_Control(
					"Substrate/Hosted/Test/Process.rs#Reports_Nonzero_Exit_As_Structured_Outcome",
				),
				Unit_Control(
					"Substrate/Hosted/Test/Process.rs#Spawn_Failure_Is_An_Error",
				),
				Unit_Control(
					"Substrate/Hosted/Test/Process.rs#Pre_Cancelled_Token_Wins_And_Is_Not_Success",
				),
				Unit_Control(
					"Substrate/Hosted/Test/Process.rs#Times_Out_And_Kills_Grandchild",
				),
				Unit_Control(
					"Substrate/Hosted/Test/Process.rs#Cancels_Running_Tree_And_Kills_Grandchild",
				),
				Unit_Control(
					"Substrate/Hosted/Test/Process.rs#Dropping_Run_Future_Kills_Grandchild",
				),
				Unit_Control(
					"Substrate/Hosted/Test/Process.rs#Zero_Timeout_Settles_TimedOut",
				),
			],
		},
		Row {
			ID: "bugclass.reload-lifecycle",

			Kind: Invariant_Kind::Bug_Class_Rule,

			Statement: "Reload and restart flows use the ordered lifecycle owner phases.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Reload_Lifecycle.rs",

			Structural_Gates: &[Validator("reload-lifecycle")],

			Unit_Tests: &[
				Test(
					VALIDATE_TESTS,
					"reload_lifecycle_accepts_ordered_owner_and_reports_migrated_handlers",
				),
				Test(
					VALIDATE_TESTS,
					"reload_lifecycle_rejects_missing_owner_misordered_phases_and_bypassed_handlers",
				),
				Test(
					VALIDATE_TESTS,
					"reload_lifecycle_reports_pending_handler_migration_as_warning",
				),
				Test(
					"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Test.rs",
					"Canonical_Order_Is_Quiesce_Through_Restore",
				),
				Test(
					"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Test.rs",
					"Every_Flow_Plan_Is_A_Strict_Subsequence_Of_The_Canonical_Order",
				),
				Test(
					"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Test.rs",
					"Restart_Flows_Include_Supervisor_Stop_And_Session_Release",
				),
				Test(
					"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Test.rs",
					"Begin_Completes_And_Refuses_Skipped_Or_Out_Of_Order_Phases",
				),
				Test(
					"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Test.rs",
					"Stale_Generation_Is_Rejected_After_A_New_Run_Begins",
				),
				Test(
					"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Test.rs",
					"Failure_Is_Terminal_And_A_New_Generation_Resets_Completed",
				),
				Test(
					"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Test.rs",
					"Apply_Dispatches_Typed_Events",
				),
				Test(
					"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Test.rs",
					"History_Is_Bounded_And_Sequences_Monotonic",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#reload_lifecycle_rejects_missing_owner_misordered_phases_and_bypassed_handlers",
				),
				Unit_Control(
					"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Test.rs#Every_Flow_Plan_Is_A_Strict_Subsequence_Of_The_Canonical_Order",
				),
				Unit_Control(
					"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Test.rs#Begin_Completes_And_Refuses_Skipped_Or_Out_Of_Order_Phases",
				),
				Unit_Control(
					"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Test.rs#Stale_Generation_Is_Rejected_After_A_New_Run_Begins",
				),
				Unit_Control(
					"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Test.rs#Failure_Is_Terminal_And_A_New_Generation_Resets_Completed",
				),
			],
		},
		Row {
			ID: "contract.derivation.feature-coverage",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "FeatureCoverage derives the feature taxonomy and per-profile coverage cells with exhaustiveness gates.",

			Source: "Element/Maintain/Configuration/Source/Gate/Derivation.rs",

			Structural_Gates: &[Gate("FeatureCoverageCheck")],

			Unit_Tests: &[],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[],
		},
		Row {
			ID: "contract.derivation.feature-matrix",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "FeatureMatrix derives every profile, feature, capability and knowledge row with stable artifacts.",

			Source: "Element/Maintain/Configuration/Source/Gate/Derivation.rs",

			Structural_Gates: &[Gate("FeatureMatrixCheck")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/FeatureMatrix.rs",
					"matrix_derives_all_profiles_features_capabilities_and_knowledge",
				),
				Test(
					"Element/Maintain/Test/Derivation/Machine.rs",
					"FeatureMatrix_Provenance_Equals_Rendered_Canonical_Certificate",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/FeatureMatrix.rs#feature_matrix_validate_rejects_tampered_capability_and_missing_feature",
			)],
		},
		Row {
			ID: "contract.derivation.feature-core",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "FeatureCore validates the unified feature core for every profile with no non-Ok invariant.",

			Source: "Element/Maintain/Configuration/Source/Gate/Derivation.rs",

			Structural_Gates: &[Gate("FeatureCoreCheck")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/FeatureRouting.rs",
					"composes_unified_core_for_every_profile",
				),
				Test(
					"Element/Maintain/Test/Derivation/Machine.rs",
					"Catalog_Registers_All_Domains_And_Is_Valid",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[],
		},
		Row {
			ID: "contract.derivation.conformance",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Reactor conformance rows and their committed canonical certificate match a fresh derivation.",

			Source: "Element/Maintain/Configuration/Source/Gate/Derivation.rs",

			Structural_Gates: &[Gate("ConformanceGate")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/Derivation/Machine.rs",
					"Conformance_Committed_Certificate_Equals_Derived_Outcome",
				),
				Test(
					"Element/Maintain/Test/Derivation/Machine.rs",
					"Conformance_Domain_Attests_Manifest_And_Reuses",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/Derivation/Machine.rs#Conformance_Rejects_Inconsistent_Manifest_In_Scratch",
			)],
		},
		Row {
			ID: "contract.derivation.feature-conformance",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Feature conformance derives the feature, strategy and flavor matrix and checks invariants and freshness.",

			Source: "Element/Maintain/Configuration/Source/Gate/Derivation.rs",

			Structural_Gates: &[Gate("FeatureConformanceGate")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/FeatureConformance.rs",
					"conformance_gate_passes_on_the_repository",
				),
				Test(
					"Element/Maintain/Test/FeatureConformance.rs",
					"conformance_matrix_is_green_for_all_profiles_plans_and_flavors",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[],
		},
		Row {
			ID: "contract.derivation.reactor-descriptors",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Reactor descriptor metadata derivation parses the canonical Mountain IPC::CommandDescriptor FileRows (12 file rows) and DomainRows (158 non-file rows), derives provenance labels CommandDescriptor::File / CommandDescriptor::Domain with ReactorParity = [ReactorSchema] (Legacy fallback removed), proves the ReactorSchema routing schema sources project canonical SurfaceDescriptor rows through the single From_SurfaceDescriptor owner (dts/effect/reverse collectors, typed VSCodeAPI enrichment, registration order), and reports no problems.",

			Source: "Element/Maintain/Configuration/Source/Gate/Derivation.rs",

			Structural_Gates: &[Gate("ReactorDescriptorsCheck")],

			Unit_Tests: &[Test(
				"Element/Maintain/Test/Derivation/Machine.rs",
				"Reactor_Descriptors_Derive_Canonical_Metadata_And_All_Checks_Pass",
			)],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[],
		},
		Row {
			ID: "contract.derivation.test-build-contract",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "The static test-build contract derivation reports no problems.",

			Source: "Element/Maintain/Configuration/Source/Gate/Derivation.rs",

			Structural_Gates: &[Gate("TestBuildContractCheck")],

			Unit_Tests: &[Test(
				"Element/Maintain/Test/Derivation/TestBuildContract.rs",
				"TestBuildContract_Derives_Real_Contract_And_Reuses",
			)],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/Derivation/TestBuildContract.rs#TestBuildContract_Rejects_Drifted_Scratch_Tree",
			)],
		},
		Row {
			ID: "contract.derivation.language-associations",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "LanguageAssociations gate derives the typed language-association tables and verifies freshness and invariants.",

			Source: "Element/Maintain/Configuration/Source/Gate/Derivation.rs",

			Structural_Gates: &[Gate("LanguageAssociationsGate")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/Derivation/Machine.rs",
					"Catalog_Registers_All_Domains_And_Is_Valid",
				),
				Test(
					"Element/Maintain/Test/Provenance.rs",
					"ManifestCoversEveryLedgerRow",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[],
		},
		Row {
			ID: "contract.derivation.asset-tables",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "AssetTables gate derives the typed MIME and shipped-theme tables and verifies freshness and invariants.",

			Source: "Element/Maintain/Configuration/Source/Gate/Derivation.rs",

			Structural_Gates: &[Gate("AssetTablesGate")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/Derivation/Machine.rs",
					"Catalog_Registers_All_Domains_And_Is_Valid",
				),
				Test(
					"Element/Maintain/Test/Provenance.rs",
					"ManifestCoversEveryLedgerRow",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[],
		},
		Row {
			ID: "contract.derivation.command-wire",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "CommandWire gate derives the typed command-wire projection from the canonical Mountain IPC::CommandDescriptor FileRows/DomainRows and verifies freshness and invariants.",

			Source: "Element/Maintain/Configuration/Source/Gate/Derivation.rs",

			Structural_Gates: &[Gate("CommandWireCheck")],

			Unit_Tests: &[Test(
				"Element/Maintain/Test/CommandWire.rs",
				"Domain_Derives_Typed_Command_Wire_Tables_And_Certificate",
			)],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/CommandWire.rs#Facts_Parse_Variants_Refuses_Undocumented_Variant",
			)],
		},
		Row {
			ID: "contract.derivation.decision-policy",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "DecisionPolicy gate derives the policy rows and verifies freshness and invariants.",

			Source: "Element/Maintain/Configuration/Source/Gate/Derivation.rs",

			Structural_Gates: &[Gate("DecisionPolicyCheck")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/Derivation/Machine.rs",
					"Catalog_Registers_All_Domains_And_Is_Valid",
				),
				Test(
					"Element/Maintain/Test/Provenance.rs",
					"GateOnlyCoveragePolicyIsExplicitForDecisionPolicyStateAuthorityAndTestBuild",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[],
		},
		Row {
			ID: "contract.derivation.state-authority",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "StateAuthority gate verifies the derived state-authority rows and their freshness.",

			Source: "Element/Maintain/Configuration/Source/Gate/Derivation.rs",

			Structural_Gates: &[Gate("StateAuthorityCheck")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/Provenance.rs",
					"GateOnlyCoveragePolicyIsExplicitForDecisionPolicyStateAuthorityAndTestBuild",
				),
				Test(
					"Element/Maintain/Test/StageCache.rs",
					"StateAuthorityPublishCachesHitAndExplainsChanges",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[],
		},
		Row {
			ID: "ownership.derivation.build-integrality",

			Kind: Invariant_Kind::Ownership_Invariant,

			Statement: "The normal build graph reaches every registered producer, gate and validator.",

			Source: "Element/Maintain/Configuration/Source/Build/Driver/Integrality.rs",

			Structural_Gates: &[Gate("BuildIntegralityCheck")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/Gate/Gate/Incremental.rs",
					"GateIncrementalCacheableDerivationGates",
				),
				Test(
					"Element/Maintain/Test/Derivation/Registration.rs",
					"RegistryDrivesValidatorsGatesAndCLIVerbs",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[],
		},
		Row {
			ID: "ownership.derivation.ownership-map",

			Kind: Invariant_Kind::Ownership_Invariant,

			Statement: "Every generated artifact has a declared owner, producer and consumers with no internal JSON outside the declared ratchet.",

			Source: "Element/Maintain/Configuration/Source/Ownership/Check.rs",

			Structural_Gates: &[Gate("OwnershipMapCheck")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/Validate.rs",
					"ownership_flags_declared_checked_in_output_missing_on_disk",
				),
				Test(
					"Element/Maintain/Test/Gate/Gate/Incremental.rs",
					"GateIncrementalCacheableDerivationGates",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[],
		},
		Row {
			ID: "ownership.derivation.build-order",

			Kind: Invariant_Kind::Ownership_Invariant,

			Statement: "The producer and stage build-order graph is acyclic and declares every generated input.",

			Source: "Element/Maintain/Configuration/Source/Build/Order.rs",

			Structural_Gates: &[Gate("BuildOrderCheck")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/Derivation/Registration.rs",
					"RegistryDrivesValidatorsGatesAndCLIVerbs",
				),
				Test(
					"Element/Maintain/Test/Gate/Gate/Incremental.rs",
					"GateIncrementalCacheableDerivationGates",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[],
		},
		Row {
			ID: "ownership.derivation.workspace-topology",

			Kind: Invariant_Kind::Ownership_Invariant,

			Statement: "Workspace package exports, tsconfig paths, source aliases, Cargo members and workspace dependencies are consistent.",

			Source: "Element/Maintain/WorkspaceTopology/Source/Check.rs",

			Structural_Gates: &[Gate("WorkspaceTopologyCheck")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/Validate.rs",
					"workspace_topology_audit_flags_export_tsconfig_cargo_member_and_workspace_dependency_drift",
				),
				Test(
					"Element/Maintain/Test/Derivation/Registration.rs",
					"RegistryDrivesValidatorsGatesAndCLIVerbs",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[],
		},
		Row {
			ID: "contract.derivation.validation-harness",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "The validation harness runs every registered validator through its gated entry.",

			Source: "Element/Maintain/Configuration/Source/Gate/Derivation.rs",

			Structural_Gates: &[Gate("ValidationHarnessCheck")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/Derivation/Registration.rs",
					"RegistryDrivesValidatorsGatesAndCLIVerbs",
				),
				Test(
					"Element/Maintain/Test/Gate/Gate/Incremental.rs",
					"GateIncrementalCacheableDerivationGates",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[],
		},
		Row {
			ID: "ownership.derivation.performance-budget",

			Kind: Invariant_Kind::Ownership_Invariant,

			Statement: "Recorded performance samples stay within their relative budgets and the catalog invariants hold.",

			Source: "Element/Maintain/Configuration/Source/Performance/Gate.rs",

			Structural_Gates: &[Gate("PerformanceBudgetCheck")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/Performance.rs",
					"Gate_Validates_Catalog_And_Fails_Only_On_Regression",
				),
				Test(
					"Element/Maintain/Test/Derivation/Registration.rs",
					"RegistryDrivesValidatorsGatesAndCLIVerbs",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[],
		},
		Row {
			ID: "contract.rest-fact-families",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Every Rest fact family is declared once with its inputs and outputs, and its store-backed tables are fresh and represented in the generation ledger.",

			Source: "Element/Rest/Configuration/Source/Fact/Family.rs",

			Structural_Gates: &[Validator("facts"), Validator("derivations")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/Facts.rs",
					"Fresh_Snapshot_Passes_Then_Detects_Source_And_Table_Drift",
				),
				Test(
					"Element/Maintain/Test/Facts.rs",
					"RestFacts_Domain_Key_Changes_When_Facts_Are_Regenerated",
				),
				Test(
					"Element/Maintain/Test/Provenance.rs",
					"ManifestCoversEveryLedgerRow",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/Facts.rs#Read_Only_Ensure_Refuses_Stale_Facts_Without_Writing",
			)],
		},
		Row {
			ID: "contract.vscode-absorption-consumers",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Generated VS Code absorption consumers (Mountain RestConfigurationModel, RestContributionRegistry and RestVSCodeFacts) are declared in the generation ledger with their inputs and covered by the facts and derivations gates.",

			Source: "Element/Maintain/GeneratorRegistry/Source/Library.rs",

			Structural_Gates: &[Validator("derivations"), Validator("facts")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Test/Provenance.rs",
					"ManifestCoversEveryLedgerRow",
				),
				Test(
					"Element/Maintain/Test/Provenance.rs",
					"LedgerRowsAreCertificateOrGateCovered",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[],
		},
		Row {
			ID: "contract.surface-descriptor",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Every typed VS Code surface member has one canonical Notice<SurfaceKind> (Container<SurfaceKind>) SurfaceDescriptor row with owner, codec, policy, provenance, state, implementation, verification and weight; the row validates through its Kind hook; generated Rust/TS projections are fresh; no hand-written Rust Bridge struct exists outside Common::Surface::Runtime.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Surface_Descriptor.rs",

			Structural_Gates: &[Validator("surface-descriptor")],

			Unit_Tests: &[
				Test(
					"Element/Common/Configuration/Source/Surface/Test.rs",
					"Descriptor_Rejects_Missing_Owner_And_Duplicate_Address",
				),
				Test(
					"Element/Common/Configuration/Source/Surface/Test.rs",
					"Local_Only_Requires_No_Transport_Codec",
				),
				Test(
					"Element/Common/Configuration/Source/Surface/Test.rs",
					"Measurement_Counts_Disabled_Separately_From_Missing",
				),
				Test(
					"Element/Common/Configuration/Source/Surface/Test.rs",
					"Bridge_Specializes_Surface_For_Communication",
				),
				Test(
					"Element/Common/Configuration/Source/Surface/Test.rs",
					"Notice_Row_Validates_Through_Descriptor_Hook",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Common/Configuration/Source/Surface/Test.rs#Descriptor_Rejects_Missing_Owner_And_Duplicate_Address",
				),
				Unit_Control(
					"Element/Common/Configuration/Source/Surface/Test.rs#Local_Only_Requires_No_Transport_Codec",
				),
			],
		},
		Row {
			ID: "contract.surface-capability",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Every capability routed by Common::IPC::Channel::Route::Tier has one Service row and attributed IPC/handler/surface SurfaceDescriptor rows with derived capability, tier default, OwnerGate/Tier guard, Rust host owner/implementation/state and concrete tests/derived source anchors.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Surface_Capability.rs",

			Structural_Gates: &[Validator("surface-capability")],

			Unit_Tests: &[Test(
				"Element/Maintain/Configuration/Source/Validate/Check/Surface_Capability.rs",
				"NegativeControlRejectsMisattributedCapabilityRow",
			)],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Configuration/Source/Validate/Check/Surface_Capability.rs#NegativeControlRejectsMisattributedCapabilityRow",
			)],
		},
		Row {
			ID: "contract.type-shape-self-description",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "The TypeShape framework self-describes its declarations as Container/Notice TypeShape rows with canonical DescriptionCatalog and ShapeFactCatalog projections, full CoreType coverage, zero open Gap steps, negative controls for missing/duplicate/mis-typed shapes and stale fact-overlay projections.",

			Source: "Element/Common/Configuration/Source/Surface/TypeShape.rs",

			Structural_Gates: &[Validator("surface-descriptor")],

			Unit_Tests: &[
				Test(
					"Element/Common/Configuration/Source/Surface/Test.rs",
					"TypeShape_Catalog_Describes_Core_Types_And_Closes_Gaps",
				),
				Test(
					"Element/Common/Configuration/Source/Surface/Test.rs",
					"TypeShape_Coverage_Rejects_Missing_Core_Type",
				),
				Test(
					"Element/Common/Configuration/Source/Surface/Test.rs",
					"TypeShape_Validation_Rejects_Duplicate_Identity",
				),
				Test(
					"Element/Common/Configuration/Source/Surface/Test.rs",
					"TypeShape_Validation_Rejects_Mismatched_Member_Kind",
				),
				Test(
					"Element/Common/Configuration/Source/Surface/Test.rs",
					"TypeShape_Open_Gap_Gets_Closure_Steps",
				),
				Test(
					"Element/Common/Configuration/Source/Surface/Test.rs",
					"TypeShape_Parse_RoundTrips_Closed_Kind_Samples",
				),
				Test(
					"Element/Common/Configuration/Source/Surface/Test.rs",
					"TypeShape_Fact_Overlay_Reports_Removed_Shapes",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Common/Configuration/Source/Surface/Test.rs#TypeShape_Coverage_Rejects_Missing_Core_Type",
				),
				Unit_Control(
					"Element/Common/Configuration/Source/Surface/Test.rs#TypeShape_Validation_Rejects_Duplicate_Identity",
				),
				Unit_Control(
					"Element/Common/Configuration/Source/Surface/Test.rs#TypeShape_Validation_Rejects_Mismatched_Member_Kind",
				),
				Unit_Control(
					"Element/Common/Configuration/Source/Surface/Test.rs#TypeShape_Open_Gap_Gets_Closure_Steps",
				),
				Unit_Control(
					"Element/Common/Configuration/Source/Surface/Test.rs#TypeShape_Fact_Overlay_Reports_Removed_Shapes",
				),
			],
		},
		Row {
			ID: "contract.surface-closure",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Surface::Validate conform, Surface::Gap plan/graph, Surface::Report and Surface::Operation fail closed: non-derived Source, missing Tests/Certificate anchors, Disabled rows with verification, Verified rows with pending anchors, duplicate or unrepresented boundary members and missing gap plan steps are refused; closure report and the Container/Link graph measure the same rows.",

			Source: "Element/Common/Configuration/Source/Surface/Validate.rs",

			Structural_Gates: &[Validator("surface-descriptor")],

			Unit_Tests: &[
				Test(
					"Element/Common/Configuration/Source/Surface/Test.rs",
					"Conform_Rejects_Hand_Defined_Source_And_Duplicate_Address",
				),
				Test(
					"Element/Common/Configuration/Source/Surface/Test.rs",
					"Conform_Rejects_Verified_Row_With_Pending_Anchors",
				),
				Test(
					"Element/Common/Configuration/Source/Surface/Test.rs",
					"Conform_Rejects_Disabled_Row_With_Verification",
				),
				Test(
					"Element/Common/Configuration/Source/Surface/Test.rs",
					"Coverage_Requires_Exactly_One_Row_Per_Boundary_Member",
				),
				Test(
					"Element/Common/Configuration/Source/Surface/Test.rs",
					"Operation_Refuses_Disabled_And_Unimplemented_Execution",
				),
				Test(
					"Element/Common/Configuration/Source/Surface/Test.rs",
					"Report_Separates_Closed_Disabled_And_Open_Gaps",
				),
				Test(
					"Element/Common/Configuration/Source/Surface/Test.rs",
					"Gap_Graph_Rejects_Hand_Defined_Source_And_Missing_Edge_Source",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Common/Configuration/Source/Surface/Test.rs#Conform_Rejects_Hand_Defined_Source_And_Duplicate_Address",
				),
				Unit_Control(
					"Element/Common/Configuration/Source/Surface/Test.rs#Conform_Rejects_Verified_Row_With_Pending_Anchors",
				),
				Unit_Control(
					"Element/Common/Configuration/Source/Surface/Test.rs#Conform_Rejects_Disabled_Row_With_Verification",
				),
				Unit_Control(
					"Element/Common/Configuration/Source/Surface/Test.rs#Coverage_Requires_Exactly_One_Row_Per_Boundary_Member",
				),
				Unit_Control(
					"Element/Common/Configuration/Source/Surface/Test.rs#Operation_Rejects_Disabled_And_Unimplemented_Execution",
				),
				Unit_Control(
					"Element/Common/Configuration/Source/Surface/Test.rs#Gap_Graph_Rejects_Hand_Defined_Source_And_Missing_Edge_Source",
				),
			],
		},
		Row {
			ID: "contract.surface-variant-coverage",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Every generated build profile and variant (Mountain Full/RustOnly/NodeFirst/Embedded/Minimal, Node/Browser servers, all 96 profiles) resolves every canonical SurfaceDescriptor row without losing functionality or relying on a hand-maintained profile table.",

			Source: "Element/Maintain/Configuration/Source/FeatureCore/ProfileSurfaces.rs",

			Structural_Gates: &[Gate("VariantCoverageCheck")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Configuration/Source/FeatureCore/ProfileSurfaces/Test.rs",
					"Capability_Name_Resolves_Tier_Prefix_And_Family",
				),
				Test(
					"Element/Maintain/Test/Gate/Gate/Variant_Coverage.rs",
					"VariantCoverageCheckCompleteInputsAndOutcomeCache",
				),
				Test(
					"Element/Maintain/Test/Gate/Gate/Variant_Coverage.rs",
					"VariantCoverageCheckSelectedForChangedFiles",
				),
				Test(
					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Variant_Coverage_Check.rs",
					"Validate_Matrix_Refuses_Invalid_Capability_Value_Owner_And_Variant_Gaps",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/Configuration/Source/FeatureCore/ProfileSurfaces/Test.rs#Validate_Refuses_Findings_And_Accepts_Empty",
				),
				Unit_Control(
					"Element/Maintain/Test/Gate/Gate/Variant_Coverage.rs#VariantCoverageCheckCompleteInputsAndOutcomeCache",
				),
				Unit_Control(
					"Element/Maintain/Test/Gate/Gate/Variant_Coverage.rs#VariantCoverageCheckSelectedForChangedFiles",
				),
				Unit_Control(
					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Variant_Coverage_Check.rs#Validate_Matrix_Refuses_Invalid_Capability_Value_Owner_And_Variant_Gaps",
				),
			],
		},
		Row {
			ID: "contract.hand-defined-tables",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "New hand-defined fact tables in VS Code fact domains are rejected; existing authored or pending-migration tables are owned baseline exceptions whose replacement passes the single derived-source grammar.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Hand_Defined.rs",

			Structural_Gates: &[Validator("hand-defined")],

			Unit_Tests: &[Test(
				VALIDATE_TESTS,
				"hand_defined_flags_new_table_and_stale_baseline",
			)],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Element/Maintain/Test/Validate.rs#hand_defined_flags_new_table_and_stale_baseline",
			)],
		},
		Row {
			ID: "contract.shape-exhaustiveness",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Every canonical VS Code shape family maps to a SurfaceDescriptor row; missing/extra/unrepresented shapes and Missing/Stub implementations without owned Disabled decisions fail closed with no functionality loss.",

			Source: "Element/Maintain/Configuration/Source/Validate/Check/Shape_Exhaustiveness.rs",

			Structural_Gates: &[Validator("shape-exhaustiveness")],

			Unit_Tests: &[
				Test(
					"Element/Maintain/Configuration/Source/Validate/Check/Shape_Exhaustiveness.rs",
					"Missing_Addresses_Reports_Missing_Shape_And_Accepts_Present_Shape",
				),
				Test(
					VALIDATE_TESTS,
					"shape_exhaustiveness_fails_closed_without_facts",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Element/Maintain/Test/Validate.rs#shape_exhaustiveness_fails_closed_without_facts",
				),
				Unit_Control(
					"Element/Maintain/Configuration/Source/Validate/Check/Shape_Exhaustiveness.rs#Missing_Addresses_Reports_Missing_Shape_And_Accepts_Present_Shape",
				),
			],
		},
		Row {
			ID: "contract.carrier-law-model",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "The closed stratified algebra law family C1-C6/L1-L14/N1-N8/A1-A8 carries unique canonical codes, names, statements and families; law rows hold or violate with typed violations and coverage measures distinct held laws over the closed law set.",

			Source: "Substrate/Carrier/Source/LawModel.rs",

			Structural_Gates: &[],

			Unit_Tests: &[
				Test(
					"Substrate/Carrier/Test/Law/LawKind_Families_Round_Trip_And_Classify.rs",
					"Round_Trip_Law_Kind_Codes_And_Families",
				),
				Test(
					"Substrate/Carrier/Test/Law/LawRows_Hold_Violate_Evaluate_And_Coverage.rs",
					"Hold_Violate_Evaluate_Law_Rows_And_Measure_Coverage",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Substrate/Carrier/Test/Law/LawKind_Families_Round_Trip_And_Classify.rs#Round_Trip_Law_Kind_Codes_And_Families",
				),
				Unit_Control(
					"Substrate/Carrier/Test/Law/LawRows_Hold_Violate_Evaluate_And_Coverage.rs#Hold_Violate_Evaluate_Law_Rows_And_Measure_Coverage",
				),
			],
		},
		Row {
			ID: "contract.carrier-term-model",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Term syntax interprets closed constructors onto Carrier Entity semantics, Reify_Entity inverts them and Round_Trip holds; open and compound terms have no interpretation, and Algebra/IdentityMorphism preserve the carrier signature.",

			Source: "Substrate/Carrier/Source/TermModel.rs",

			Structural_Gates: &[],

			Unit_Tests: &[
				Test(
					"Substrate/Carrier/Test/Law/Term_Interpret_Reify_Round_Trips_Closed_Terms.rs",
					"Interpret_Reify_And_Round_Trip_Closed_Terms",
				),
				Test(
					"Substrate/Carrier/Test/Law/Algebra_And_IdentityMorphism_Contract.rs",
					"Report_Algebra_Arity_And_Map_Identity_Morphism",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[
				Unit_Control(
					"Substrate/Carrier/Test/Law/Term_Interpret_Reify_Round_Trips_Closed_Terms.rs#Interpret_Reify_And_Round_Trip_Closed_Terms",
				),
				Unit_Control(
					"Substrate/Carrier/Test/Law/Algebra_And_IdentityMorphism_Contract.rs#Report_Algebra_Arity_And_Map_Identity_Morphism",
				),
			],
		},
		Row {
			ID: "contract.carrier-measure-row-model",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Canonical measurement Container rows are built only through the validated New_* constructors; coverage/fulfillment/capacity/cost/score laws refuse zero denominators, numerator overflow, usage overflow, zero weight and out-of-range scores with closed error kinds.",

			Source: "Substrate/Carrier/Source/MeasureRowModel.rs",

			Structural_Gates: &[],

			Unit_Tests: &[
				Test(
					"Substrate/Carrier/Test/Law/Measurement_Row_Refusals_And_Coverage_Monotonicity.rs",
					"Refuse_Invalid_Measurement_Rows_And_Measure_Coverage_Monotonicity",
				),
				Test(
					"Substrate/Carrier/Source/Test.rs",
					"Measurement_Algebra_Is_Typed_And_Validated",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Substrate/Carrier/Test/Law/Measurement_Row_Refusals_And_Coverage_Monotonicity.rs#Refuse_Invalid_Measurement_Rows_And_Measure_Coverage_Monotonicity",
			)],
		},
		Row {
			ID: "contract.carrier-schema-model",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Expanded generic Container kinds (measurement, operation, boundary, runtime, collection, instrument, atom, nest, universe) keep one typed row body and validate through the shared measurement algebra.",

			Source: "Substrate/Carrier/Source/SchemaModel.rs",

			Structural_Gates: &[],

			Unit_Tests: &[
				Test(
					"Substrate/Carrier/Source/Test.rs",
					"Expanded_Measurement_Rows_Project_From_ContainerMeasure",
				),
				Test(
					"Substrate/Carrier/Source/Test.rs",
					"Expanded_Operation_Boundary_Runtime_Collection_Rows_Validate",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Substrate/Carrier/Source/Test.rs#Expanded_Measurement_Rows_Project_From_ContainerMeasure",
			)],
		},
		Row {
			ID: "contract.carrier-connector-model",

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: "Connector and Projection descriptors are kind-indexed Container rows over closed ConnectorKind/ProjectionKind families; Validate_Connector refuses an empty source, target or protocol (crossed boundary identity optional) and Validate_Projection refuses an empty source, target, generator, realization or digest.",

			Source: "Substrate/Carrier/Source/ConnectorModel.rs",

			Structural_Gates: &[],

			Unit_Tests: &[
				Test(
					"Substrate/Carrier/Test/Law/Connector_And_Projection_Descriptors_Round_Trip_And_Validate.rs",
					"Round_Trip_Connector_And_Projection_Kind_Families",
				),
				Test(
					"Substrate/Carrier/Test/Law/Connector_And_Projection_Descriptors_Round_Trip_And_Validate.rs",
					"Validate_Connector_And_Projection_Descriptors_And_Refuse_Invalid_Rows",
				),
			],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[Unit_Control(
				"Substrate/Carrier/Test/Law/Connector_And_Projection_Descriptors_Round_Trip_And_Validate.rs#Validate_Connector_And_Projection_Descriptors_And_Refuse_Invalid_Rows",
			)],
		},
	];

	ROWS
}

/// Generates one coverage row per registered validator or derivation-gate
/// descriptor: the row identity is the registered name, the statement is the
/// registry description, the source is the owning registry file and the one
/// structural gate is the descriptor's own reference. Descriptors keep
/// registry order.
pub fn Generated_Rows(Descriptors: &'static [Gate_Descriptor]) -> Vec<Row> {
	let mut Out: Vec<Row> = Vec::with_capacity(Descriptors.len());

	for Descriptor in Descriptors {
		Out.push(Row {
			ID: Descriptor.Reference.Name,

			Kind: Invariant_Kind::Contract_Invariant,

			Statement: Descriptor.Description,

			Source: Descriptor.Source,

			Structural_Gates: std::slice::from_ref(&Descriptor.Reference),

			Unit_Tests: &[],

			Vitest_Tests: &[],

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: &[],
		});
	}

	Out
}

/// Explicit inputs for named `Gate::Fn` gates referenced by the matrix or
/// ledger.
pub fn Gate_Inputs() -> &'static [Gate_Input] {
	static ROWS: &[Gate_Input] = &[
		Gate_Input {
			Name: "CodegenCheck",

			Inputs: &[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Codegen_Check.rs",
				),
				Declare_File("Element/Maintain/Configuration/Source/Codegen"),
				Declare_File("Element/Maintain/CodegenEngine/Source"),
				Declare_File("Element/Maintain/CodegenOutput/Source"),
				Declare_File("Element/Maintain/CodegenProduct/Source"),
				Declare_File("Element/Maintain/CodegenSync/Source"),
				Declare_File("Element/Maintain/CodegenContract/Source"),
				Declare_File("Element/Maintain/CodegenDTO/Source"),
				Declare_File("Element/Maintain/CodegenDTOModel/Source"),
				Declare_File("Element/Maintain/CodegenTier/Source"),
				Declare_File("Element/Maintain/CodegenTransport/Source"),
				Declare_File(
					"Element/Maintain/CodegenDiagnosticRegistry/Source",
				),
				Declare_File("Element/Maintain/CodegenDirectoryFence/Source"),
				Declare_File("Element/Maintain/CodegenEndpoint/Source"),
				Declare_File(
					"Element/Maintain/CodegenEnvironmentDescriptor/Source",
				),
				Declare_File(
					"Element/Maintain/CodegenEnvironmentRegistry/Source",
				),
				Declare_File("Element/Maintain/CodegenIdentity/Source"),
				Declare_File(
					"Element/Maintain/CodegenLanguageFeatureSurface/Source",
				),
				Declare_File(
					"Element/Maintain/CodegenMainThreadProtocol/Source",
				),
				Declare_File("Element/Maintain/CodegenObjectOwnership/Source"),
				Declare_File("Element/Maintain/CodegenPathLayout/Source"),
				Declare_File("Element/Maintain/CodegenProtocol/Source"),
				Declare_File("Element/Maintain/CodegenReverse/Source"),
				Declare_File("Element/Maintain/CodegenServices/Source"),
				Declare_File(
					"Element/Maintain/CodegenSkyBridgeAdapters/Source",
				),
				Declare_File("Element/Maintain/CodegenTransport/Source"),
				Declare_File("Element/Maintain/CodegenTerminalRegistry/Source"),
				Declare_File(
					"Element/Maintain/CodegenURISchemeRegistry/Source",
				),
				Declare_File("Element/Maintain/CodegenValueConverters/Source"),
				Declare_File("Element/Maintain/FeatureCore/Source"),
				Declare_File("Element/Maintain/Knowledge/Source"),
				Declare_Owner("Maintain"),
			],
		},
		Gate_Input {
			Name: "DTOParity",

			Inputs: &[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Check/State/DTO_Parity.rs",
				),
				Declare_File(
					"Element/Maintain/CodegenDTO/Source/Generator/DTO.rs",
				),
				Declare_File("Element/Maintain/DeriveDTO/Source/DTO"),
				Declare_File("Element/Mountain/Configuration/Source"),
				Declare_File("Element/Common/Configuration/Source/Contract"),
				Declare_File("Element/Sky/Source/Generated/DTO"),
				Declare_File(
					"Element/Common/Configuration/Source/Generated/Contract",
				),
			],
		},
		Gate_Input {
			Name: "TemplateCheck",

			Inputs: &[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Template_Check.rs",
				),
				Declare_File("Element/Maintain/Configuration/Source/Template"),
				Declare_File(
					"Element/Maintain/Configuration/Source/Template.rs",
				),
				Declare_File(".env.Land*"),
				Declare_File("Element/Maintain/Format/Source/Exclusion"),
				Declare_File("Element/Maintain/Format/Source/Exclusion.rs"),
				Declare_File(".prettierignore"),
				Declare_File("rustfmt.toml"),
				Declare_File(".vscode/settings.json"),
				Declare_File(".gitignore"),
				Declare_File("turbo.json"),
				Declare_File(
					"Element/Maintain/Configuration/Source/Registry.rs",
				),
				Declare_File(
					"Element/Maintain/GeneratorRegistry/Source/Library.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Configuration",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Configuration.rs",
				),
				Declare_File("Element/Maintain/ConfigurationCore/Source"),
				Declare_File("Element/Maintain/ConfigurationCore/Cargo.toml"),
				Declare_File(".config/land/profiles.toml"),
				Declare_File(".vscode/land-config.json"),
				Declare_File("Cargo.toml"),
				Declare_File("Element/*/Cargo.toml"),
				Declare_File(".config/land/generated"),
				Declare_File(".npmrc"),
				Declare_File("Element/*/.npmrc"),
				Declare_File(".cargo/config.toml"),
				Declare_File("Element/*/tsconfig.check.json"),
				Declare_File("Element/README.md"),
				Declare_File("Element/*/README.md"),
				Declare_File("Element/*/Source/Template.rs"),
				Declare_File("Element/*/Template.rs"),
				Declare_File("Element/Mountain/*.svg"),
				Declare_File("Element/Mountain/tauri.conf.prod.json"),
			],
		},
		Gate_Input {
			Name: "ProfileMatrixCheck",

			Inputs: &[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Profile_Matrix_Check.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Build/Resolution/Profile_Descriptor",
				),
				Declare_File(
					"Element/Common/Configuration/Source/Domain/Profile",
				),
				Declare_File("Element/Mountain/Cargo.toml"),
				Declare_File(".config/land/generated/Profile_Descriptors.rs"),
				Declare_File(".config/land/generated/pairings.toml"),
			],
		},
		Gate_Input {
			Name: "BuildEnvReadCheck",

			Inputs: &[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Build_Environment_Read_Check.rs",
				),
				Declare_File("Element"),
				Declare_File("Substrate"),
			],
		},
		Gate_Input {
			Name: "ContributionGraphCheck",

			Inputs: &[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Contribution_Graph_Check.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/ContributionGraph",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/ContributionGraph.rs",
				),
				Declare_File("Element/Maintain/ContributionGraph/Source"),
				Declare_Digest(
					"Target/Knowledge.redb#DerivedContributionGraphReport",
				),
			],
		},
		Gate_Input {
			Name: "ImplementationStateCheck",

			Inputs: &[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Implementation_State_Check.rs",
				),
				Declare_File(
					"Element/Maintain/Implementation/Source/Library.rs",
				),
				Declare_File(
					"Element/Maintain/Implementation/Source/Implementation",
				),
				Declare_Digest(
					"Target/Knowledge.redb#DerivedImplementationState",
				),
			],
		},
		Gate_Input {
			Name: "MountainSourceGeneratedCheck",

			Inputs: &[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Mountain_Source_Generated_Check.rs",
				),
				Declare_File("Element/Mountain/Configuration/Generated/Rest"),
				Declare_File("Element/Mountain/Configuration/Source"),
				Declare_File("Element/Rest/Configuration/Source/Fact"),
				Declare_Digest("Target/Knowledge.redb#Upstream.FactSnapshot"),
			],
		},
		Gate_Input {
			Name: "TrackModelCheck",

			Inputs: &[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Track_Model_Check.rs",
				),
				Declare_File(
					"Element/Mountain/Configuration/Generated/Rest/TrackModel.rs",
				),
				Declare_File("Element/Mountain/Lower"),
				Declare_File("Element/Mountain/Configuration/Source"),
			],
		},
		Gate_Input {
			Name: "VerificationMatrixCheck",

			Inputs: &[
				Declare_File("Element/Maintain/Configuration/Source/Gate.rs"),
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/VerificationMatrix",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/VerificationMatrix.rs",
				),
				Declare_File("Element/Maintain/VerificationMatrix/Source"),
				Declare_File(
					"Element/Maintain/Configuration/Source/Registry.rs",
				),
				Declare_File(
					"Element/Maintain/GeneratorRegistry/Source/Library.rs",
				),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
				Declare_File("Element/Maintain/Scenario/Source"),
			],
		},
		Gate_Input {
			Name: "VariantCoverageCheck",

			Inputs: &[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Check/Surface/Variant_Coverage_Check.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/FeatureCore",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/FeatureCore.rs",
				),
				Declare_File("Element/Maintain/FeatureCore/Source"),
				Declare_File(
					"Element/Maintain/Configuration/Source/Build/Resolution/Profile_Descriptor",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Build/Resolution/Route",
				),
				Declare_File("Element/Maintain/Configuration/Source/Template"),
				Declare_File("Element/Maintain/DeriveTransport/Source"),
				Declare_File("Element/Common/Configuration/Source/Surface"),
				Declare_File("Element/Common/Configuration/Source/Surface.rs"),
				Declare_File(".config/land/generated/Profile_Descriptors.rs"),
				Declare_File(".config/land/profiles.toml"),
				Declare_File(
					"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",
				),
				Declare_Digest(
					"Target/Knowledge.redb#DerivedMainThreadProtocol",
				),
				Declare_Digest("Target/Knowledge.redb#DerivedSurface"),
				Declare_Digest("Target/Knowledge.redb#DerivedFeatureGraph"),
				Declare_Digest("Target/Knowledge.redb#Upstream.VSCodeProtocol"),
				Declare_Digest(
					"Target/Knowledge.redb#Upstream.VSCodeDTSSurface",
				),
				Declare_Digest("Target/Knowledge.redb#Upstream.VSCodeSchema"),
			],
		}
	];
 
	ROWS
}
 
/// Known bug-class rules with no effective registered check yet.
pub fn Gaps() -> &'static [Gap] {
	static GAPS: &[Gap] = &[];

	GAPS
}

use ::GeneratorRegistry::{Declare_Digest, Declare_File, Declare_Owner};

use super::Model::{
	Control_Kind,
	Evidence_Reference,
	Gap,
	Gate_Descriptor,
	Gate_Input,
	Gate_Kind,
	Gate_Reference,
	Invariant_Kind,
	Negative_Control,
	Probe_Reference,
	Row,
	Test_Reference,
};
