<table>
	<tr>
		<td colspan="1">
			<h3 align="center">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://editor.land/Dark/Image/GitHub/Land.svg" />
					<source media="(prefers-color-scheme: light)" srcset="https://editor.land/Image/GitHub/Land.svg" />
					<img width="28" alt="Land Logo" src="https://editor.land/Image/GitHub/Land.svg" />
				</picture>
			</h3>
		</td>
		<td colspan="3" valign="top">
			<h3 align="center">
				Maintain&#x2001;💪🏻
			</h3>
		</td>
	</tr>
</table>

---

# [**Maintain**][Maintain] 💪🏻 Deep Dive

[`Maintain`][Maintain] 💪🏻 is the Rust CLI and library that maintains the
[`Land`][Land] 🏞️ tree. It is not a shell-script collection: every operation is
a CLI verb matched exhaustively in `Configuration/Source/CLI/Verb.rs`, and every
definition lives in one atomic file under `Configuration/Source`.

---

## Table of Contents 📑

1. [Architecture](#architecture)
2. [Key Modules](#key-modules)
3. [Verb Groups](#verb-groups)
4. [Build Profiles and Variants](#build-profiles-and-variants)
5. [Codegen and Generation Registry](#codegen-and-generation-registry)
6. [Scripts and Release](#scripts-and-release)
7. [Knowledge and Gates](#knowledge-and-gates)
8. [Integration Points](#integration-points)
9. [Configuration](#configuration)
10. [Telemetry](#telemetry)
11. [Related Documentation](#related-documentation)

---

## Architecture 🏗️

```mermaid
graph TB
    subgraph "Maintain CLI"
        Verb["Configuration/Source/CLI/Verb.rs<br/>64 verbs"]
        Root["Configuration/Source/CLI/Root.rs<br/>clap parser"]
        Dispatch["Configuration/Source/CLI/Run/Contract/Dispatch.rs<br/>exhaustive dispatch"]
        Policy["Policy / Update"]
        Repository["Repository"]
        Format["Format"]
        Transfer["Transfer / Test"]
        Codegen["Codegen / Template / Documentation / Derive"]
        Knowledge["Knowledge / Plan / Receipt / Reconcile"]
        Build["Build / Run / Infer / Substitute / Container"]
        Gates["Gate / Assembly / Census / Catalogue"]
    end

    Root --> Verb
    Verb --> Dispatch
    Dispatch --> Policy
    Dispatch --> Repository
    Dispatch --> Format
    Dispatch --> Transfer
    Dispatch --> Codegen
    Dispatch --> Knowledge
    Dispatch --> Build
    Dispatch --> Gates
```

[Maintain][Maintain] 💪🏻's definitions are atomic: one file per subject under
`Configuration/Source/<Context>/<Operation>/<Relation...>/Subject.rs`, with
`Library.rs` holding declarations only. The path grammar and the `//!` module
docs are the architecture.

---

## Key Modules 🗺️

| Path                                                                      | Description                                                                                                                           |
| ------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/CLI/Verb.rs`                                        | One verb enum with explicit command spellings                                                                                         |
| `Configuration/Source/CLI/Root.rs`                                        | `clap` root parser named [`Maintain`][Maintain] 💪🏻                                                                                    |
| `Configuration/Source/CLI/Run/Contract/Dispatch.rs`                       | Exhaustive verb dispatch                                                                                                              |
| `Configuration/Source/CLI/Run.rs`                                         | Run categories and the `Fn` re-export                                                                                                 |
| `Configuration/Source/Policy.rs`                                          | Resolved policy                                                                                                                       |
| `Configuration/Source/Update.rs`                                          | Dependency update planning and applying                                                                                               |
| `Element/Maintain/Repository/Source/`                                     | Closed git operation set, remote access, upkeep and integration in the `Repository` leaf crate                                        |
| `Element/Maintain/Format/Source/`                                         | Tree format passes, line-ending and Markdown-table rules in the `Format` leaf crate                                                   |
| `Element/Maintain/GeneratorRegistry/Source/`                              | Pure generation-registry data tables (owners, findings, overlaps, splice-allow, generators, derivations, artifacts, inputs, CLI verbs) in the `GeneratorRegistry` leaf crate |
| `Element/Maintain/Dependency/Source/`                                     | Dependency-pin, drift and toolchain leaf crate: Cargo/extension/gitlink/upstream pin manifest, read-only projections, drift, provenance, package managers, toolchains and the `dependency-pins` check |
| `Element/Maintain/ServiceGraph/Source/`                                   | Static service-graph derivation leaf crate over workbench DI, Sky/Wind service bag and Mountain Tauri managed state: parsing, graph construction, profile reachability, validation and reporting |
| `Element/Maintain/StateAuthority/Source/`, `Element/Maintain/DecisionPolicy/Source/` | State-authority matrix and decision-policy derivations in their leaf crates                                                          |
| `Element/Maintain/Serve/Source/`, `Element/Maintain/Watch/Source/`        | Static HTTP host and incremental watch loop in their leaf crates                                                                      |
| `Element/Maintain/Fixture/Source/`, `Element/Maintain/Manifest/Source/`   | Store fixture environment and manifest model in their leaf crates                                                                     |
| `Element/Maintain/Mine/Source/`, `Element/Maintain/Plan/Source/`, `Element/Maintain/Receipt/Source/`, `Element/Maintain/Reconcile/Source/`, `Element/Maintain/Resolve/Source/`, `Element/Maintain/Verify/Source/`, `Element/Maintain/Viewer/Source/` | Miner round, plan/receipt/reconcile/resolve/verify and ConsoleViewer in their leaf crates |
| `Element/Maintain/Transfer/Source/`                                       | Tree copy and repository moves in the `Transfer` leaf crate                                                                           |
| `Element/Maintain/ValidateModel/Source/`                                  | Shared validator model (report/severity, options, read-only repository helpers, parser extractors) in the `ValidateModel` leaf crate   |
| `Configuration/Source/Test.rs`                                            | Cargo test/check wrapper and built-output telemetry scan                                                                              |
| `Configuration/Source/Codegen.rs`, `Element/Maintain/Codegen*/Source/`    | Codegen dispatch (`Engine`); generators, contract and DTO derivation in the split `Codegen*` leaf crates                             |
| `Configuration/Source/Template.rs`                                        | Template rendering                                                                                                                    |
| `Configuration/Source/Documentation.rs`                                   | Rustdoc render and verify                                                                                                             |
| `Element/Maintain/Derive*/Source/`                                        | Behavioural IR derivation (the `Implementation` ledger in the `Implementation` leaf crate; base `Derive` and split `Derive*` leaf crates) |
| `Configuration/Source/Script.rs`, `Element/Maintain/Release/Source/`      | Environment scripts; version planning in the `Release` leaf crate                                                                     |
| `Configuration/Source/Knowledge.rs`, `Element/Maintain/Knowledge/Source/` | Knowledge store and reconcile verbs; database, reader and records in the `Knowledge` leaf crate                                       |
| `Configuration/Source/Build.rs`, `Configuration/Source/Run.rs`            | Configuration-driven build and dev run                                                                                                |
| `Configuration/Source/Gate.rs`                                            | Shared-model gates, including the committed `EffectClaims` and `TrackModel` byte checks                                               |
| `Element/Maintain/Container/Source/`                                      | Compose stack operations (`Up`, `Down`, `ConsoleUp`, `ConsoleDown`) in the `Container` leaf crate                                     |
| `Element/Maintain/Icon/Source/`                                           | App icon set generation from the shared or Reactor SVG template in the `Icon` leaf crate                                              |
| `Element/Maintain/Boundary/Source/`                                       | Maintenance-plane boundary gate in the `Boundary` leaf crate                                                                          |
| `Configuration/Source/CLI/Eliminate.rs`                                   | Filesystem layer for the shared inliner                                                                                               |
| `Configuration/Source/Build/Contract/Target/Supported.rs`                 | Four supported release platforms                                                                                                      |
| `Configuration/Source/Build/Contract/Target/Current.rs`                   | Compile-time host platform                                                                                                            |
| `Configuration/Source/Registry.rs`                                        | Typed codegen verb, derivation gate and validator registry                                                                            |
| `Target/Knowledge.redb#DerivedImplementationState`                        | Typed implementation-state rows (`Maintain.Derive.Implementation`)                                                                    |
| `Source/Template.rs`                                                      | Element template source                                                                                                               |
| `Test/Assembly.rs`, `Test/Boundary.rs`                                    | Assembly and boundary tests                                                                                                           |

---

## Verb Groups 📟

1. **Plan from policy** - `Policy`, `Scopes`, `Dev`, `Debug`, `List`,
   `Integration`.
2. **Keep the tree** - `Repository`, `Update`, `Format`, `Transfer`, `Test`.
3. **Generate and render** - `Codegen`, `Documentation`, `Template`, `Derive`,
   `Icon`, `TypeCheck`, `Parse`, `Eliminate`.
4. **Inspect and guard shared models** - `Graph`, `Assembly`, `Manifest`,
   `Cell`, `Provider`, `Material`, `Declare`, `Activation`, `ReceiptFile`,
   `Invocation`, `Gate`, `Census`, `Catalogue`.
5. **Read and reconcile** - `Knowledge`, `Place`, `Pages`, `Workaround`,
   `Claim`, `Publish`, `Ask`, `Duplicates`, `Tick`, `Dispatch`, `Resolve`,
   `Plan`, `Receipt`, `Verify`, `Reconcile`, `Console`, `Explore`, `Review`,
   `Mine`, `Eval`, `Triage`, `Ignore`, `Promote`, `Corpus`.
6. **Build and run** - `Build`, `Run`, `Infer`, `Substitute`, `Container`.
7. **Script and release** - `Script`, `Release`.
8. **Environment passthrough** - passes every word after `--` to the
   environment-driven build command.

`CLI::Run::Contract::Dispatch::Fn` covers every `CLI::Verb::Enum` variant with a
named arm; a new verb cannot be parsed and then forgotten.

---

## Build Profiles and Variants 🚀

`Build` is configuration-driven and reads `.vscode/land-config.json` (or
`--Config`) with the build argument set from
`Configuration/Source/CLI/Build/Argument.rs`.

| Form                              | Meaning                                                                                                                                                                                                                                                                                                                                                                  |
| --------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `Maintain Build --Profile <name>` | Build one named profile. Named profiles include `debug`, `debug-electron`, `debug-mountain`, `production`, `release`, `web-browser`, `bundler-preparation`, `oxc-bundle` and `swc-bundle`, plus route and alias profiles such as `release-server`, `release-sidecar`, `release-minimal`, `debug-grove`, `production-grove`, `debug-grove-web` and `production-grove-web` |
| `Maintain Build --Variant <name>` | Build one shell variant. The ten shells are `Browser`, `BrowserProxy`, `Electron`, [`Mountain`][Mountain] ⛰️, `Node`, `Bundled/Browser`, `Bundled/Electron`, `Bundled/Sessions`, `Bundled/Workbench` and `Mountain/WebviewHost`; `--Flavor` overlays `RustOnly`, `NodeFirst`, `Full`, `Bundled` and `Reactor` joined by `+`                                              |

- `Build::Resolution::Variant::Resolution::Resolve` resolves the shell page,
  workbench entry, workbench flags, `.env.Land.*` flavor overlays, tier table
  and flavor digest; `RustOnly`, `NodeFirst` and `Full` together are refused
- `Default_Profile` maps `Browser`, `BrowserProxy` and `Node` to `debug`,
  `Electron` to `debug-electron`, and everything else to `debug-mountain`
- `Build::Driver::CLI::Fn` dispatches the subcommands `Build`, `ListProfiles`,
  `ShowProfile`, `ValidateProfile`, `Resolve` and `Plan`, then handles
  `--Variant` or `--Flavor` before `--Profile`; `Build`, `ShowProfile`,
  `Resolve` and `Plan` resolve through `Build::Resolution::Plan`
- A real build takes the advisory lock at `Target/Build.lock` and the
  shared-cache build lease at `<Hosted::Cache::Shared::Root>/Build.lock`; a
  second live build in any worktree of the checkout is refused with the owner
  pid, and a stale lock is recovered when the OS releases it
- `Build` runs `Codegen::Sync` before `Prepare` (skipped on `--DryRun`),
  compiles [`Wind`][Wind] 🍃 first, compiles [`Cocoon`][Cocoon] 🦋 when the
  route spawns the extension host, and starts the child build through the
  environment-passthrough verb
- `--DryRun` stops before the child process and writes no store rows or receipts
- Profile environment merges in layer order: compiler default, template, shell
  when `--MergeEnv` is true, profile, then CLI overrides
- `Build::Driver::CLI` does not implement the Tauri or [Rest][Rest] ⛱️ build; it
  resolves a profile and invokes the child binaries
- `Build::Contract::Target::Supported` lists the four release platforms:
  `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu` and
  `x86_64-pc-windows-msvc`; `Target::Current` reports `unknown` and
  `IsSupported = false` for unsupported pairs

---

## Codegen and Generation Registry 🧩

`Codegen` runs the generators declared by `Codegen::Engine::Verb::Enum`; the
artifact-producing verbs are:

| Generator   | Output                                                                                                                                                          |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Product`   | Merges the resolved `Product*` variables into `product.json` when the bytes differ                                                                              |
| `Identity`  | Emits the typed product identity module and fans `product.json` copies into runtime targets                                                                     |
| `Sync`      | Emits the handler registry and the IPC channel, route, define and stub mirrors                                                                                  |
| `Contract`  | Extracts one upstream operation and writes its plan                                                                                                             |
| `Reconcile` | Compares the plan against the export that claims it                                                                                                             |
| `Tier`      | Emits the [Wind][Wind] 🍃 tier mirror from the capability table                                                                                                 |
| `Reverse`   | Renders the [Cocoon][Cocoon] 🦋 reverse route manifest and adapters and splices the generated `RouteFacts` section; the generated module exports its counts     |
| `Services`  | Renders the [Sky][Sky] 🌌 bridge `Services.d.ts` from the [Sky][Sky] services manifest and [Rest][Rest] ⛱️ facts                                                |
| `Transport` | Renders the Rust and TypeScript transport manifest tables from `DeriveTransport::Transport`                                                                              |
| `DTO`       | Renders the [Common][Common] 🧑🏻‍🏭 DTO families into the [Sky][Sky] `.d.ts` and [Mountain][Mountain] `.rs` outputs plus the folded cross-language contract modules |

The remaining verbs are `Endpoint`, `DirectoryFence`, `MainThreadProtocol`,
`Protocol`, `Surface`, `LanguageFeatureSurface`, `SkyBridgeAdapters`,
`DiagnosticRegistry`, `EnvironmentRegistry`, `URISchemeRegistry`,
`TerminalRegistry`, `ValueConverters`, `ObjectOwnership`, `PathLayout` and
`EnvironmentDescriptor`; `Reconcile` compares a Plan with an Export and emits
nothing, and `Profiles` is emitted by `Template::Profiles::Project` and gated by
`TemplateCheck`.

- TypeScript outputs are rendered by the OXC TypeScript machine (parse, OXC
  codegen, round-trip, tsrs gate) from typed `Syntactic::TypeScript::Model`
  values or OXC-parsed authored text
- `--DryRun` prints what the generator would write; `--Check` fails when the
  tree differs from the generated output
- The pure data tables in `Element/Maintain/GeneratorRegistry/Source/Library.rs` are
  the generator registry: 39 generators and 196 outputs owned by
  [Maintain][Maintain] 💪🏻, [Exchange][Exchange] 🔁 and [Common][Common] 🧑🏻‍🏭; they
  also record owners, zero report-mode findings, an empty overlap allowlist and
  the splice allowlist. A generator-section derivation projects its ledger row
  from the single `Generators()` row, and a codegen verb derives its ledger id
  from that same `Verb` link
- `Registry::Ledger::Fn()` decodes the same `Registry::Projection::Rows()` that
  `Registry::Projection::Publish` publishes as
  `Target/Knowledge.redb#DerivedGenerationRegistry` rows;
  [Exchange][Exchange] 🔁 reads them through `Exchange::Generation::Fn` and
  returns the typed generation summary in memory and no generated JSON exists
- `Gate` runs `GenerationRegistryCheck`, `GenerationCollisionCheck`,
  `GenerationSpliceCheck`, `GenerationProvenanceCheck` and `TypeScriptValidity`
  over the registry and generated outputs

---

## Scripts and Release 📦

`Script` runs one environment or release script over the tree (`Profile`,
`Environment`, `Marker`, `Clean`, `Capture`, `Sign`, `Notarize`, `Updater`) and
supports the `Profile` actions `List`, `Show`, `Validate`, `Workbenches` and
`Features`. `Sign`, `Notarize` and `Updater` are the distribution operations:
host signing, macOS notarization/staple and updater signing plus `latest.json`.
`Release` plans or writes the version, its crates and its notes from a
`--From`/`--To` range; `--Version`, `--DryRun` and `--Apply` control the plan
and the write.

[Maintain][Maintain] 💪🏻 ships no `.sh` scripts. Each Element keeps its own
build/smoke scripts (`prepublishOnly.sh`, and `Run.sh` where present), alongside
`Element/Common/Source/RestBinary.source`, `Element/Vine/Test/Run.sh` and
`Element/Mountain/Configuration/Source/Environment/Runtime/Terminal/ZSHrc.template`.

---

## Knowledge and Gates 🧠

### Knowledge and Console 🗄️

- `Knowledge` fills the store from a services fact or shows what it holds;
  `--Store` selects the store (default `Target/Knowledge.redb`)
- `Place`, `Pages`, `Workaround`, `Claim`, `Publish` and `Ask` declare
  placements, publish artefacts and poll what was published
- `Duplicates`, `Tick`, `Dispatch` and `Resolve` report duplicate digests, run
  the automaton, dispatch producer builds and rank services
- `Plan`, `Receipt`, `Verify` and `Reconcile` freeze a plan, record and compare
  receipts
- `Explore` and `Review` run one loop round and print the review worklist;
  `Mine` runs one miner round over the assembly port; `Eval` evaluates a
  held-out split; `Triage` and `Ignore` triage unclaimed motifs; `Promote`
  promotes admitted candidates; `Corpus` exports recorded Console sessions as
  redacted JSONL
- `Console` is a live Console over the Knowledge store and `--Publish`/`--Run`
  project or start the `ConsoleViewer` container

### Shared-Model Gates 🚧

`Gate` runs every check and returns one named `Outcome` per check; it never
stops at the first failure. `Gate::Fn()` builds the shared-model rows and
appends every `Registry::Derivation_Gates()` row; the CLI adds the shell
decisions and `MaintainBoundary`/`ElementBoundary`. The checks include:

- `Catalogue` and `CatalogueCount` (the `Composite` catalogue has 48 addresses)
- `AssemblyDeclaration`, `AssemblyGraph`, `ConnectiveFold`, `FactoryManifest`,
  `CfgRoundTrip`, `ProviderQualified`, `ReportMessage`, `PulseRing`,
  `ErrorDeclarations`, the round-trip checks, `StoreDigest`, `StoreEmit` and
  `FactoryLocal`
- `CodegenCheck`, `ImplementationStateCheck`, `Services_Parity`,
  `FixtureEnvironment`, `MountainSourceGeneratedCheck`,
  `MountainEffectClaimsCheck`, `TrackModelCheck`, `GenerationRegistryCheck`,
  `GenerationCollisionCheck`, `GenerationSpliceCheck`,
  `GenerationProvenanceCheck`, `TypeScriptValidity`, `DTOParity`,
  `TemplateCheck`, `ProfileMatrixCheck`, `KnowledgeDCEServicesCheck`,
  `KnowledgeDCEProfileCheck`, `KnowledgeDCERouteCheck`,
  `ContributionGraphCheck`, `BuildEnvReadCheck` and `VerificationMatrixCheck`
- Derivation rows: `FeatureMatrixCheck`, `FeatureCoreCheck`, `ConformanceGate`,
  `FeatureConformanceGate`, `ReactorDescriptorsCheck`, `TestBuildContractCheck`,
  `LanguageAssociationsGate`, `AssetTablesGate`, `CommandWireCheck`,
  `DecisionPolicyCheck`, `StateAuthorityCheck`, `BuildIntegralityCheck`,
  `OwnershipMapCheck`, `BuildOrderCheck`, `WorkspaceTopologyCheck`,
  `ValidationHarnessCheck` (the whole `Validate` registry through
  `Validate::Run_Gated`, non-strict) and `PerformanceBudgetCheck` (portable
  relative performance budgets). The catalog/ledger and certificate drift checks
  live in the `derivations` validator, the service graph adapter in the
  `service-graph` validator and the profile presets/icon checks in
  `Template::Profiles::Validate::Validate_Source_Tables`; no duplicate
  derivation gate rows remain.
- Shell decisions: `ShellAllowlist`, `ShellShebang` and `ShellInvocation` over
  the Element and Substrate tree
- Boundary gates: `MaintainBoundary` and `ElementBoundary`

`MountainEffectClaimsCheck` byte-compares [Mountain][Mountain] ⛰️'s committed
`EffectClaims.rs` with a fresh `Rest::Fact::Upstream::EffectClaims::Fn::Fn`
reflection rendered through
`Build::Transaction::Mountain::Fact::EffectClaims::Fn::Fn`; `TrackModelCheck`
compares [Mountain][Mountain] ⛰️'s committed `TrackModel.rs` with a fresh
`Lower::Track::Pipeline::Emit::Fn::Fn` derivation. `Assembly` and `Graph` parse,
validate and digest an assembly or graph file, or [Maintain][Maintain] 💪🏻's own
when `--Path` is absent. `Census` counts Rust files, lines, tests and
panic-prone tokens; `--Out` writes a report and `--By-Crate` reports one line
per crate. `Catalogue` prints every Division/Operation address in the
`Composite` catalogue.

`Maintain Validate` is the separate static validator harness; its
`shared-framework` validator runs the hard rules and the 17 production ratchets
(`lock_unwrap`, `ignored_io_write`, `empty_object_fallback`,
`reqwest_client_new`, `chars_next_unwrap`, `to_string_pretty_fallback`,
`hex_outside_hosted`, `local_record_escape_codec`,
`local_wildcard_backtracking`, `direct_fs_write`, `raw_regex_compile`,
`ambient_clock`, `epoch_conversion`, `default_hasher`, `local_atomic_write`,
`raw_ts_clock` and `raw_ts_timer`) against the removal-only baseline at
`Element/Maintain/Configuration/Validate/Baseline/shared-framework.json`; see
[`../Rust/Validate.md`](../Rust/Validate.md) for the rule table, scan scope,
allowlists and baseline semantics.

---

## Integration Points 🔌

| Connecting Element                                                              | Direction     | Mechanism                     | Description                      |
| ------------------------------------------------------------------------------- | ------------- | ----------------------------- | -------------------------------- |
| [**Mountain**][Mountain] ⛰️                                                     | Build target  | `cargo build`                 | Native host                      |
| [**Air**][Air] 🪁                                                               | Build target  | `cargo build`                 | Background daemon                |
| [**Echo**][Echo] 📣                                                             | Build target  | `cargo build`                 | Task scheduler                   |
| [**Rest**][Rest] ⛱️                                                             | Build target  | `cargo build`                 | Compiler binary                  |
| [**Exchange**][Exchange] 🔁                                                     | Build target  | `cargo build`                 | Element-agnostic export registry |
| [**SideCar**][SideCar] 🚃                                                       | Build target  | `cargo build`                 | Node sidecar helper              |
| **[Wind][Wind] 🍃 / [Sky][Sky] 🌌 / [Cocoon][Cocoon] 🦋 / [Worker][Worker] 🍩** | Build trigger | [Maintain][Maintain] 💪🏻 verbs | Frontend and host builds         |

---

## Configuration ⚙️

| Option        | CLI Flag                   | Description                                                   |
| ------------- | -------------------------- | ------------------------------------------------------------- |
| Build profile | `--Profile`                | Selects a named configuration-driven build profile            |
| Variant       | `--Variant`                | Selects one shell variant at build time                       |
| Flavor        | `--Flavor`                 | Selects icon/build flavor overlays joined by `+`              |
| Dry run       | `--DryRun`                 | Preview changes without writing                               |
| Check         | `--Check`                  | Verify generated output without rewriting                     |
| Scope         | `--Only` / `--Ecosystem`   | Restrict a pass to selected trees, kinds or manifests         |
| Mode          | `--Mode`                   | Selects the update authority when manifests disagree          |
| Path          | `--Path`                   | Input path for file-oriented verbs                            |
| Tree          | `--Tree`                   | Walk a tree or act on every repository                        |
| Config        | `--Config`                 | Build configuration file (default `.vscode/land-config.json`) |
| Output        | `--Out`                    | Write a report or rendered index to this path                 |
| Store         | `--Store`                  | Knowledge store path (default `Target/Knowledge.redb`)        |
| Telemetry     | `--Telemetry`              | Scan built output for forbidden telemetry symbols             |
| Type check    | `--Fast`, `--SkipLibCheck` | Enable tsrs fast mode or skip declaration-file checking       |
| Environment   | `--Env`, `--MergeEnv`      | Add `KEY=VALUE` overrides or merge the shell environment      |
| Verbose       | `--Verbose`                | Print every resolved build value                              |

---

## Telemetry 📡

Telemetry is OTLP-only and opt-in for development.

- `.env.Land.Telemetry` sets `Pipe=http://127.0.0.1:4318`, `Emit=false`,
  `Capture=false`, `Trace=` (empty) and `Record=0`; code fallback defaults are
  `Emit=true`, `Capture=true` and `Trace=all`
- `Record` gates [Mountain][Mountain] ⛰️'s dev-log file sink, not an OTLP
  payload mirror
- `Dev` prints the records captured by the development telemetry ring
- `Test --Telemetry` scans release output for forbidden telemetry symbols
- Span timestamps are Unix-epoch nanoseconds

---

## Related Documentation 📖

- [Architecture](./Architecture.md)
- [README](./README.md)
- [BuildPipeline](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/BuildPipeline.md)
- [Common](https://github.com/CodeEditorLand/Common/tree/Current/Documentation/GitHub/Architecture.md) 🧑🏻‍🏭

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Maintain) |
[Report an Issue](https://github.com/CodeEditorLand/Maintain/issues)

---

## Reference Links 🔗

[Air]: https://GitHub.Com/CodeEditorLand/Air
[Cache]: https://GitHub.Com/CodeEditorLand/Cache
[Cocoon]: https://GitHub.Com/CodeEditorLand/Cocoon
[Common]: https://GitHub.Com/CodeEditorLand/Common
[Echo]: https://GitHub.Com/CodeEditorLand/Echo
[Editor]: https://GitHub.Com/DependencyCodeEditorLand/Editor
[Exchange]: https://GitHub.Com/CodeEditorLand/Exchange
[Grove]: https://GitHub.Com/CodeEditorLand/Grove
[Land]: https://GitHub.Com/CodeEditorLand/Land
[Maintain]: https://GitHub.Com/CodeEditorLand/Maintain
[Mist]: https://GitHub.Com/CodeEditorLand/Mist
[Mountain]: https://GitHub.Com/CodeEditorLand/Mountain
[Rest]: https://GitHub.Com/CodeEditorLand/Rest
[SideCar]: https://GitHub.Com/CodeEditorLand/SideCar
[Sky]: https://GitHub.Com/CodeEditorLand/Sky
[Vine]: https://GitHub.Com/CodeEditorLand/Vine
[Water]: https://GitHub.Com/CodeEditorLand/Water
[Wind]: https://GitHub.Com/CodeEditorLand/Wind
[Worker]: https://GitHub.Com/CodeEditorLand/Worker
