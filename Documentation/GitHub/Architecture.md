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

# [**Maintain**][Maintain] 💪🏻 Architecture

[`Maintain`][Maintain] 💪🏻 is the `Rust` CLI and library that maintains the
[`Land`][Land] 🏞️ tree. It is driven by one exhaustive verb enum, not by shell
scripts.

- `Configuration/Source/CLI/Verb.rs` declares 64 verbs with explicit command
  spellings and PascalCase flags.
- `CLI::Run::Contract::Dispatch::Fn` matches the enum exhaustively; no verb is
  invented at the call site.
- Every definition lives in one atomic file addressed
  `Configuration/Source/<Context>/<Operation>/<Relation...>/Subject.rs`.
- [Maintain][Maintain] 💪🏻 has no `.sh` scripts. Each Element keeps its own
  build/smoke scripts (`prepublishOnly.sh`, and `Run.sh` where present),
  alongside `Element/Common/Source/RestBinary.source`,
  `Element/Vine/Test/Run.sh` and
  `Element/Mountain/Configuration/Source/Environment/Runtime/Terminal/ZSHrc.template`.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Architecture](#architecture)
3. [Verb Surface](#verb-surface)
4. [Build and Codegen](#build-and-codegen)
5. [Integration Points](#integration-points)
6. [Platform Support](#platform-support)
7. [Security](#security)
8. [Telemetry](#telemetry)
9. [Related Documentation](#related-documentation)

---

## Overview 📋

| Component                                                  | Description                                                                                                                                                                                                                                                                                                                                                                                                           | Implementation                                                                                                                                                                                                       |
| ---------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `CLI`                                                      | Verb dispatcher                                                                                                                                                                                                                                                                                                                                                                                                       | `Configuration/Source/CLI/Verb.rs`, `Configuration/Source/CLI/Root.rs`, `Configuration/Source/CLI/Run.rs`                                                                                                            |
| `Policy` / `Update`                                        | Resolved policy and dependency updates                                                                                                                                                                                                                                                                                                                                                                                | `Configuration/Source/Policy.rs`, `Configuration/Source/Update.rs`                                                                                                                                                   |
| `Repository`                                               | Closed git operations over the whole tree                                                                                                                                                                                                                                                                                                                                                                             | `Element/Maintain/Repository/Source/`                                                                                                                                                                                |
| `Format`                                                   | Shell, Rust, Prettier, Python, Markdown and Dos2Unix passes; line endings and Markdown tables                                                                                                                                                                                                                                                                                                                         | `Element/Maintain/Format/Source/`                                                                                                                                                                                    |
| `GeneratorRegistry`                                        | Pure generation-registry data tables: owners, findings, overlaps, splice-allow, generators, derivations, extra artifacts, input declarations and CLI verbs                                                                                                                                                                                                                                                             | `Element/Maintain/GeneratorRegistry/Source/`                                                                                                                                                                         |
| `Dependency`                                               | Dependency-pin, drift and toolchain leaf crate: manifest pins, projections, drift, provenance, package managers and toolchains | `Element/Maintain/Dependency/Source/` |
| `ServiceGraph`                                             | Static service-graph derivation over workbench DI, Sky/Wind service bag and Mountain Tauri state: parsing, graphs, validation, reporting | `Element/Maintain/ServiceGraph/Source/` |
| `Transfer` / `Test`                                        | Copy trees or move repositories; cargo test/check wrapper and built-output telemetry scan                                                                                                                                                                                                                                                                                                                             | `Element/Maintain/Transfer/Source/`, `Configuration/Source/Test.rs`                                                                                                                                                   |
| `Codegen`                                                  | Generators declared by `Codegen::Engine::Verb::Enum` (Product, Identity, Endpoint, Sync, Contract, Reconcile, Tier, DirectoryFence, Reverse, Services, Transport, DTO, Profiles, MainThreadProtocol, Protocol, Surface, LanguageFeatureSurface, SkyBridgeAdapters, DiagnosticRegistry, EnvironmentRegistry, URISchemeRegistry, TerminalRegistry, ValueConverters, ObjectOwnership, PathLayout, EnvironmentDescriptor) | `Configuration/Source/Codegen.rs` (dispatch) and `Element/Maintain/Codegen*/Source/` (split Codegen* leaf crates)                                                                                                                     |
| `Template` / `Documentation` / `Derive`                    | Render templates, build/verify rustdoc, project behavioural IR                                                                                                                                                                                                                                                                                                                                                        | `Configuration/Source/Template.rs`, `Configuration/Source/Documentation.rs`, `Element/Maintain/Derive*/Source/` (base `Derive` and split `Derive*` leaf crates; `Implementation` ledger in the `Implementation` leaf crate)                   |
| `Build` / `Run`                                            | Configuration-driven builds (`--Profile`, `--Variant`) and development runs                                                                                                                                                                                                                                                                                                                                           | `Configuration/Source/Build.rs`, `Configuration/Source/Run.rs`                                                                                                                                                       |
| `Container` / `Icon`                                       | Development container stacks and app icon sets                                                                                                                                                                                                                                                                                                                                                                        | `Element/Maintain/Container/Source/`, `Element/Maintain/Icon/Source/`                                                                                                                                                 |
| `Knowledge` / `Plan` / `Receipt` / `Reconcile` / `Console` | Knowledge store, plans, receipts, reconciliation, live Console                                                                                                                                                                                                                                                                                                                                                        | `Configuration/Source/Knowledge.rs`, `Element/Maintain/Knowledge/Source/`, `Element/Maintain/Plan/Source/`, `Element/Maintain/Receipt/Source/`, `Element/Maintain/Reconcile/Source/`, `Configuration/Source/Console.rs` |
| `Gate` / `Assembly` / `Census` / `Catalogue`               | Shared-model gates, assembly checks, tree counts and catalogue addresses                                                                                                                                                                                                                                                                                                                                              | `Configuration/Source/Gate.rs`, `Configuration/Source/Assembly.rs`, `Configuration/Source/Census.rs`                                                                                                                 |
| `Boundary`                                                 | Maintenance-plane boundary gate (`MaintainBoundary`) in the `Boundary` leaf crate                                                                                                                                                                                                                                                                                                                                                                  | `Element/Maintain/Boundary/Source/`                                                                                                                                                                                  |
| `ValidateModel`                                            | Shared validator report/options/repository/parser model in the `ValidateModel` leaf crate                                                                                                                                                                                                                                                                                           | `Element/Maintain/ValidateModel/Source/`                                                                                                                                                                             |

---

## Architecture 🏗️

```mermaid
graph TB
    subgraph Maintain["Maintain CLI"]
        ROOT["CLI::Root<br/>clap parser"]
        VERB["CLI::Verb::Enum<br/>64 verbs"]
        DISPATCH["CLI::Run::Contract::Dispatch::Fn<br/>exhaustive match"]
        WORKSPACE["Workspace<br/>Policy · Scopes · Dev · Debug · List · Integration"]
        OPS["Operations<br/>Repository · Update · Format · Transfer · Test · Script · Release"]
        GEN["Generate<br/>Codegen · Documentation · Template · Derive · Icon · TypeCheck · Parse · Eliminate"]
        INSPECT["Inspect<br/>Graph · Assembly · Manifest · Cell · Provider · Material · Declare · Activation · ReceiptFile · Invocation · Gate · Census · Catalogue"]
        KNOW["Knowledge and planning<br/>Knowledge · Place · Pages · Workaround · Claim · Publish · Ask · Duplicates · Tick · Dispatch · Resolve · Plan · Receipt · Verify · Reconcile · Console · Explore · Review · Mine · Eval · Triage · Ignore · Promote · Corpus"]
        BUILD["Build and run<br/>Build · Run · Infer · Substitute · Container"]
    end

    ROOT --> VERB
    VERB --> DISPATCH
    DISPATCH --> WORKSPACE
    DISPATCH --> OPS
    DISPATCH --> GEN
    DISPATCH --> INSPECT
    DISPATCH --> KNOW
    DISPATCH --> BUILD
```

[Maintain][Maintain] 💪🏻's definitions are atomic: one file per subject under
`Configuration/Source/<Context>/<Operation>/<Relation...>/Subject.rs`, with
`Library.rs` holding declarations only. The export names the kind (`Fn`,
`Struct`, `Enum`, `Const`, `Trait`, `Type`) and the `//!` doc states the
contract, what it refuses and why it exists.

---

## Verb Surface 📟

Every command, long flag and value-enum spelling is PascalCase. `--By-Crate` is
the one hyphenated long flag. `CLI::Root` parses one optional verb;
`CLI::Run::Contract::Dispatch::Fn` (re-exported as `CLI::Run::Fn`) matches the
enum exhaustively and hands each arm to its handler.

| Group                           | Verbs                                                                                                                                                                                                                                                  |
| ------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Workspace and planning          | `Policy`, `Scopes`, `Dev`, `Debug`, `List`, `Integration`                                                                                                                                                                                              |
| Repository, update and format   | `Repository`, `Update`, `Format`, `Transfer`, `Test`                                                                                                                                                                                                   |
| Generate                        | `Codegen`, `Documentation`, `Template`, `Derive`, `Icon`, `TypeCheck`, `Parse`, `Eliminate`                                                                                                                                                            |
| Inspect and gates               | `Graph`, `Assembly`, `Manifest`, `Cell`, `Provider`, `Material`, `Declare`, `Activation`, `ReceiptFile`, `Invocation`, `Gate`, `Census`, `Catalogue`                                                                                                   |
| Knowledge, planning and Console | `Knowledge`, `Place`, `Pages`, `Workaround`, `Claim`, `Publish`, `Ask`, `Duplicates`, `Tick`, `Dispatch`, `Resolve`, `Plan`, `Receipt`, `Verify`, `Reconcile`, `Console`, `Explore`, `Review`, `Mine`, `Eval`, `Triage`, `Ignore`, `Promote`, `Corpus` |
| Build and run                   | `Build`, `Run`, `Infer`, `Substitute`, `Container`                                                                                                                                                                                                     |
| Script and release              | `Script`, `Release`                                                                                                                                                                                                                                    |
| Environment passthrough         | Passes every word after `--` to the environment-driven build command                                                                                                                                                                                   |

- **Policy and update** - `Policy` prints the compiled defaults; `Scopes` lists
  the manifests in scope; `Update` plans, applies or inspects dependency updates
  with `--DryRun`, `--Mode`, `--Ecosystem`, `--Dangerous` and `--Install`, over
  the closed operations `Plan`, `Apply`, `Install`, `Pin`, `Verify`, `Tools` and
  `Scopes`.
- **Repository** - `Repository` dispatches one closed operation: `Status`,
  `Hooks`, `Init`, `Modules`, `License`, `Reset`, `Identity`, `Setting`,
  `Merge`, `Rebase`, `Pin`, `Default`, `Rename`, `Sync`, `Configure`,
  `Transport`, `Origin`, `Advance`, `Branch`, `Absorb`, `Garbage`,
  `CommitGraph`, `PruneRemote` and `Save`.
- **Format** - runs `Kind`: `Shell`, `Rust`, `Prettier`, `Python`, `Markdown`
  and `Dos2Unix`, plus line-ending and Markdown-table handling; `--Only` selects
  passes and `--DryRun` reports counts.
- **Transfer and test** - `Transfer` copies a tree or moves repositories with
  `--DryRun` and `--Apply`; `Test` runs `carnage test` when `carnage` is on
  `PATH` and `cargo test` otherwise (or `--Check` for `carnage check` /
  `cargo check`), scans built output for telemetry with `--Telemetry`, and
  accepts `--Target` and `--DryRun`.
- **Script and release** - `Script` runs one of eight environment or release
  operations (`Profile`, `Environment`, `Marker`, `Clean`, `Capture`, `Sign`,
  `Notarize`, `Updater`) and the `Profile` action surface (`List`, `Show`,
  `Validate`, `Workbenches`, `Features`); `Release` plans or writes a version
  and its notes from a `--From`/`--To` range.
- **Knowledge and planning** - `Knowledge` fills the store from facts; `Place`,
  `Pages`, `Workaround`, `Claim`, `Publish`, `Ask`, `Duplicates`, `Tick`,
  `Dispatch`, `Resolve`, `Plan`, `Receipt`, `Verify`, `Reconcile`, `Console`,
  `Explore`, `Review`, `Mine`, `Eval`, `Triage`, `Ignore`, `Promote` and
  `Corpus` manage placements, artefacts, plans, receipts, mined motifs and
  recorded Console sessions.
- **Build and run** - `Build` runs the configuration-driven build with
  `--Profile <name>` or one shell variant with `--Variant <name>`; `Run` starts
  the development server and resolves profiles; `Infer` and `Substitute` run the
  inference and substitution procedures; `Container` brings the Jaeger and
  Console compose stacks up or down.
- **Inspect and gates** - `Graph`, `Assembly`, `Manifest`, `Cell`, `Provider`,
  `Material`, `Declare`, `Activation`, `ReceiptFile` and `Invocation` parse,
  validate and digest their records; `Gate` runs shared-model checks; `Census`
  counts the Rust tree; `Catalogue` prints the `Composite` Division/Operation
  addresses.

---

## Build and Codegen 🏗️

### Build and Variants 🚀

`Build` is configuration-driven and has two ways to name what it builds:

| Form                              | Meaning                                                                                                                                                                                                                                                                                                                                                                  |
| --------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `Maintain Build --Profile <name>` | Build one named profile. Named profiles include `debug`, `debug-electron`, `debug-mountain`, `production`, `release`, `web-browser`, `bundler-preparation`, `oxc-bundle` and `swc-bundle`, plus route and alias profiles such as `release-server`, `release-sidecar`, `release-minimal`, `debug-grove`, `production-grove`, `debug-grove-web` and `production-grove-web` |
| `Maintain Build --Variant <name>` | Build one shell variant. `--Variant` accepts the ten shell names (`Browser`, `BrowserProxy`, `Electron`, [`Mountain`][Mountain] ⛰️, `Node`, `Bundled/Browser`, `Bundled/Electron`, `Bundled/Sessions`, `Bundled/Workbench`, `Mountain/WebviewHost`); `--Flavor` overlays `RustOnly`, `NodeFirst`, `Full`, `Bundled` and `Reactor` joined by `+`                          |

- `--Variant` resolves the shell page, workbench entry, workbench flags,
  `.env.Land.*` flavor overlays, tier table and flavor digest before the build
  starts; mutually exclusive overlays are refused
- The default profile for a shell variant is `debug` for `Browser`,
  `BrowserProxy` and `Node`, `debug-electron` for `Electron`, and
  `debug-mountain` otherwise
- `Build` subcommands are `Build`, `ListProfiles`, `ShowProfile`,
  `ValidateProfile`, `Resolve` and `Plan`; `Build`, `ShowProfile`, `Resolve` and
  `Plan` resolve through `Build::Resolution::Plan` (`land.build-plan/1`)
- `--Config` selects the configuration file (default
  `.vscode/land-config.json`); `--Workbench`, `--NodeVersion`, `--Environment`,
  `--Dependency` and repeatable `--Env KEY=VALUE` override the resolved profile;
  `--Verbose` prints every resolved value and `--MergeEnv` controls merging the
  shell environment
- A real build takes the per-tree advisory lock at `Target/Build.lock` and the
  shared-cache build lease at `<Hosted::Cache::Shared::Root>/Build.lock`; a
  second live build in any worktree of the checkout is refused with the owner
  pid, and a stale lock is recovered when the OS releases it
- `Build` runs `Codegen::Sync` before `Prepare` (skipped on `--DryRun`),
  compiles [`Wind`][Wind] 🍃 first, compiles [`Cocoon`][Cocoon] 🦋 when the
  route spawns the extension host, and starts the child build through the
  environment-passthrough verb
- `--DryRun` stops before the child process and writes no store rows or receipts

### Codegen and the Generator Registry 🧩

`Codegen` runs one generator declared by `Codegen::Engine::Verb::Enum` with
`--DryRun` and `--Check` (`Reconcile` compares a Plan with an Export and emits
nothing; `Profiles` is emitted by `Template::Profiles::Project` and gated by
`TemplateCheck`; every other verb is an operation in
`Codegen::Engine::All::Operations::Const`). TypeScript outputs are rendered by
the OXC TypeScript machine (parse, OXC codegen, round-trip, tsrs gate).
`Reverse` renders the [Cocoon][Cocoon] 🦋 reverse route manifest and adapters
(the generated module exports its row, route, notification and request counts)
from the policy's authored tables, [Rest][Rest] ⛱️ proxies/schemas and the
sender scan; the generated `RouteFacts` section is an output, not an input.
`Services` renders the [Sky][Sky] 🌌 bridge `Services.d.ts` from the
[Sky][Sky] 🌌 services manifest and [Rest][Rest] ⛱️ facts. `Transport` renders
the Rust and TypeScript transport manifest tables from `DeriveTransport::Transport`.
`DTO` renders the [Common][Common] 🧑🏻‍🏭 DTO families into the [Sky][Sky] 🌌
`.d.ts` and [Mountain][Mountain] ⛰️ `.rs` outputs plus the folded cross-language
contract modules and the contract module index; the classification counts are
derived by `::DeriveDTO::DTO` and checked by `DTOParity`.

The pure data tables in `Element/Maintain/GeneratorRegistry/Source/Library.rs` are the
generator registry: 39 generators and 196 outputs, owned by
[Maintain][Maintain] 💪🏻, [Exchange][Exchange] 🔁 and [Common][Common] 🧑🏻‍🏭. A
generator-section derivation projects its ledger row from the single
`Generators()` row, and a codegen verb derives its ledger id from that same
`Verb` link. `Registry::Ledger::Fn()` decodes the same
`Registry::Projection::Rows()` that `Registry::Projection::Publish` publishes as
`Target/Knowledge.redb#DerivedGenerationRegistry` rows; [Exchange][Exchange] 🔁
reads them through `Exchange::Generation::Fn`, which returns the typed
generation summary in memory with no generated JSON.

### Template, Documentation and Derive 📚

- `Template` renders each Element's template into its Markdown index through
  `Grammar::Template!`, and projects the shared npm and Cargo configuration
  blocks from `Configuration/Source/Template/NPMrc/` and
  `Configuration/Source/Template/CargoConfig/` across the root and Elements; it
  supports `--DryRun`, `--Check` and `--Out`
- `Documentation` renders or verifies rustdoc trees (`Render`, `Verify`);
  `--Only` restricts the scope
- `Derive` projects an upstream module into behavioural IR from a source,
  revision, type and dependency set, and writes an output tree
- `Icon` renders the app icon set for one build variant or flavor from the
  Land-local SVG; `--DryRun` plans and `--Check` compares

---

## Integration Points 🔌

| Connecting Element                                                              | Direction     | Mechanism                              | Description                                                            |
| ------------------------------------------------------------------------------- | ------------- | -------------------------------------- | ---------------------------------------------------------------------- |
| [**Mountain**][Mountain] ⛰️                                                     | Build target  | `cargo build`                          | Compiles [Mountain][Mountain] in build groups                          |
| [**Air**][Air] 🪁                                                               | Build target  | `cargo build`                          | Compiles the daemon                                                    |
| [**Echo**][Echo] 📣                                                             | Build target  | `cargo build`                          | Compiles the scheduler                                                 |
| [**Rest**][Rest] ⛱️                                                             | Build target  | `cargo build`                          | Builds the [Rest][Rest] compiler binary                                |
| [**Exchange**][Exchange] 🔁                                                     | Build target  | `cargo build`                          | Builds the Element-agnostic export registry                            |
| [**SideCar**][SideCar] 🚃                                                       | Build target  | `cargo build`                          | Builds the Node sidecar helper                                         |
| **[Wind][Wind] 🍃 / [Sky][Sky] 🌌 / [Cocoon][Cocoon] 🦋 / [Worker][Worker] 🍩** | Build trigger | `pnpm` / [Maintain][Maintain] 💪🏻 verbs | Frontend and host packages built through [Maintain][Maintain] profiles |

> [!NOTE]
>
> [Rest][Rest] ⛱️ owns the compiled VS Code tree consumed by [Cocoon][Cocoon] 🦋
> and [Sky][Sky] 🌌. There is no separate compiled-tree Element, and
> [Maintain][Maintain] 💪🏻 does not invoke a shell script for that step.

---

## Platform Support 🌐

`Build::Contract::Target::Supported` lists four release platforms, each with a
triple, name and `IsSupported = true`:

- `aarch64-apple-darwin` - macOS (Apple Silicon)
- `x86_64-apple-darwin` - macOS (Intel)
- `x86_64-unknown-linux-gnu` - Linux (x86_64)
- `x86_64-pc-windows-msvc` - Windows (x86_64)

`Build::Contract::Target::Current` returns the compile-time host platform;
unsupported pairs report `Triple = "unknown"`, `Name = "Unknown"` and
`IsSupported = false`.

---

## Security 🛡️

| Layer                | Mechanism                                                                                               |
| -------------------- | ------------------------------------------------------------------------------------------------------- |
| Deterministic builds | Profile environment is merged in layer order; the build lock allows one real build per tree             |
| AST transformation   | The shared `Eliminate` inliner checks mutation, captures and single-use before rewriting                |
| Dry-run mode         | `--DryRun` previews changes without writing                                                             |
| Structured edits     | `toml_edit`, `json5` and `plist` for structured edits; `git2` for repository operations                 |
| Boundary gate        | `Boundary::Check::Fn` (the `MaintainBoundary` gate) refuses forbidden tokens and dependencies |
| Telemetry scan       | `Test --Telemetry` scans release output for forbidden telemetry symbols                                 |

- The boundary gate scans [Maintain][Maintain] 💪🏻's `Configuration/Source` and
  `Cargo.toml`, plus every workspace Element (root `Cargo.toml`
  `[workspace] exclude` research assets such as `Element/Water` are skipped),
  for research, driver and [Water][Water] 💧 artifacts and for forbidden crates;
  it refuses `Keys.json`, `Keys.rs`, `Research/`, ledgers and generated
  contracts
- `Boundary` is a static text gate, not a Rust AST check; it strips `//`
  comments and skips `Target`, `node_modules` and `.git`
- `Test/Boundary.rs` pins the boundary

---

## Telemetry 📡

Telemetry is OTLP-only and opt-in for development.

- `.env.Land.Telemetry` sets `Pipe=http://127.0.0.1:4318`, `Emit=false`,
  `Capture=false`, `Trace=` (empty) and `Record=0`; code fallback defaults are
  `Emit=true`, `Capture=true` and `Trace=all`
- `Record` gates [Mountain][Mountain] ⛰️'s dev-log file sink, not an OTLP
  payload mirror
- `Dev` prints the records captured by the development telemetry ring
- `Test --Telemetry` scans built output for forbidden telemetry symbols
- Span timestamps are Unix-epoch nanoseconds

---

## Related Documentation 📖

- [DeepDive](./DeepDive.md)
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
