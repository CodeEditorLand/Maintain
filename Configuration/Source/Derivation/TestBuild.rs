//! # Derivation::TestBuild: static contract and build-only provenance for the upstream test-build system
//!
//! ## Contract
//!
//! - `Input { Root }`: the Land root holding the authored test-build contract
//!   sources listed in `Inputs`: Rest's staged harness list
//!   (`Test/Stage/Harness.rs`), Rest's default test root
//!   (`Test/Gate/Roots.rs`), Maintain's explicit test-build axis
//!   (`Build/Driver/CLI/Environment/Test_Build.rs`), the root `package.json`,
//!   the Rest-owned declarative applicability overlay
//!   (`Element/Rest/Test/Upstream/Applicability/land.json`), the Sky harness
//!   directory (`Element/Sky/Source/Workbench/TestHarness`), the Rest-owned
//!   upstream entry scripts (`Element/Rest/Test/Upstream/{Run.mjs,Build.ps1,
//!   ElectronOracle.mjs}`) and the Mountain-owned test entry scripts
//!   (`Element/Mountain/Test/Run.ps1`,
//!   `Element/Mountain/Test/App/TauriIPCTransport.test.mjs`). The shared
//!   runtime harness under `Script/Test/{run.mjs,lib,lanes,test}` is the one
//!   delegated implementation, not a second owner entry. It also fingerprints
//!   the element-local test program declarations
//!   (`Element/Rest|Mountain|Cocoon/Configuration/Test/Program.json`) and the
//!   Rest build-program source constants (`Test/Build/Program.rs`).
//! - `Fingerprint` digests every declared input through
//!   `Provenance::Digest::Declared::Input::Fn`; any missing input is an `Error::Input` naming
//!   the path. A change to any harness asset, pin, script, overlay rule or
//!   default changes the key.
//! - `Derive` is pure and read-only. It validates the authored contract and
//!   returns a typed `Output` with counts and deterministic `Problems`:
//!   - Harness: Rest's `Harness::Files` list has no duplicates, contains every
//!     required real-Mocha asset (`REQUIRED_HARNESS`), every staged asset
//!     exists non-empty under the Sky harness directory, and every harness file
//!     except `NOT_STAGED` (`README.md`, `selftest.mjs`) is staged. The list
//!     and the directory are compared as sets so drift in either direction is
//!     reported (`harness-*`).
//!   - Dependencies: root `devDependencies` pin every `TEST_DEV_DEPENDENCIES`
//!     entry to the exact upstream-compatible version, none of them leaks into
//!     product `dependencies`, every `TEST_SCRIPTS` entry has its exact command
//!     and no package lifecycle hook invokes `Script/Test`,
//!     `Element/Rest/Test/Upstream` or `Element/Mountain/Test`, or enables
//!     `LandTestMode` or `TestStage` (`test-dependency-*`, `test-script-*`,
//!     `test-lifecycle-hook`, `package-json-invalid`).
//!   - Applicability overlay: `schema` is `land.test.applicability.v1`,
//!     `profile`/`description` are non-empty, `generatedFrom` is a non-empty
//!     string array, `rules` is non-empty with unique `id`, relative
//!     `vs/...*.test` `module`, a class from `APPLICABILITY_CLASSES`, non-empty
//!     `reason`/`evidence`, at least one declared title or regex source, no
//!     duplicate title within a rule or across rules for the same module, and
//!     only `REQUIRES_KEYS` with their documented shapes (`applicability-*`).
//!   - Defaults: Maintain's `DEFAULT_ROOTS` equals Rest's `Roots::Const`;
//!     Maintain's `DEFAULT_HARNESS_REL` resolves to the Sky harness directory
//!     containing `harness.html` (`default-*`).
//!   - Element-local test programs: Rest, Mountain and Cocoon each declare
//!     `land.test.program.v1` manifests with non-empty `programs`, unique ids,
//!     owner equal to the declaring element, non-empty kind/gate, and every
//!     program declaring the boolean `default: false`. The Rest build program
//!     (`land.test.build.rest`) must be `kind: build`, `feature: TestStage`,
//!     `gate: LandTestMode=1`, `featureGate { cargo: TestStage, default: false,
//!     env: LandTestMode }`, BuildOnly artifact `out/vs/land-test/
//!     test-build.json` and certificate `out/vs/land-test/
//!     test-build.certificate.json`, schemas `{ artifact: 1, manifest: 2,
//!     runtime: 1, certificate: Land.Certificate/1 }`, consumers including
//!     Mountain and Cocoon. Each consumer element must declare at least one
//!     program consuming `out/vs/land-test/test-build.json` with manifest
//!     schema 2, artifact schema 1 and runtime schema 1 (`test-program-*`).
//! - `Provenance` stamps the canonical `Land.Certificate/1` fields: generator
//!   `Maintain TestBuildContract`, the catalog regeneration command,
//!   `BuildOnly` policy, the digest rows of every declared input as `Inputs`,
//!   findings, six invariants (`ContractConsistent`, `HarnessAssetsComplete`,
//!   `TestDependenciesPinned`, `ApplicabilityOverlayValid`, `DefaultsAligned`,
//!   `TestProgramsDefaultOff`) and metadata recording that only authored
//!   contract sources were attested.
//! - `Artifacts` emits one canonical certificate at
//!   `Target/land-test/TestBuildContract.certificate.json`. The path is under
//!   `Target/`, so the row is `BuildOnly`: it is never checked in, is emitted
//!   only by an explicit `Machine::Emit` / `Derivations Emit --Only
//!   Maintain.TestBuildContract`, and the catalog `Check` is a no-op. The
//!   catalog/ledger `Certificate` link stays empty (like other rows without a
//!   checked-in certificate) because the generic registry and provenance gates
//!   require a linked certificate file to exist; the output row still declares
//!   the build-only path and `BuildOnly` policy.
//!
//! ## Limits
//!
//! - This domain attests the *authored* contract, not a staged build tree: it
//!   does not read `out/vs/land-test/manifest.json`, `test-runtime.json` or a
//!   packaged `BUILD.json`, and it does not execute any test. Behavioural
//!   evidence stays with the test runners and their reports.
//! - The Rust sources are read as text for their `const` declarations (harness
//!   list, default root, default harness directory); a renamed constant is
//!   reported as unreadable rather than silently passing.
//! - `REQUIRED_HARNESS`, the dependency pins and the script commands are policy
//!   constants owned here; the harness directory and Rest's `Harness::Files`
//!   remain the single lists of assets and are checked against each other.
//!
//! ## Hierarchy
//!
//! - Authored const leaves one per former `pub const` (values verbatim).
//! - `Input`, `Output` (struct + `Ok`), `Domain` (unit struct + `impl DerivationDomain`).
//! - Function leaves one per former function; public `Provenance_Generator`, `Stamp`, `Certificate_Text` stay public.

