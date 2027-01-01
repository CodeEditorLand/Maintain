# [Maintain][Maintain] 💪🏻 - Maintenance Toolkit for Land

[Maintain][Maintain] 💪🏻 is the Rust CLI and library that maintains the Land
tree. It owns the dependency policy, repository operations, format passes, code
generators, documentation and template rendering, knowledge store, shared-model
gates and configuration-driven builds. Every maintenance act is one PascalCase
verb over one path-addressed source tree.

Refer to [Architecture.md](./Architecture.md) for the layer map and
[DeepDive.md](./DeepDive.md) for module-level details.

---

## Table of Contents 📑

1. [Current shape](#current-shape)
2. [Source map](#source-map)
3. [Boundaries](#boundaries)
4. [Related Documentation](#related-documentation)

---

## Current shape 🧱

- **One Rust CLI and library.** `Configuration/Source/Library.rs` declares
  `LibraryMaintain`; `Configuration/Source/Main.rs` is the
  [`Maintain`][Maintain] 💪🏻 binary. The source tree is atomic: one independent
  definition per file at
  `Configuration/Source/<Context>/<Operation>/<Relation...>/Subject.rs`, with
  `Library.rs` declaring children and re-exporting nothing.
- **One verb enum.** `Configuration/Source/CLI/Verb.rs` declares 64 verbs with
  explicit PascalCase command spellings and flags. `CLI::Root` parses one
  optional verb and `CLI::Run::Contract::Dispatch::Fn` matches the enum
  exhaustively. `--By-Crate` is the one hyphenated long flag.
- **No shell scripts.** [Maintain][Maintain] 💪🏻 ships no `.sh` scripts. Each
  Element keeps its own build/smoke scripts (`prepublishOnly.sh`, and `Run.sh`
  where present), alongside `Element/Common/Source/RestBinary.source`,
  `Element/Vine/Test/Run.sh` and
  `Element/Mountain/Configuration/Source/Environment/Runtime/Terminal/ZSHrc.template`.
- **Policy, repositories and format.** `Policy` and `Update` drive dependency
  updates (`Plan`, `Apply`, `Install`, `Pin`, `Verify`, `Tools`, `Scopes`);
  `Repository` dispatches 24 closed git operations; `Format` runs `Shell`,
  `Rust`, `Prettier`, `Python`, `Markdown` and `Dos2Unix` passes plus
  line-ending and Markdown-table rules.
- **Codegen.** `Codegen` runs the generators declared by
  `Codegen::Engine::Verb::Enum` (`Product`, `Identity`, `Endpoint`, `Sync`,
  `Contract`, `Reconcile`, `Tier`, `DirectoryFence`, `Reverse`, `Services`,
  `Transport`, `DTO`, `Profiles`, `MainThreadProtocol`, `Protocol`, `Surface`,
  `LanguageFeatureSurface`, `SkyBridgeAdapters`, `DiagnosticRegistry`,
  `EnvironmentRegistry`, `URISchemeRegistry`, `TerminalRegistry`,
  `ValueConverters`, `ObjectOwnership`, `PathLayout` and
  `EnvironmentDescriptor`) with `--DryRun` and `--Check`. `Reconcile` compares a
  Plan with an Export and emits nothing; `Profiles` is emitted by
  `Template::Profiles::Project` and gated by `TemplateCheck`; every other verb
  is an operation in `Codegen::Engine::All::Operations::Const`. The pure data
  tables in `Element/Maintain/GeneratorRegistry/Source/Library.rs` are the generator
  registry: 39 generators and 196 outputs owned by [Maintain][Maintain] 💪🏻,
  [Exchange][Exchange] 🔁 and [Common][Common] 🧑🏻‍🏭. A generator-section
  derivation projects its ledger row from the single `Generators()` row, and a
  codegen verb derives its ledger id from that same `Verb` link.
  `Registry::Ledger::Fn()` decodes the same `Registry::Projection::Rows()` that
  `Registry::Projection::Publish` publishes as
  `Target/Knowledge.redb#DerivedGenerationRegistry` rows that
  [Exchange][Exchange] 🔁 reads through `Exchange::Generation::Fn`, which
  returns the typed generation summary in memory with no generated JSON.
- **Build.** `Maintain Build --Profile <name>` builds one named profile (for
  example `debug`, `debug-electron`, `debug-mountain`, `production`, `release`,
  `web-browser`, `bundler-preparation`, `oxc-bundle`, `swc-bundle` and route
  aliases); `Maintain Build --Variant <name>` builds one shell variant.
  `--Flavor` selects overlays (`RustOnly`, `NodeFirst`, `Full`, `Bundled`,
  `Reactor`) joined by `+`; `Reactor` enables the opt-in Reactor/Proactor core
  and selects the `reactor` icon. A real build takes `Target/Build.lock` and the
  shared-cache build lease at `<Hosted::Cache::Shared::Root>/Build.lock`, runs
  the `Maintain Codegen Sync` operation before `Prepare`, compiles [Wind][Wind] 🍃 first, compiles
  [Cocoon][Cocoon] 🦋 when the route spawns the extension host, and starts the
  child build through the environment passthrough verb. Build subcommands are
  `Build`, `ListProfiles`, `ShowProfile`, `ValidateProfile` and `Resolve`.
- **Documentation, template and derivation.** `Documentation` renders or
  verifies rustdoc trees (`Render`, `Verify`); `Template` renders each Element's
  template into its Markdown index; `Derive` projects an upstream module into
  behavioural IR; `Icon` renders the app icon set from the shared `app-icon.svg`
  template or the Reactor `app-icon-reactor.svg` reticle source.
- **Knowledge and gates.** `Knowledge`, `Place`, `Pages`, `Workaround`, `Claim`,
  `Publish`, `Ask`, `Duplicates`, `Tick`, `Dispatch`, `Resolve`, `Plan`,
  `Receipt`, `Verify`, `Reconcile`, `Console`, `Explore`, `Review`, `Mine`,
  `Eval`, `Triage`, `Ignore`, `Promote` and `Corpus` manage the Knowledge store,
  plans, receipts, mined motifs and recorded Console sessions. `Gate` runs the
  shared-model checks; `Assembly`, `Census` and `Catalogue` inspect the tree.
- **Containers and tools.** `TelemetryStack` brings the Jaeger telemetry and Console
  collector compose stacks up or down; `TypeCheck` type-checks TypeScript with
  the tsrs compiler library; `Parse` summarizes one source file; `Eliminate`
  inlines single-use bindings.
- **Assembly and boundary.** `Element/Maintain/MaintainDeclaration/Source/Assembly.rs` declares twelve
  materials, requires `filesystem` and provides `maintenance`. `Boundary.rs` is
  the maintenance-plane boundary gate (`MaintainBoundary`); `Test/Boundary.rs`
  pins it.
- **Telemetry.** OTLP only and opt-in for development. `.env.Land.Telemetry`
  sets `Pipe=http://127.0.0.1:4318`, `Emit=false`, `Capture=false`, `Trace=`
  (empty) and `Record=0`; code fallback defaults are `Emit=true`, `Capture=true`
  and `Trace=all`. `Record` gates [Mountain][Mountain] ⛰️'s dev-log file sink,
  not an OTLP payload mirror. `Dev` prints the development telemetry ring, and
  `Test --Telemetry` scans release output for forbidden telemetry symbols.

## Source map 🗺️

| Path                                                                      | Role                                                                                                                                  |
| ------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Library.rs`                                         | Crate root; declares children and re-exports nothing                                                                                  |
| `Configuration/Source/Main.rs`                                            | Binary entry; hands arguments to the CLI dispatcher                                                                                   |
| `Configuration/Source/CLI/Verb.rs`                                        | Closed 64-verb enum with explicit spellings                                                                                           |
| `Configuration/Source/CLI/Root.rs`                                        | `clap` root parser named [`Maintain`][Maintain] 💪🏻                                                                                    |
| `Configuration/Source/CLI/Run/Contract/Dispatch.rs`                       | Exhaustive verb dispatch                                                                                                              |
| `Configuration/Source/CLI/Run.rs`                                         | Run categories and `Fn` re-export                                                                                                     |
| `Configuration/Source/Policy.rs`                                          | Resolved policy                                                                                                                       |
| `Configuration/Source/Update.rs`                                          | Dependency update planning and applying                                                                                               |
| `Element/Maintain/Repository/Source/`                                     | Closed git operation set, remote access, upkeep and integration in the `Repository` leaf crate                                        |
| `Element/Maintain/Format/Source/`                                         | Format passes, line endings and Markdown tables in the `Format` leaf crate                                                            |
| `Element/Maintain/GeneratorRegistry/Source/`                              | Pure generation-registry data tables (owners, findings, overlaps, splice-allow, generators, derivations, artifacts, inputs, CLI verbs) in the `GeneratorRegistry` leaf crate |
| `Element/Maintain/Dependency/Source/`                                     | Dependency-pin, drift and toolchain leaf crate: Cargo/extension/gitlink/upstream pin manifest, read-only projections, drift, provenance, package managers, toolchains and the `dependency-pins` check |
| `Element/Maintain/ServiceGraph/Source/`                                   | Static service-graph derivation leaf crate over workbench DI, Sky/Wind service bag and Mountain Tauri managed state: parsing, graph construction, profile reachability, validation and reporting |
| `Element/Maintain/StateAuthority/Source/`, `Element/Maintain/DecisionPolicy/Source/` | State-authority matrix and decision-policy derivations in their leaf crates                                                          |
| `Element/Maintain/Serve/Source/`, `Element/Maintain/Watch/Source/`        | Static HTTP host and incremental watch loop in their leaf crates                                                                      |
| `Element/Maintain/Fixture/Source/`, `Element/Maintain/Manifest/Source/`   | Store fixture environment and manifest model in their leaf crates                                                                     |
| `Element/Maintain/Mine/Source/`, `Element/Maintain/Plan/Source/`, `Element/Maintain/Receipt/Source/`, `Element/Maintain/Reconcile/Source/`, `Element/Maintain/Resolve/Source/`, `Element/Maintain/Verify/Source/`, `Element/Maintain/Viewer/Source/` | Miner round, plan/receipt/reconcile/resolve/verify and ConsoleViewer in their leaf crates |
| `Element/Maintain/Transfer/Source/`                                       | Tree copy and repository moves in the `Transfer` leaf crate                                                                           |
| `Element/Maintain/ValidateModel/Source/`                                  | Shared validator model (report/severity, options, read-only repository helpers, parser extractors) in the `ValidateModel` leaf crate   |
| `Element/Maintain/Facts/Source/`                                          | Maintain facts adapters over `Generator::Facts` (`Check`, `Ensure`, `Rest`, `Read_Only`, optional Reactor `Prelude`/`Proactor`) in the `Facts` leaf crate |
| `Element/Maintain/ToolsCore/Source/`                                      | Pure maintenance utilities (`BuildConfig`, `CoverageMatrix`, `NLS`, `PruneIncremental`, `TauriConfig`, `TauriGlobalAPI`, `TauriScripts`) in the `ToolsCore` leaf crate; Maintain `Tools` keeps dispatch/TauriSurface/TauriPatchBoundary/Derive |
| `Element/Maintain/ConfigurationCore/Source/`                              | Pure `land-config.json` schema sections (`Binary`, `CLI`, `Environment`, `Feature`, `Output::Format`, `Parse`, `Template`) in the `ConfigurationCore` leaf crate; Maintain `Configuration` keeps `Struct` root + `Build`/`Load`/`Profile`/`Workbench` |
| `Element/Maintain/PerformanceCore/Source/`                                 | Pure performance benchmark vocabulary (`Catalog`, `Contract`, `Evaluate`, `Model`, `Store`) in the `PerformanceCore` leaf crate; Maintain `Performance` keeps `Command`, `Gate`, `Metrics`, `Trace` |
| `Configuration/Source/Test.rs`                                            | Cargo test/check wrapper and telemetry scan                                                                                           |
| `Configuration/Source/Codegen.rs`, `Element/Maintain/Codegen*/Source/`    | Codegen dispatch (`Engine`); generators, contract and DTO derivation in the split `Codegen*` leaf crates                             |
| `Configuration/Source/Template.rs`, `Element/Maintain/TemplateCore/Source/` | Template rendering; pure primitives (`Stage`, `CargoConfig`, `TsconfigCheck`, `NPMrc`, `Index`, `Render`, `Model`) live in `TemplateCore`; Maintain keeps `Docs`, `Profiles`, `Registry`, `Run` |
| `Element/Maintain/PerformanceDocumentation/Source/`                       | Process-local documentation cache reuse counters in the `PerformanceDocumentation` leaf crate                                             |
| `Element/Maintain/Manual/Source/`                                         | Generated build manual (catalog, authored Text templates, Topcoat pages, JSON index, icon publication, write/check) in the `Manual` leaf crate |
| `Configuration/Source/Documentation.rs`, `Element/Maintain/DocumentationCore/Source/` | Rustdoc render and verify; pure documentation primitives (`Active`, `Header`, `Policy`, `Scope`, `Tree`, `Verb`) in `DocumentationCore`; Maintain keeps `Publish`, `Render`, `Run`, `Verify` |
| `Element/Maintain/Derive*/Source/`                                        | Behavioural IR derivation (the `Implementation` ledger in the `Implementation` leaf crate; base `Derive` and split `Derive*` leaf crates) |
| `Configuration/Source/Script.rs`, `Element/Maintain/Release/Source/`      | Environment scripts; version planning in the `Release` leaf crate                                                                     |
| `Configuration/Source/Build.rs`, `Configuration/Source/Run.rs`            | Configuration-driven build and dev run                                                                                                |
| `Element/Maintain/RunFallback/Source/`, `Element/Maintain/RunVariable/Source/`, `Element/Maintain/RunArgument/Source/`, `Element/Maintain/RunSwitch/Source/` | Pure run fallback literals, environment variable names, clap run switches parser and environment switches in their leaf crates; Maintain `Run` keeps lifecycle orchestration |
| `Element/Maintain/BuildVariable/Source/` | Pure build environment-variable names (`Build`, `Flavour`, `Identity`, `Node`) in the `BuildVariable` leaf crate; Maintain `Build` keeps argument parsing and build execution |
| `Element/Maintain/BuildFallback/Source/` | Pure build fallback literals (`Const`, `Name`, `Prefix`) in the `BuildFallback` leaf crate; Maintain `Build` keeps argument parsing and build execution |
| `Element/Maintain/BuildTarget/Source/` | Pure build target platform tables and host triple detection (`Architecture`, `Current`, `Detect`, `Node`, `Supported`) in the `BuildTarget` leaf crate; Maintain `Build` keeps argument parsing and build execution |
| `Element/Maintain/BuildEnvironment/Source/` | Pure bundle environment (`Cocoon`, `Plist` and the `LandDisable`, `LandInspect`, `LandRecord`, `LandTrace` switch variable names) in the `BuildEnvironment` leaf crate; Maintain `Build` keeps argument parsing and build execution |
| `Element/Maintain/RunError/Source/` | Pure development-run error `Enum` and `Result::Type` in the `RunError` leaf crate; Maintain `Run` keeps lifecycle orchestration |
| `Element/Maintain/RunRender/Source/` | Pure run environment display rendering (`Format::Fn`) in the `RunRender` leaf crate; Maintain `Run` keeps lifecycle orchestration |
| `Element/Maintain/RunWorkbench/Source/` | Pure run enabled-workbench selection (`Fn`, `Names`) in the `RunWorkbench` leaf crate; Maintain `Run` keeps lifecycle orchestration |
| `Element/Maintain/RunMerge/Source/` | Pure run environment filter and validator (`Filter`, `Validate`) in the `RunMerge` leaf crate; Maintain `Run` keeps lifecycle orchestration |
| `Element/Maintain/RunProfileModel/Source/` | Pure run-profile model (`Entry`, `Config`, `Settings`) in the `RunProfileModel` leaf crate; Maintain `Run` keeps lifecycle orchestration |
| `Element/Maintain/RunResolve/Source/` | Pure run environment four-layer merge (`ApplyTemplateDefaults`, `MergeShellEnvironment`, `ShellVariables`) in the `RunResolve` leaf crate; Maintain `Run` keeps lifecycle orchestration |
| `Element/Maintain/RunLog/Source/` | Pure run status-line writers (`Line`, `Status`) in the `RunLog` leaf crate; Maintain `Run` keeps lifecycle orchestration |
| `Element/Maintain/RunWatcher/Source/` | Pure run hot-reload polling watcher (`Changed`, `Handle`, `Period`, `Skip`, `Snapshot`, `Stamp`) in the `RunWatcher` leaf crate; Maintain `Run` keeps lifecycle orchestration |
| `Element/Maintain/RunConfig/Source/` | Pure resolved run configuration (`New`, `IsDebug`, `Selected`) in the `RunConfig` leaf crate; Maintain `Run` keeps lifecycle orchestration |
| `Element/Maintain/RunProfile/Source/` | Pure run-profile resolution (`Apply`, `Resolve`) in the `RunProfile` leaf crate; Maintain `Run` keeps lifecycle orchestration |
| `Element/Maintain/BuildManifest/Source/` | Pure build manifest `[package]` version reader (`Struct`, `Version`, `Meta`) in the `BuildManifest` leaf crate; Maintain `Build` keeps argument parsing and build execution |
| `Element/Maintain/BuildError/Source/` | Pure build error `Enum` (`thiserror`) in the `BuildError` leaf crate; Maintain `Build` keeps argument parsing and build execution |
| `Element/Maintain/BuildArgument/Source/` | Environment-driven build switches clap parser (`Struct`) in the `BuildArgument` leaf crate; Maintain `Build` keeps argument parsing and build execution |
| `Element/Maintain/TelemetryStack/Source/`, `Element/Maintain/Icon/Source/` | Telemetry compose stacks in the `TelemetryStack` leaf crate (renamed from `Container`); icon sets in the `Icon` leaf crate             |
| `Configuration/Source/Knowledge.rs`, `Element/Maintain/KnowledgeCore/Source/`, `Element/Maintain/Knowledge/Source/` | Maintain `Knowledge` keeps the Build-backed `Pages`/`Placement` adapters; pure records and operations (`Ask`, `Claim`, `Dispatch`, `Duplicate`, `Ingest`, `Publish`, `Reconcile`, `Round`, `Workaround`) live in `KnowledgeCore`; database, reader and records live in the `Knowledge` leaf crate |
| `Element/Maintain/LanguageAssociations/Source/` | Pure language-association tables, normalization and canonical fact inputs (`Model`, `Compute`, `Facts`) in the `LanguageAssociations` leaf crate; Maintain keeps `Derive`, `Gate`, `Render`, `Tests` adapters |
| `Element/Maintain/AssetTables/Source/` | Pure static-asset MIME and shipped-theme tables, projection and canonical inputs (`Model`, `Compute`, `Facts`) in the `AssetTables` leaf crate; Maintain keeps `Derive`, `Gate`, `Render`, `Tests` adapters |
| `Element/Maintain/ContributionGraph/Source/` | Pure contribution-graph model and canonical inputs (`Model`, `Facts`) in the `ContributionGraph` leaf crate; Maintain keeps `Compute`, `DCE`, `Derive`, `Gate`, `Generated`, `Liveness`, `Render`, `Tests` adapters |
| `Element/Maintain/VerificationMatrix/Source/` | Pure verification-matrix schema, authored rows, projection and rendering (`Model`, `Registry`, `Evaluate`, `Render`) in the `VerificationMatrix` leaf crate; Maintain keeps the tree-checking `Gate` and `Tests` adapters. Rows include the Container/Carrier/Ontology contracts (`contract.container-row-algebra`, `contract.container-measurement`, `contract.container-placeholder`, `contract.container-ownership`, `contract.container-catalog`, `contract.ontology-classification`) and the converted Surface/TypeShape/Closure behavior anchors |
| `Element/Maintain/FeatureMatrix/Source/` | Pure feature-matrix view contract, Cargo manifest reader and knowledge fact reader (`Contract`, `Cargo`, `Facts`) in the `FeatureMatrix` leaf crate; Maintain keeps `Derive`, `Matrix`, `Validate` adapters |
| `Element/Maintain/WorkspaceTopology/Source/` | Pure workspace-topology leaf crate: authored topology (`Owner`), collection (`Collect`), schema and model (`Contract`, `Model`), manifest splice (`Splice`), rendering and emission (`Render`, `Emit`), drift gate (`Check`) and derivation adapter (`Domain`) |
| `Configuration/Source/Console.rs`, `Configuration/Source/Code.rs`         | Live Console and typed code mode                                                                                                      |
| `Configuration/Source/Gate.rs`                                            | Shared-model gates                                                                                                                    |
| `Element/Maintain/MaintainDeclaration/Source/`                            | Maintain Element declarations (`Adapter`, `Assembly`, `Uses`) in the `MaintainDeclaration` leaf crate; twelve-material Element assembly |
| `Element/Maintain/Census/Source/`                                         | Rust tree counts (`Fn`, `By_Crate`) in the `Census` leaf crate                                                                        |
| `Element/Maintain/Boundary/Source/`                                       | Maintenance-plane boundary gate in the `Boundary` leaf crate                                                                          |
| `Element/Maintain/BuildTarget/Source/Supported.rs`                 | Four supported release platforms                                                                                                      |
| `Element/Maintain/BuildTarget/Source/Current.rs`                   | Compile-time host platform                                                                                                            |
| `Configuration/Source/Build/Transaction/Lock.rs`                          | `Target/Build.lock` advisory build lock + shared-cache build lease                                                                    |
| `Configuration/Source/CLI/Build/Argument.rs`                              | Build argument set                                                                                                                    |
| `Configuration/Source/Build/Resolution/Variant.rs`                        | Shell variant and flavor resolution                                                                                                   |
| `Configuration/Source/Registry.rs`                                        | Typed codegen verb, derivation gate and validator registry                                                                            |
| `Target/Knowledge.redb#DerivedImplementationState`                        | Typed implementation-state rows (`Maintain.Derive.Implementation`)                                                                    |
| `Source/Template.rs`                                                      | Element template source                                                                                                               |
| `Test/Assembly.rs`, `Test/Boundary.rs`                                    | Assembly and boundary tests                                                                                                           |

## Boundaries 🛡️

- [Maintain][Maintain] 💪🏻 is the maintenance/control plane, not a product
  Element, a Research/Driver agent, a Probe, a Parity agent or a Water/Route
  owner. It acts on product repositories, manifests and maintenance outputs.
- `Boundary::Check::Fn` (reported as the `MaintainBoundary` gate)
  refuses forbidden research, driver and [Water][Water] 💧 artifacts
  (`Keys.json`, `Keys.rs`, `Research/`, `Classification.json`,
  `RouteState.json`, `Coverage.json`, `Parity.json`, `Replay.json`,
  `Unobservable.json`, `Water Emit`) and forbidden crates ([`Water`][Water] 💧,
  `Schema`, `Policy`, `Extension`, `Harness`, `Oracle`, `Shock`, `Coverage`,
  `Parity`, `Reverse`, `Flow`, `Addon`, `Script`, `Compile`, `Keys`, `Research`,
  `Driver`). `Test/Boundary.rs` pins it.
- [Maintain][Maintain] 💪🏻 never reads `Research/Keys` or Water/Route ledgers to
  decide a maintenance act; the gate is a static boundary check over
  [Maintain][Maintain] 💪🏻 itself and every workspace Element (root `Cargo.toml`
  `[workspace] exclude` research assets skipped).
- [Rest][Rest] ⛱️ owns the compiled VS Code tree consumed by [Cocoon][Cocoon] 🦋
  and [Sky][Sky] 🌌. There is no separate compiled-tree Element, and
  [Maintain][Maintain] 💪🏻 does not invoke a shell script for that step.
- The [Vine][Vine] 🌿 gRPC contract between [Mountain][Mountain] ⛰️ and
  [Cocoon][Cocoon] 🦋 is loopback-only, token-authenticated and optionally
  TLS-wrapped.
- Telemetry is OTLP-only and dev-opt-in; `Record` gates
  [Mountain][Mountain] ⛰️'s dev-log file sink, not an OTLP payload mirror. Span
  timestamps are Unix-epoch nanoseconds.
- Builds are single-Variant through `Maintain Build --Variant <name>` or a named
  `--Profile <name>`; the two forms are distinct entry points.

## Related Documentation 📚

- [Architecture.md](./Architecture.md) - verb surface, build/codegen and gates
- [DeepDive.md](./DeepDive.md) - module contracts, build variants and generation
  registry
- [BuildPipeline](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/BuildPipeline.md)
- [Common](https://github.com/CodeEditorLand/Common/tree/Current/Documentation/GitHub/Architecture.md) 🧑🏻‍🏭

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Maintain) |
[Report an Issue](https://github.com/CodeEditorLand/Maintain/issues)

---

## Reference Links 🔗

[Air]: https://github.com/CodeEditorLand/Air
[Cache]: https://github.com/CodeEditorLand/Cache
[Cocoon]: https://github.com/CodeEditorLand/Cocoon
[Common]: https://github.com/CodeEditorLand/Common
[Echo]: https://github.com/CodeEditorLand/Echo
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]: https://github.com/CodeEditorLand/Exchange
[Grove]: https://github.com/CodeEditorLand/Grove
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]: https://github.com/CodeEditorLand/Maintain
[Mist]: https://github.com/CodeEditorLand/Mist
[Mountain]: https://github.com/CodeEditorLand/Mountain
[Rest]: https://github.com/CodeEditorLand/Rest
[SideCar]: https://github.com/CodeEditorLand/SideCar
[Sky]: https://github.com/CodeEditorLand/Sky
[Vine]: https://github.com/CodeEditorLand/Vine
[Water]: https://github.com/CodeEditorLand/Water
[Wind]: https://github.com/CodeEditorLand/Wind
[Worker]: https://github.com/CodeEditorLand/Worker
