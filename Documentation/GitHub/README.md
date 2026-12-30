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
  `Codegen::Sync` before `Prepare`, compiles [Wind][Wind] 🍃 first, compiles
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
- **Containers and tools.** `Container` brings the Jaeger telemetry and Console
  collector compose stacks up or down; `TypeCheck` type-checks TypeScript with
  the tsrs compiler library; `Parse` summarizes one source file; `Eliminate`
  inlines single-use bindings.
- **Assembly and boundary.** `Configuration/Source/Assembly.rs` declares twelve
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
| `Configuration/Source/Test.rs`                                            | Cargo test/check wrapper and telemetry scan                                                                                           |
| `Configuration/Source/Codegen.rs`, `Element/Maintain/Codegen*/Source/`    | Codegen dispatch (`Engine`); generators, contract and DTO derivation in the split `Codegen*` leaf crates                             |
| `Configuration/Source/Template.rs`                                        | Template rendering                                                                                                                    |
| `Configuration/Source/Documentation.rs`                                   | Rustdoc render and verify                                                                                                             |
| `Element/Maintain/Derive*/Source/`                                        | Behavioural IR derivation (the `Implementation` ledger in the `Implementation` leaf crate; base `Derive` and split `Derive*` leaf crates) |
| `Configuration/Source/Script.rs`, `Element/Maintain/Release/Source/`      | Environment scripts; version planning in the `Release` leaf crate                                                                     |
| `Configuration/Source/Build.rs`, `Configuration/Source/Run.rs`            | Configuration-driven build and dev run                                                                                                |
| `Element/Maintain/Container/Source/`, `Element/Maintain/Icon/Source/`     | Compose stacks in the `Container` leaf crate; icon sets in the `Icon` leaf crate                                                      |
| `Configuration/Source/Knowledge.rs`, `Element/Maintain/Knowledge/Source/` | Knowledge store verbs; database, reader and records in the `Knowledge` leaf crate                                                     |
| `Configuration/Source/Console.rs`, `Configuration/Source/Code.rs`         | Live Console and typed code mode                                                                                                      |
| `Configuration/Source/Gate.rs`                                            | Shared-model gates                                                                                                                    |
| `Configuration/Source/Assembly.rs`                                        | Twelve-material Element assembly                                                                                                      |
| `Configuration/Source/Census.rs`                                          | Rust tree counts                                                                                                                      |
| `Element/Maintain/Boundary/Source/`                                       | Maintenance-plane boundary gate in the `Boundary` leaf crate                                                                          |
| `Configuration/Source/Build/Contract/Target/Supported.rs`                 | Four supported release platforms                                                                                                      |
| `Configuration/Source/Build/Contract/Target/Current.rs`                   | Compile-time host platform                                                                                                            |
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