pub mod Domain_ID;

pub mod Domain_Version;

pub mod Generator;

pub mod Regen_Command;

pub mod Provenance_Generator;

pub mod Certificate_Relative;

pub mod Harness_Manifest_Relative;

pub mod Roots_Source_Relative;

pub mod Test_Axis_Relative;

pub mod Package_Relative;

pub mod Applicability_Relative;

pub mod Harness_Dir_Relative;

pub mod Upstream_Run_Relative;

pub mod Upstream_Build_Relative;

pub mod Upstream_Oracle_Relative;

pub mod Mountain_Run_Relative;

pub mod Mountain_IPC_Test_Relative;

pub mod Rest_Program_Relative;

pub mod Rest_Program_Source_Relative;

pub mod Mountain_Program_Relative;

pub mod Cocoon_Program_Relative;

pub mod Test_Program_Schema;

pub mod Rest_Build_Program_ID;

pub mod Build_Artifact_Relative;

pub mod Build_Certificate_Relative;

pub mod Applicability_Schema;

pub mod Inputs;

pub mod Required_Harness;

pub mod Not_Staged;

pub mod Test_Dev_Dependencies;

pub mod Test_Scripts;

pub mod Lifecycle_Scripts;

pub mod Lifecycle_Forbidden_Tokens;

pub mod Applicability_Classes;

pub mod Requires_Keys;

pub mod Input;

pub mod Output;

pub mod Read_Text;

pub mod Quoted_Strings;

pub mod Extract_String_Array;

pub mod Extract_Const_String;

pub mod Check_Harness;

pub mod Check_Package;

pub mod Check_Applicability;

pub mod Program_String;

pub mod Check_Test_Programs;

pub mod Check_Defaults;

pub mod Domain;

pub mod Problems_Without;

pub mod Stamp;

pub mod Certificate_Text;

