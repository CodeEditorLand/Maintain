<table>
	<tr>
		<td>
			<a href="https://GitHub.Com/CodeEditorLand/Maintain" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Maintain?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Maintain?label=Update&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/last-commit/CodeEditorLand/Maintain?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Update" title="Update" />
				</picture>
			</a>
			<br />
			<a href="https://GitHub.Com/CodeEditorLand/Maintain" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Maintain?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Maintain?label=Issue&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/issues/CodeEditorLand/Maintain?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Issue" title="Issue" />
				</picture>
			</a>
		</td>
		<td>
			<a href="https://github.com/CodeEditorLand/Maintain" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Maintain?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Maintain?style=flat&label=Star&logo=github&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/stars/CodeEditorLand/Maintain?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Star" title="Star" />
				</picture>
			</a>
			<br />
			<a href="https://GitHub.Com/CodeEditorLand/Maintain" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Maintain/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Maintain/total?label=Download&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/downloads/CodeEditorLand/Maintain/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Download" title="Download" />
				</picture>
			</a>
		</td>
	</tr>
</table>

# [**Maintain**][Maintain] 💪🏻

The Maintenance Toolkit for [`Land`][Land] 🏞️ 💪🏻

> **A workspace of dozens of Elements and shared crates has dozens of
> maintenance acts: the dependency policy, the repositories, the manifests, the
> dependency update, format, codegen, documentation, script, release, inventory,
> test, build and run passes. Spread across ad-hoc scripts and remembered
> commands, each grows its own spelling, and nothing keeps the addresses
> consistent.**

_"Every maintenance act is one PascalCase verb over one path-addressed source
tree - and the tree itself is the schema."_

[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](https://github.com/CodeEditorLand/Maintain/tree/Current/LICENSE)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Crates.io](https://img.shields.io/crates/v/Maintain.svg)](https://crates.io/crates/Maintain)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Rust Version](https://img.shields.io/badge/Rust-1.85.0+-orange.svg)](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/Edition-2024-blue.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)

**[Rust API Documentation](https://rust.documentation.maintain.editor.land/)** 📖

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Key Features](#key-features)
3. [Core Architecture Principles](#core-architecture-principles)
4. [System Architecture](#system-architecture)
5. [Key Components](#key-components)
6. [Crates](#crates)
7. [Project Structure](#project-structure)
8. [In the Land Project](#in-the-land-project)
9. [Getting Started](#getting-started)
10. [Compatibility](#compatibility)
11. [API Reference](#api-reference)
12. [Related Documentation](#related-documentation)
13. [License](#license)
14. [Changelog](#changelog)
15. [Funding & Acknowledgements](#funding--acknowledgements)

---

## Overview 📋

[**Maintain**][Maintain] 💪🏻 is the single Rust entry point for
[**Land**][Land] 🏞️ maintenance. It owns the dependency policy, the
repositories, the manifests, the dependency update, format, codegen,
documentation, template, derivation, script, release, integration, inventory,
test, transfer, debug, build, run, knowledge, eliminate, container and icon
passes.

[Maintain][Maintain] 💪🏻 keeps the [**Land**][Land] 🏞️ monorepo healthy. It reads
the policy, plans dependency updates, repairs repositories and formats the tree.

It also renders the Element indexes, builds the documentation, plans releases
and guards the shared models. Every Element and the editor build from the tree
it keeps consistent.

**Plane / Owner** - [Maintain][Maintain] 💪🏻 is the **Maintenance** plane, owner
[`Maintain`][Maintain] 💪🏻. It acts on product repositories, manifests and
maintenance outputs. It never reads `Research/Keys` or Water/Route ledgers, and
it carries no driver/Water dependency. `Boundary::Check::Fn` (reported
as the `MaintainBoundary` gate) enforces the boundary, and `Test/Boundary.rs`
pins it.

The source tree is **atomic**: one independent definition per file, addressed by
`Configuration/Source/<Context>/<Operation>/<Relation...>/Subject.rs`. The kind
is named by the export (`Fn`, `Struct`, `Enum`, `Const`, `Trait`, `Type`).
`Configuration/Source/Library.rs` is a schema index: it declares its children
and re-exports nothing, so a caller names the leaf (`Policy::Defaults::Fn`,
`Census::Fn::Fn`). The path grammar and the `//!` module docs are the
architecture.

Every command, long flag and value-enum spelling is **PascalCase**. One clap
`Enum` (`CLI::Verb`) is matched exhaustively by one dispatcher
(`CLI::Run::Contract::Dispatch::Fn`, re-exported as `CLI::Run::Fn`), so a verb
cannot be added to the parser and forgotten.

**[Maintain][Maintain] 💪🏻 is engineered to:**

1. **Own the Policy** - Read the compiled policy once and list the manifests it
   lets the pass see. Drive the update plan from it (`Policy`, `Update`).
2. **Keep the Tree** - Inspect and repair the git repositories and format every
   language pass. Copy trees and run the cargo test/check wrapper (`Repository`,
   `Format`, `Transfer`, `Test`).
3. **Generate and Render** - Run the code generators, render every Element's
   exported template into its Markdown index, and generate the per-build manual.
   Build or verify the rustdoc tree, and project upstream modules into the
   behavioural IR (`Codegen`, `Template`, `Manual`, `Documentation`, `Derive`).
4. **Guard the Shared Models** - Run the re-runnable checks over the shared
   models and count the tree. Parse and validate assembly, graph, manifest,
   cell, provider, material, activation, receipt and invocation files (`Gate`,
   `Assembly`, `Census`, `Catalogue`).
5. **Read and Reconcile** - Fill the knowledge store from facts, freeze a plan
   and record a receipt. Compare plan against receipt, rank the services a fact
   declares and drive the live Console (`Knowledge`, `Plan`, `Receipt`,
   `Reconcile`, `Resolve`, `Console`, `Mine`).
6. **Build and Run** - Run the configuration-driven build and development server
   from profiles, render the app icon set, bring the development container
   stacks up or down, and inline single-use bindings. Run the inference and
   substitution procedures (`Build`, `Run`, `Icon`, `TelemetryStack`, `Eliminate`,
   `Infer`, `Substitute`).

---

## Key Features 💪🏻

- **One Verb Enum.**

    `Configuration/Source/CLI/Verb.rs` declares 64 verbs, each with its command
    spelling written out. Every flag is declared PascalCase, so a clap upgrade
    cannot rename the surface. `CLI::Run::Contract::Dispatch::Fn` (re-exported
    as `CLI::Run::Fn`) matches the enum exhaustively and invents nothing.
    `--By-Crate` is the one hyphenated long flag.

- **Atomic Source Tree.**

    Every definition lives in one file addressed
    `Configuration/Source/<Context>/<Operation>/<Relation...>/Subject.rs`. The
    export names the kind and the `//!` doc states the contract, what it refuses
    and why it exists. `Library.rs` holds only declarations.

- **Policy and Update.**

    `Policy` prints the resolved policy and its compiled defaults. `Update`
    plans, applies or inspects dependency updates across ecosystems, with
    `--DryRun`, `--Mode`, `--Ecosystem`, `--Dangerous` and `--Install`, over the
    closed operations `Plan`, `Apply`, `Install`, `Pin`, `Verify`, `Tools` and
    `Scopes`. `Scopes` lists the manifests the policy lets the pass see.

- **Repository Operations.**

    `Repository` dispatches one closed operation over the whole tree. The
    operations are `Status`, `Hooks`, `Init`, `Modules`, `License`, `Reset`,
    `Identity`, `Setting`, `Merge`, `Rebase`, `Pin`, `Default`, `Rename`,
    `Sync`, `Configure`, `Transport`, `Origin`, `Advance`, `Branch`, `Absorb`,
    `Garbage`, `CommitGraph`, `PruneRemote` and `Save`. `Rebase` brings every
    `Integration` up to its `Current`.

- **Format Passes.**

    `Format` runs the six tree passes: `Shell`, `Rust`, `Prettier`, `Python`,
    `Markdown` and `Dos2Unix`. It also handles line endings and Markdown tables.
    It prints per-pass counts and changes nothing under `--DryRun`; `--Only`
    selects passes.

- **Codegen.**

    `Codegen` runs one generator over the tree: `Product`, `Identity`,
    `Endpoint`, `Sync`, `Contract`, `Reconcile`, `Tier`, `DirectoryFence`,
    `Reverse`, `Services`, `Transport`, `DTO`, `Profiles`, `MainThreadProtocol`,
    `Protocol`, `Surface`, `LanguageFeatureSurface`, `SkyBridgeAdapters`,
    `DiagnosticRegistry`, `EnvironmentRegistry`, `URISchemeRegistry`,
    `TerminalRegistry`, `ValueConverters`, `ObjectOwnership`, `PathLayout` or
    `EnvironmentDescriptor` (the full set is `Codegen::Engine::Verb::Enum`;
    `Reconcile` compares a Plan with an Export and emits nothing, `Profiles` is
    emitted by `Template::Profiles::Project` and gated by `TemplateCheck`, and
    every other verb is an operation in
    `Codegen::Engine::All::Operations::Const`). Every TypeScript output is
    rendered by the OXC TypeScript machine (parse, OXC codegen, round-trip) from
    typed `Syntactic::TypeScript::Model` values or OXC-parsed authored text,
    never by a hand-written printer; the shared write stage applies the one tsrs
    gate to each changed `.ts` output at its real path. Every generator probes
    the shared `Hosted::Stage::Cache` through `Generator::Codegen::Engine::Emit::Skip`
    before rendering an artifact: the key is the canonical derived rows/skeleton
    material, the renderer identity/version and the producer, and a hit whose
    existing output still has its recorded SHA-256 skips OXC/prettyplease
    rendering, extraction and writing; a miss renders, writes through the one
    write stage and records the pre-render marker on a real run (dry runs never
    record). `MainThreadProtocol` derives its rows through the pure
    `Derived_Rows` step on every run and still publishes
    `DerivedMainThreadProtocol` on every real run (including a pre-render hit);
    only its TypeScript `Render` is skipped on a hit, and a dry run may skip
    that render without recording. `Reverse` renders
    `Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts` (the generated
    module exports its row, route, notification and request counts),
    `ReverseAdapters.ts` and `ReverseProtocol.ts`, and splices the generated
    `RouteFacts` section into `ReversePolicy.ts` from the policy's authored
    tables, [Rest][Rest] ⛱️ proxies/schemas and the sender scan. `Services`
    renders the [Sky][Sky] 🌌 bridge `Services.d.ts` from the [Sky][Sky] 🌌
    services manifest and [Rest][Rest] ⛱️ facts. `Protocol` renders
    [Mountain][Mountain] ⛰️'s RPC handler, method, dispatch and gap tables plus
    [Vine][Vine] 🌿's RPC table, module index and proto from the [Rest][Rest] ⛱️
    protocol fact and its typed policy, and publishes the same rows as
    `DerivedProtocol` for `DeriveTransport::Transport`. `Transport` renders the Rust and
    TypeScript transport manifest tables from `DeriveTransport::Transport`. `DTO` renders
    the [Common][Common] 🧑🏻‍🏭 DTO families into the [Sky][Sky] 🌌 `.d.ts` and
    [Mountain][Mountain] ⛰️ `.rs` outputs plus the folded cross-language
    contract modules and the contract module index, with one DTO certificate;
    the classification counts are derived by `::DeriveDTO::DTO` and checked by
    `DTOParity`. The generator registry is the pure data tables in
    `Element/Maintain/GeneratorRegistry/Source/Library.rs` (owners, generators,
    outputs, derivations and artifacts) plus `Configuration/Source/Registry.rs`
    and `Configuration/Source/Registry/` (the codegen verb, gate and validator
    rows); a generator-section derivation's ledger row and a codegen verb's
    ledger id are derived from the single `Generators()` row rather than
    authored twice. The typed ledger view is `Registry::Ledger::Fn()`, which
    decodes the same `Registry::Projection::Rows()` that
    `Registry::Projection::Publish` publishes as
    `Target/Knowledge.redb#DerivedGenerationRegistry` rows that
    [Exchange][Exchange] 🔁 reads through `Exchange::Generation::Fn`. It
    supports `--DryRun` and `--Check`.

- **Template Rendering.**

    `Template` renders every Element's exported template into its Markdown index
    through `Grammar::Template!`. It also projects the shared `.npmrc` and
    `.cargo/config.toml` blocks across the root and Elements. It supports
    `--DryRun`, `--Check` and `--Out`. Template source lives in
    `Element/Maintain/TemplateCore/Source/CargoConfig/{Head,Tail}.toml`,
    `Element/Maintain/TemplateCore/Source/NPMrc/Source.npmrc`,
    `Element/Maintain/TemplateCore/Source/Index/Heading.md` and
    `Element/Maintain/TemplateCore/Source/TsconfigCheck/Source.json.template`. The Rust
    modules only parse, substitute variables, lay out and render.

- **Documentation Tree.**

    `Documentation` builds or verifies the rustdoc tree of every Element
    (`Render`, `Verify`). `--Only` restricts the scope.

- **Build Manual.**

    `Manual` generates `Documentation/Manual/`: a master index, one page per
    route profile, one page per flavor (including no-overlay `Default`), one
    page per shell variant, a route-preset reference and a machine-readable
    `index.json`. It renders the pages through Topcoat views, calls the existing
    icon generator for every icon variant, and derives every entry from the live
    route tables, `.vscode/land-config.json`, `.config/land/profiles.toml` and
    `.env.Land*` files. Authored prose for every build lives next to the
    generator in `Element/Maintain/Manual/Source/Text/{Profiles,Flavors,Shells}/`
    and uses `{{Icon}}`, `{{Tables}}`, `{{BuildCommands}}`, `{{Launch}}`,
    `{{Related}}` and per-build metadata variables; the variable catalogue is
    `Element/Maintain/Manual/Source/Text/README.md`. It supports `--DryRun` and
    `--Check`.

- **Derivation.**

    `Derive` projects one upstream module into the behavioural IR a consumer
    reads. It takes a source, revision and dependency set, and writes an output
    tree.

- **Scripts and Release.**

    `Script` runs one of eight environment or release operations over the tree
    (`Profile`, `Environment`, `Marker`, `Clean`, `Capture`, `Sign`, `Notarize`,
    `Updater`), with the `Profile` action surface (`List`, `Show`, `Validate`,
    `Workbenches`, `Features`). `Sign`, `Notarize` and `Updater` are the
    distribution operations: host signing, macOS notarization/staple and updater
    signing plus `latest.json`. The host release order, updater environment
    variables and the explicit cryptographic limits (the script verifies each
    `.sig` is a minisign box whose key id matches `pubkey` before
    manifest/publish, but does not perform the Ed25519 verification; Tauri
    verifies at install time) are documented in
    [Building](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/Building.md)
    under "Release workflow". Windows signing accepts a certificate file
    (`certificate`) or a certificate-store thumbprint (`thumbprint`); macOS
    notarization accepts Apple-ID or App Store Connect API-key
    (`key_path`/`key_id`/`issuer`) credentials. `Release` plans or writes a
    release: the version, its crates and its notes, from a `--From`/`--To`
    range, with `--Version`, `--DryRun` and `--Apply`.

- **Knowledge Store.**

    `Knowledge` fills the store from a fact or shows what it holds. `Place`,
    `Pages`, `Workaround`, `Claim`, `Publish` and `Ask` declare placements,
    publish artefacts and poll what was published. `Duplicates`, `Tick`,
    `Dispatch` and `Resolve` report duplicate digests, run the automaton,
    dispatch producer builds and rank services. `Plan`, `Receipt`, `Verify` and
    `Reconcile` freeze a plan, record and compare receipts. `--Store` selects
    the store (default `Target/Knowledge.redb`).

- **Mined Motifs.**

    `Explore` and `Review` run one loop round and print the review worklist.
    `Mine` runs one miner round over the assembly port, and `Eval` evaluates a
    held-out split. `Triage` and `Ignore` triage unclaimed motifs and record
    ignore decisions. `Promote` promotes admitted candidates, and `Corpus`
    exports recorded Console sessions as redacted JSONL.

- **Live Console.**

    `Console` is a live Console over the Knowledge store: query facts, rails and
    machines, insert machines and advance reducers as you develop.
    `--Publish`/`--Run` project or start the `ConsoleViewer` container. `Code`
    is the typed code mode of the same Console. `Uses` seals the doors for tools
    the Console declares a need for.

- **Shared-Model Gates.**

    `Gate` runs the re-runnable checks over the shared models plus the shell
    decision checks (`ShellAllowlist`, `ShellShebang`, `ShellInvocation`) over
    the Element/Substrate tree. `MountainEffectClaimsCheck` byte-compares the
    committed `Store::Upstream::EffectClaim` rows and their generated SurfaceDescriptor Effect projection
    with a fresh `Rest::Fact::Upstream::EffectClaims::Fn::Fn` reflection
    rendered through `Build::Transaction::Mountain::Fact::EffectClaims::Fn::Fn`,
    and `TrackModelCheck` compares the committed
    `Element/Mountain/Configuration/Generated/Rest/TrackModel.rs` with a fresh
    `Lower::Track::Pipeline::Emit::Fn::Fn` derivation. It returns one named
    `Outcome` per check and never stops at the first failure. `Catalogue` prints
    every Division/Operation address in the `Composite` catalogue. `Assembly`
    and `Graph` parse, validate and digest an assembly or graph file, or
    [Maintain][Maintain] 💪🏻's own when `--Path` is absent.

- **Tree Census.**

    `Census` counts Rust files, lines, tests and panic-prone tokens. It writes a
    report with `--Out` and reports per Element and Substrate crate with
    `--By-Crate`.

- **Type-Check and Parse.**

    `TypeCheck` type-checks a TypeScript file or project with the `tsrs`
    compiler library (`--Fast`, `--SkipLibCheck`). `Parse` summarises one source
    file's declarations and imports.

- **Configuration-Driven Build and Run.**

    `Build` and `Run` read the profile from the Land root
    `.vscode/land-config.json` and the configuration CLI. The configuration
    covers profiles, workbench, node version, environment and dependency; the
    build covers TOML/JSON/plist editing and target detection. `Build` names
    what it builds in two ways: `Maintain Build --Profile <name>` builds one
    named profile (96 profiles mapped onto 23 named route presets, including
    `debug`, `debug-electron`, `debug-mountain`, `production`, `release`,
    `web-browser`, `bundler-preparation`, `oxc-bundle`, `swc-bundle` and
    route/alias profiles), and `Maintain Build --Variant <name>` builds one
    shell variant (the ten shells: `Browser`, `BrowserProxy`, `Electron`,
    [`Mountain`][Mountain] ⛰️, `Node`, `Bundled/Browser`, `Bundled/Electron`,
    `Bundled/Sessions`, `Bundled/Workbench`, `Mountain/WebviewHost`); `--Flavor`
    overlays `RustOnly`, `NodeFirst`, `Full`, `Bundled` and `Reactor` joined by
    `+`. `Reactor` is the orthogonal feature overlay that enables
    `ReactorBackend`; the generated build manual documents the
    [Reactor and Proactor cores](../../Documentation/Manual/Reactor.md). Build
    subcommands are `Build`, `ListProfiles`, `ShowProfile`, `ValidateProfile`,
    `Resolve` and `Plan`. `Build`, `ShowProfile`, `Resolve` and `Plan` all
    resolve through `Build::Resolution::Plan`, the one canonical plan
    (`land.build-plan/1`). A real build takes the advisory lock at
    `Target/Build.lock` and the shared-cache build lease at
    `<Hosted::Cache::Shared::Root>/Build.lock` (one real build at a time across
    worktrees and agents of the checkout), runs the `Maintain Codegen Sync` operation before `Prepare`
    (skipped on `--DryRun`), compiles [`Wind`][Wind] 🍃 first, compiles
    [`Cocoon`][Cocoon] 🦋 when the route spawns the extension host, and starts
    the child build through the environment-passthrough verb. `--DryRun` stops
    before the child process. `Run` starts the development server with
    `--HotReload`, `--Watch` and `--LiveReloadPort`.

- **AST Inliner.**

    `Eliminate` inlines single-use Rust `let` bindings and script bindings
    (`TS`, `TSX`, `JS`, `JSX`). The text transform is the `Eliminate` library
    crate (`Eliminate::Stage::Source::Fn`), so an emitter can inline its own
    output before writing. [Maintain][Maintain] 💪🏻 adds the filesystem layer
    (`--Path`, `--Glob`, `--DryRun`, `--MaxSize`, `--InlineComments`,
    `--Verbose`, `--Reformat`).

- **Procedures.**

    `Infer` runs the inference procedure (`Procedure/Infer`) or prints its plan.
    `Substitute` runs the substitution procedure (`Procedure/Substitute`) for
    one service. `Legacy` is the environment passthrough: every word after `--`
    is handed to the environment-driven build command.

---

## Core Architecture Principles 🏗️

| Principle                                      | Description                                                                                                                                                                                        | Key Components                 |
| ---------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------ |
| **Path Is The Address**                        | One independent definition per file at `Configuration/Source/<Context>/<Operation>/<Relation...>/Subject.rs`; the export names the kind, the `//!` doc names the contract.                         | `Library`, every context       |
| **PascalCase Surface**                         | Every verb, long flag and value-enum spelling is written out PascalCase; a lowercase flag or a derived `rename_all` is refused. `--By-Crate` is the one hyphenated long flag.                      | `CLI::Verb`, `CLI::Root`       |
| **One Enum, One Dispatcher**                   | `CLI::Verb::Enum` is the only verb list and `CLI::Run::Contract::Dispatch::Fn` matches it exhaustively, so a verb cannot be parsed and then forgotten.                                             | `CLI`, `Runtime`               |
| **Library Is A Schema Index**                  | `Library.rs` declares its children and re-exports nothing, so the module graph stays readable as the address grammar the tree implements.                                                          | `Library`                      |
| **Typed Construction [Exchange][Exchange] 🔁** | `Intake` is the typed request/reply/record exchange between an Element build and [Maintain][Maintain] 💪🏻; the table names live below every Element in `Store` so an Element polls the same tables. | `Intake`, `Knowledge`, `Store` |
| **External Contracts Pinned**                  | Environment variables, external tool arguments and file paths keep their shipped spelling; only the internal surface is PascalCase.                                                                | `Configuration`, `Build`       |
| **Explicit Refusal**                           | Every module documents what it refuses and returns a named error instead of guessing or silently dropping a row.                                                                                   | All contexts                   |

---

## System Architecture 🏗️

```mermaid
graph LR
    classDef surface  fill:#f0d0ff,stroke:#9b59b6,stroke-width:1px,color:#2c0050;
    classDef context  fill:#e0f0ff,stroke:#2471a3,stroke-width:1px,color:#001030;
    classDef store    fill:#fff3c0,stroke:#f39c12,stroke-width:1px,color:#5a3e00;
    classDef external fill:#ebebeb,stroke:#888,stroke-width:1px,stroke-dasharray:5 5,color:#333;

    subgraph SURFACE["Command Surface"]
        Root["CLI::Root - clap parser"]:::surface
        Verb["CLI::Verb - 64 PascalCase verbs"]:::surface
        Dispatch["CLI::Run::Contract::Dispatch::Fn - exhaustive dispatch"]:::surface
        Grammar["Grammar::Closed_Forms! / Template! / ModuleTree!"]:::surface
        Root --> Verb
        Verb --> Dispatch
        Grammar --> Verb
    end

    subgraph TREE["Bounded Contexts - Configuration/Source/<Context>/..."]
        Policy["Policy / Configuration / Update"]:::context
        Repository["Repository / Format / Transfer / Test"]:::context
        Codegen["Codegen / Template / Documentation / Derive"]:::context
        Gate["Gate / Assembly / Census / Catalogue"]:::context
        Knowledge["Knowledge / Plan / Receipt / Reconcile / Resolve"]:::context
        Build["Build / Run / Eliminate / Infer / Substitute"]:::context
        Console["Console / Code / Mine / Oracle"]:::context
        Script["Script / Release / Integration / Inventory / Debug / TypeCheck / Uses / Verify / Viewer / Boundary / TelemetryStack / Icon"]:::context
    end

    subgraph STORES["Stores and Outputs"]
        KnowledgeStore["Target/Knowledge.redb - facts, rails, machines"]:::store
        PolicyFile[".vscode/land-config.json"]:::store
        Docs["Documentation/Rust/doc - rustdoc tree"]:::store
        Registry["GeneratorRegistry/Source/Library.rs - typed generator registry"]:::store
    end

    Land["Land tree - Elements, Substrate, crates"]:::external
    Mountain["Mountain ⛰️ - profiles and build"]:::external

    Dispatch --> Policy
    Dispatch --> Repository
    Dispatch --> Codegen
    Dispatch --> Gate
    Dispatch --> Knowledge
    Dispatch --> Build
    Dispatch --> Console
    Dispatch --> Script

    Policy --> PolicyFile
    Policy --> Land
    Repository --> Land
    Codegen --> Docs
    Codegen --> Model
    Codegen --> Land
    Gate --> Land
    Knowledge --> KnowledgeStore
    KnowledgeStore --> Console
    Build --> Mountain
    Build --> Land
```

**Connection paths:**

| Path                                                | Protocol / Mechanism                | Use Case                                                                                     |
| --------------------------------------------------- | ----------------------------------- | -------------------------------------------------------------------------------------------- |
| [`Land`][Land] 🏞️ → [Maintain][Maintain] 💪🏻 (calls) | `package.json` scripts + cargo      | `Format` and `Update` enter through the same PascalCase surface                              |
| [Maintain][Maintain] 💪🏻 → [`Land`][Land] 🏞️ tree    | File reads, canonical writes, git   | Policy, repositories, format, templates, documentation, census                               |
| [Maintain][Maintain] 💪🏻 → Knowledge store           | `Store` over `redb` / `bbtree`      | Facts, rails, machines, published artefacts and receipts                                     |
| Element build → [Maintain][Maintain] 💪🏻 (`Intake`)  | Typed request/reply/record exchange | Construction queries from an Element build                                                   |
| [Maintain][Maintain] 💪🏻 → [`Mountain`][Mountain] ⛰️ | Profile-driven build and run        | Configuration-driven build, run and Tauri invocation                                         |
| [Maintain][Maintain] 💪🏻 → rustdoc tree              | `Documentation` render and verify   | Per-Element and aggregate documentation currency                                             |
| `Grammar` 🧬 → [Maintain][Maintain] 💪🏻              | Proc macros at compile time         | Closed Console command grammar, the Element template registry and the module-tree derivation |

---

## Key Components 🧩

| Component      | Path                                                                                                               | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| -------------- | ------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Library Entry  | `Configuration/Source/Library.rs`                                                                                  | The crate root (`LibraryMaintain`): declares the bounded contexts and re-exports nothing.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| Binary Entry   | `Configuration/Source/Main.rs`                                                                                     | The [`Maintain`][Maintain] 💪🏻 binary: `Hosted::CLI_Main!(CLI)` parses and dispatches through `CLI::Run::Fn`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| CLI Verb       | `Configuration/Source/CLI/Verb.rs`                                                                                 | The one clap `Enum`; every command and flag spelling is written out.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| CLI Root       | `Configuration/Source/CLI/Root.rs`                                                                                 | The clap root parser named [`Maintain`][Maintain] 💪🏻; it owns one optional verb.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| CLI Dispatch   | `Configuration/Source/CLI/Run/Contract/Dispatch.rs`                                                                | The exhaustive verb dispatch, re-exported as `CLI::Run::Fn`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| CLI Version    | `Configuration/Source/CLI/Version.rs`                                                                              | The version line the binary reports.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| Runtime        | `Element/Maintain/Runtime/Source/Library.rs`, `Element/Maintain/Runtime/Source/Runtime/`                           | The shared runtime leaf crate: the process seam (`Command`), the ordered and blocking pools (`Pool`), the root resolver (`Root`), the shell resolver (`Shell`), the directory walk (`Walk`), the report vocabulary (`Report`) and the generated-file write (`Project`); the one `Error` enum lives in the `Generator` leaf crate (`Element/Maintain/Generator/Source/Runtime/Error.rs`).                                                                                                                                                                                                                                                                                    |
| Policy         | `Configuration/Source/Policy.rs`, `Configuration/Source/Policy/`                                                   | The compiled policy: its sections and defaults.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| Configuration  | `Configuration/Source/Configuration.rs`, `Configuration/Source/Configuration/`, `Element/Maintain/ConfigurationCore/Source/` | `.vscode/land-config.json`: the profile, workbench, feature and environment model; pure schema sections (`Binary`, `CLI`, `Environment`, `Feature`, `Output::Format`, `Parse`, `Template`) live in the `ConfigurationCore` leaf crate; Maintain keeps the `Struct` root and `Build`, `Load`, `Profile`, `Workbench` relations. |
| ConfigurationCore | `Element/Maintain/ConfigurationCore/Source/`                                                                    | The pure `land-config.json` schema-sections leaf crate (`Binary`, `CLI`, `Environment`, `Feature`, `Output::Format`, `Parse`, `Template`), reached through `::ConfigurationCore::<Module>`. |
| Repository     | `Element/Maintain/Repository/Source/`                                                                              | The git operations: status, hooks, init, modules, license, reset, identity, setting, merge, rebase, pin, default, rename, sync, configure, transport, origin, advance, branch, absorb, garbage, commit-graph, prune, save.                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| Update         | `Configuration/Source/Update.rs`, `Configuration/Source/Update/`                                                   | The plan/apply/refuse decision and the tooling inventory (`Plan`, `Apply`, `Install`, `Pin`, `Verify`, `Tools`, `Scopes`).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| Format         | `Element/Maintain/Format/Source/`                                                                                  | The six format passes (`Shell`, `Rust`, `Prettier`, `Python`, `Markdown`, `Dos2Unix`), line endings, Markdown tables and the report.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| Codegen        | `Configuration/Source/Codegen.rs`, `Configuration/Source/Codegen/Engine/`, `Element/Maintain/Codegen*/Source/`     | The generators declared by `Codegen::Engine::Verb::Enum` live in the Codegen* generator-family leaf crates (`CodegenEngine`, `CodegenOutput`, `CodegenProduct`, `CodegenSync`, `CodegenContract`, `CodegenDTO`, `CodegenDTOModel`, `CodegenTier`, `CodegenTransport`, `CodegenIdentity`, `CodegenServices`, `CodegenSurface`, `CodegenProtocol`, `CodegenReverse`, `CodegenLanguageFeatureSurface`, `CodegenMainThreadProtocol`, `CodegenSkyBridgeAdapters`, `CodegenValueConverters`, `CodegenTerminalRegistry`, `CodegenURISchemeRegistry`, `CodegenEnvironmentRegistry`, `CodegenEnvironmentDescriptor`, `CodegenEndpoint`, `CodegenDiagnosticRegistry`, `CodegenDirectoryFence`, `CodegenObjectOwnership`, `CodegenPathLayout`, `CodegenRoute`); Maintain keeps the dispatch (`Engine::All`, `Reconcile`, `Run`, `Verb`). `Maintain.Codegen.Route` (`Element/Maintain/CodegenRoute/Source/Route.rs`) consumes `Common/Configuration/Source/Domain/Route` + `Domain/RouteShell` and emits `Cocoon RoutePolicies.ts`, `Wind RouteCatalog.ts`, `Wind RoutePresets.ts` and `Sky ShellTable.ts` through `Common::Domain::Route::Project::{RoutePolicies, RouteCatalog, RoutePresets}` and `Common::Domain::RouteShell::{Table, Project}`; `CodegenCheck` gates it. The shared write effect, output lines, table template and write stage live in the `Generator` leaf crate. Split ownership is explicit: `CodegenContract` owns `Contract` only, `CodegenOutput` owns `Batch`/`Prune` only, `CodegenTier` owns `Output::Tier`, `CodegenTransport` owns `Output::Transport`, `CodegenDTO` owns `Derivation::DTO` + `Generator::DTO`, `CodegenDTOModel` owns the shared DTO domain metadata, and `CodegenSync` stays one crate for Run+Vocabulary/Registry consumers.                                                                                                                                                                                                                                      |
| Documentation  | `Configuration/Source/Documentation.rs`, `Configuration/Source/Documentation/`, `Element/Maintain/DocumentationCore/Source/` | The rustdoc trees: per-Element and aggregate render, the currency check and the policy; pure documentation primitives (`Active`, `Header`, `Policy`, `Scope`, `Tree`, `Verb`) live in `DocumentationCore`; Maintain keeps `Publish`, `Render`, `Run` and `Verify`. |
| DocumentationCore | `Element/Maintain/DocumentationCore/Source/`                                                                    | The pure documentation primitives leaf crate (`Active`, `Header`, `Policy`, `Scope`, `Tree`, `Verb`), reached through `::DocumentationCore::<Module>`. |
| RunFallback    | `Element/Maintain/RunFallback/Source/`                                                                              | The pure run fallback literals leaf crate: `Const`, `Flavour`, `Path`, `Port` and `Switch`; zero dependencies. |
| RunVariable    | `Element/Maintain/RunVariable/Source/`                                                                              | The pure run environment variable names leaf crate: `Dependency`, `Dir`, `Level`, `LiveReloadPort`, `Node`, `NodeVersion`, `Profile` and `Workbench` environment variable names; zero dependencies. |
| RunArgument    | `Element/Maintain/RunArgument/Source/`                                                                              | The environment-driven run switches clap parser leaf crate (`Struct`), over `ConfigurationCore`, `RunFallback` and `RunVariable`. |
| RunSwitch      | `Element/Maintain/RunSwitch/Source/`                                                                                | The pure run environment switch leaf crate: `Apply`, `Debug`, `HotReload` and `Watch`, over `RunFallback` and `bbtree`. |
| RunError       | `Element/Maintain/RunError/Source/`                                                                                 | The pure development-run error leaf crate: `Enum` failure variants and `Result::Type<T>`, over `serde_json` and `thiserror`. |
| RunRender      | `Element/Maintain/RunRender/Source/`                                                                                | The pure run environment display leaf crate: sorted `KEY = VALUE` rendering (`Format::Fn`) with `(empty)` for empty values, over `bbtree`. |
| RunWorkbench  | `Element/Maintain/RunWorkbench/Source/`                                                                             | The pure run workbench leaf crate: `Fn` selects the first enabled workbench from the fixed `Names::Const` precedence list (`Browser`, `Wind`, `Mountain`, `Electron`), over `bbtree`. |
| RunMerge       | `Element/Maintain/RunMerge/Source/`                                                                                 | The pure run environment filter and validator leaf crate: `Filter` keeps run-owned variables and `Validate` reports missing Node/workbench/port problems, over `Lexeme`, `RunWorkbench` and `bbtree`. |
| RunProfileModel | `Element/Maintain/RunProfileModel/Source/`                                                                          | The pure run-profile model leaf crate: `Entry` (`name`, `description`, `workbench`, `env`, `run_config`), `Config`, `Settings` and default settings, over `RunFallback`, `bbtree` and `serde`. |
| RunResolve     | `Element/Maintain/RunResolve/Source/`                                                                              | The pure run environment merge leaf crate: four-layer merge (`Fn`: template defaults, shell, profile, overrides) plus `ApplyTemplateDefaults`, `MergeShellEnvironment` and `ShellVariables`, over `BuildTarget`, `Common`, `Hosted`, `RunError`, `RunFallback`, `RunProfileModel`, `RunWorkbench`, `Runtime` and `bbtree`. |
| RunLog         | `Element/Maintain/RunLog/Source/`                                                                                   | The pure run status-line leaf crate: `Line` and `Status` line writers (`Complete`, `Failure`, `Header`, `HotReload`, `Start`, `Success`, `Warning`, `Watch`), over `Evidential`, `Runtime` and `colored`. |
| RunWatcher     | `Element/Maintain/RunWatcher/Source/`                                                                               | The pure run hot-reload watcher leaf crate: polling snapshots (`Snapshot`, `Changed`, `Stamp`, `Period`, `Skip`, `Handle`), `Fn`/`Start`/`Attach`/`Candidates` over `Evidential`, `Hosted`, `RunError`, `Runtime` and `bbtree`; dev `TestSupport`. |
| RunConfig      | `Element/Maintain/RunConfig/Source/`                                                                               | The pure resolved run configuration leaf crate: `Struct` (`profile_name`, `workbench`, `env_vars`, switches) with `New`, `IsDebug` and `Selected`, over `RunArgument`, `RunFallback`, `RunWorkbench`, `bbtree` and `serde`. |
| RunProfile     | `Element/Maintain/RunProfile/Source/`                                                                               | The pure run-profile resolution leaf crate: `Apply` (merge and validation) and `Resolve` (alias, default, environment and loader), over `Hosted`, `Lexeme`, `RunError`, `RunFallback`, `RunProfileModel`, `bbtree` and `serde_json`. |
| BuildVariable  | `Element/Maintain/BuildVariable/Source/`                                                                            | The pure build environment-variable name leaf crate: `Build` (CargoFeatures, Compiler, Dependency), `Flavour` (Browser, Bundle, Clean, Compile, Debug, Electron, Mountain), `Identity` (Dir, Name, Prefix) and `Node` (Node, NodeVersion) variable names; zero dependencies. |
| BuildFallback  | `Element/Maintain/BuildFallback/Source/`                                                                            | The pure build fallback literals leaf crate: `Const` (`Element/Mountain`), `Name` (`Mountain`) and `Prefix` (`land.editor.binary`); zero dependencies. |
| BuildTarget    | `Element/Maintain/BuildTarget/Source/`                                                                              | The pure build target leaf crate: `Architecture`, `Current`, `Detect`, `Node` and `Supported` platform tables and host triple detection, over `Hosted`. |
| BuildEnvironment | `Element/Maintain/BuildEnvironment/Source/`                                                                         | The pure bundle environment leaf crate: `Cocoon` (`CocoonTierDefine`), `Plist` (`LSEnvironment` collector) and the `LandDisable`, `LandInspect`, `LandRecord` and `LandTrace` switch variable names, over `Common`, `Evidential`, `Runtime` and `bbtree`. |
| BuildManifest  | `Element/Maintain/BuildManifest/Source/`                                                                           | The pure build manifest leaf crate: `Struct` deserialises the `Cargo.toml` `[package]` section, `Version` reads `package.version` and `Meta` is the nested `[package]` table; `serde` dependency. |
| BuildError     | `Element/Maintain/BuildError/Source/`                                                                               | The pure build error leaf crate: closed `thiserror` `Enum` of build failures, over `json5`, `plist`, `serde_json`, `thiserror`, `toml` and `toml_edit`. |
| BuildArgument  | `Element/Maintain/BuildArgument/Source/`                                                                            | The environment-driven build argument leaf crate: clap `Struct` parser for every build switch, over `BuildEnvironment`, `BuildFallback`, `BuildVariable` and `clap`. |
| Template       | `Configuration/Source/Template.rs`, `Configuration/Source/Template/`, `Element/Maintain/TemplateCore/Source/`                                               | An Element's exported template rendered by Topcoat through `Grammar::Template!` into its Markdown index; pure primitives (`Stage`, `CargoConfig`, `TsconfigCheck`, `NPMrc`, `Index`, `Render`, `Model`) live in the `TemplateCore` leaf crate; Maintain keeps `Docs`, `Profiles`, `Registry` and `Run`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| ToolsCore      | `Element/Maintain/ToolsCore/Source/`                                                                               | The pure Rust-owned maintenance utilities leaf crate: `BuildConfig`, `CoverageMatrix`, `NLS`, `PruneIncremental`, `TauriConfig`, `TauriGlobalAPI` and `TauriScripts`, reached through `::ToolsCore::<Module>`; Maintain `Tools` keeps verb dispatch, `TauriSurface`, `TauriPatchBoundary` and `Derive` adapters. |
| Manual         | `Element/Maintain/Manual/Source/`                                                   | The generated build manual leaf crate: catalog, authored Text templates, Topcoat-rendered pages, JSON index, icon publication and write/check entry points for every profile, flavor, shell and preset.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| Derive         | `Element/Maintain/Derive*/Source/`                                                                                 | Project one upstream module into the behavioural IR; the base `Derive` crate keeps `Command`, `Define`, `Diff`, `IPC`, `Registration`, `Relay` and `Table`; `Editor`, `Channel`/`SkyChannel`/`SkyEvent`/`Handler`/`Stub`/`Provider`, `DTO`, `Reverse`, `Transport`, `Implementation::Path`, `Run`, `FactKeys`, `Discard`, `Runtime` and `Track` live in the lower `Derive*` leaf crates; the `Implementation` ledger lives in the `Implementation` leaf crate.                                                                                                                                                                       |
| Dependency     | `Element/Maintain/Dependency/Source/`                                                                              | The dependency-pin, drift and toolchain leaf crate: static upstream/dependency pins, projections, drift, provenance, package managers, toolchains and the `dependency-pins` check. |
| ServiceGraph   | `Element/Maintain/ServiceGraph/Source/`                                                                            | The static service-graph derivation leaf crate over workbench DI, the Sky/Wind `__CEL_SERVICES__` bag and Mountain Tauri managed state: parsing, graph construction, profile reachability, validation and reporting. |
| Facts          | `Element/Maintain/Facts/Source/`                                                                                   | The Maintain facts adapter leaf crate over `Generator::Facts`: `Check`, `Ensure`, `Rest`, `Read_Only` and optional Reactor `Prelude`/`Proactor`; forwards the `Reactor` feature and injects Maintain's stage-cached Rest runner. |
| Generator      | `Element/Maintain/Generator/Source/`                                                                               | The shared generator support leaf crate: `Runtime::Error` (`Enum`, `Result::Type`), `Generator::Codegen::Engine::{`Emit`, `Show`, `Table`}`, `Generator::Codegen::Output::Eliminated` (`Fn`, `Prepare`, `Stage`, `ValidateScript`), `TypeCheck` (`Fn`, `Text`, `Is_Script`, `Counts`, `Gate`), `Render::Template::Fill`, `Fact::{Read, Legacy, Regen_Instruction, Upstream_Root}`, `Stage` (`Record`, `Digest_Derived_Rows`, `Emit`, `Attributes`), `Provenance::{Contract, Model, Digest}`, `KnowledgeDCE::{Contract, JSON, Digest}` and `ContributionGraph::Facts::Store_Rows`. |
| `GeneratorRegistry` | `GeneratorRegistry` | The pure generation-registry data tables leaf crate: owners, findings, overlaps, splice-allow, generators, derivations, extra artifacts, input declarations and CLI verbs; no Maintain or Generator dependency. |
| Implementation | `Element/Maintain/Implementation/Source/`                                                                          | The implementation-state ledger leaf crate: `Derive::Fn`, `Derive::Rows`, `Derive::Write`, `Derive::Render`, `Declared`, `Read`, `Record`, `Surface`, `Table` and `Parse`, publishing the typed `DerivedImplementationState` rows and probing the `Maintain.Implementation` stage cache.                                                                                                                                                                                                                                                                                                                                                                                    |
| Script         | `Configuration/Source/Script.rs`, `Configuration/Source/Script/`                                                   | The eight environment and release operations (`Profile`, `Environment`, `Marker`, `Clean`, `Capture`, `Sign`, `Notarize`, `Updater`) and the `Profile` action surface.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| Release        | `Element/Maintain/Release/Source/`                                                                                 | The version, the members and the notes, from a `--From`/`--To` range.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| Integration    | `Element/Maintain/Repository/Source/Integration.rs`                                                                | The branch-state plan every integration decision reads.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| Inventory      | `Configuration/Source/Inventory.rs`, `Configuration/Source/Inventory/`                                             | The manifest inventory: `Fork`, `Manifest`, `Row`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| Test           | `Configuration/Source/Test.rs`                                                                                     | The cargo test/check wrapper and the built-output telemetry scan.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| Transfer       | `Element/Maintain/Transfer/Source/`                                                                                | Copy a tree, or move a repository between organisations, only the files that differ.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| Debug          | `Configuration/Source/Debug.rs`                                                                                    | The diagnostic dump of the resolved policy, the repositories and the manifests.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| Build          | `Configuration/Source/Build.rs`, `Configuration/Source/Build/`, `Element/Maintain/BuildArgument/Source/`, `Element/Maintain/BuildVariable/Source/`, `Element/Maintain/BuildFallback/Source/`, `Element/Maintain/BuildTarget/Source/`, `Element/Maintain/BuildEnvironment/Source/`, `Element/Maintain/BuildManifest/Source/`, `Element/Maintain/BuildError/Source/` | The configuration-driven build: profiles, shell variants, flavors, the build lock, Tauri invocation, TOML/JSON/plist editing, target detection, infer and substitute; the clap build switches live in `BuildArgument`, environment-variable names in `BuildVariable`, fallback literals in `BuildFallback`, target platform detection in `BuildTarget` (`BuildTarget/Source/Supported.rs` `Row`/`Const`/`Find` owns the one platform table; `Current`/`Detect` derive), bundle environment collection in `BuildEnvironment`, manifest version reading in `BuildManifest` and build failures in `BuildError`. `Build/Pipeline.rs` owns the `StageDescriptor` table (`Stage::Descriptors()`/`Descriptor()`/`Container()`/`Containers()`, `BuildStageKind`/`StageRow`); `Build/Resolution/Plan.rs` owns the shared `Publish_Resolved` environment projection; `turbo.json` `globalEnv` is the condensed 111 wildcard-family entries. Route tables are projected from `Common::Domain::Route::{Routes,Presets,Profiles,Overlays}` and `Common::Domain::RouteShell::{Table,Row,Project}` with no runtime source parsing. |
| Run            | `Configuration/Source/Run.rs`, `Configuration/Source/Run/`, `Element/Maintain/RunFallback/Source/`, `Element/Maintain/RunVariable/Source/`, `Element/Maintain/RunArgument/Source/`, `Element/Maintain/RunSwitch/Source/`, `Element/Maintain/RunError/Source/`, `Element/Maintain/RunRender/Source/`, `Element/Maintain/RunWorkbench/Source/`, `Element/Maintain/RunMerge/Source/`, `Element/Maintain/RunProfileModel/Source/`, `Element/Maintain/RunResolve/Source/`, `Element/Maintain/RunLog/Source/`, `Element/Maintain/RunWatcher/Source/`, `Element/Maintain/RunConfig/Source/`, `Element/Maintain/RunProfile/Source/` | The development run: the dev server, environment merge, profile resolution, process handling; pure fallback literals (`RunFallback`), environment variable names (`RunVariable`), clap switches parser (`RunArgument`), environment switches (`RunSwitch`) run failures (`RunError`) environment display rendering (`RunRender`) enabled-workbench selection (`RunWorkbench`) environment filter/validator (`RunMerge`) run-profile model (`RunProfileModel`) four-layer environment merge (`RunResolve`) status lines (`RunLog`) the polling hot-reload watcher (`RunWatcher`) resolved run configuration (`RunConfig`) and run-profile resolution (`RunProfile`) live in their leaf crates. |
| Eliminate      | `Element/Maintain/CLIEliminate/Source/`                                                                            | The eliminate command's argument set and filesystem layer leaf crate (`Format`, `Process`, `Run`, `Stats`); the text transform is the `Eliminate` library crate (`Eliminate::Stage::Source::Fn`).                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| Knowledge      | `Configuration/Source/Knowledge.rs`, `Configuration/Source/Knowledge/`, `Element/Maintain/KnowledgeCore/Source/`, `Element/Maintain/Knowledge/Source/`       | The Build-backed knowledge adapters (`Pages`, `Placement`); the pure knowledge records and operations (`Ask`, `Claim`, `Dispatch`, `Duplicate`, `Ingest`, `Publish`, `Reconcile`, `Round`, `Workaround`) live in the `KnowledgeCore` leaf crate; the lower database, export, read-only, record, scope, identity and `Reader` owners live in the `Knowledge` leaf crate.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| KnowledgeCore  | `Element/Maintain/KnowledgeCore/Source/`                                                                           | The pure knowledge records and operations leaf crate (`Ask`, `Claim`, `Dispatch`, `Duplicate`, `Ingest`, `Publish`, `Reconcile`, `Round`, `Workaround`) over the typed store, reached through `::KnowledgeCore::<Module>`; Maintain `Knowledge` keeps `Pages` and `Placement`. |
| LanguageAssociations | `Configuration/Source/LanguageAssociations.rs`, `Configuration/Source/LanguageAssociations/`, `Element/Maintain/LanguageAssociations/Source/` | Derived VS Code language-association tables: typed tables (`Model`), pure normalization (`Compute`) and canonical Rest/authored inputs (`Facts`) live in the `LanguageAssociations` leaf crate; Maintain keeps the `Derive`, `Gate`, `Render` and `Tests` adapters. |
| AssetTables    | `Configuration/Source/AssetTables.rs`, `Configuration/Source/AssetTables/`, `Element/Maintain/AssetTables/Source/` | Typed static-asset MIME and shipped-theme tables: `Model`, `Compute` and `Facts` live in the `AssetTables` leaf crate; Maintain keeps `Derive`, `Gate`, `Render` and `Tests` adapters. |
| ContributionGraph | `Configuration/Source/ContributionGraph.rs`, `Configuration/Source/ContributionGraph/`, `Element/Maintain/ContributionGraph/Source/` | Typed contribution-graph model and canonical inputs: `Model` and `Facts` live in the `ContributionGraph` leaf crate; Maintain keeps `Compute`, `DCE`, `Derive`, `Gate`, `Generated`, `Liveness`, `Render` and `Tests` adapters. |
| VerificationMatrix | `Configuration/Source/VerificationMatrix.rs`, `Configuration/Source/VerificationMatrix/`, `Element/Maintain/VerificationMatrix/Source/` | Typed verification-matrix schema, authored rows, projection and rendering: `Model`, `Registry`, `Evaluate` and `Render` live in the `VerificationMatrix` leaf crate; Maintain keeps the `Gate` and `Tests` adapters. Rows anchor the canonical Container/Carrier/Ontology contracts: `contract.container-row-algebra` (Common `TypeSystem` behavior target), `contract.container-measurement`, `contract.container-placeholder`, `contract.container-ownership`, `contract.container-catalog`, `contract.ontology-classification` (Carrier `Ontology` behavior target), plus the converted Surface rows (`contract.surface-descriptor`, `contract.type-shape-self-description`, `contract.surface-closure`) anchored to `Element/Common/Configuration/Source/Surface/Test.rs`. |
| Container / Carrier / Ontology validation | `Configuration/Source/Validate/Check/Container_Measurement.rs`, `Container_Placeholder.rs`, `Container_Ownership.rs`, `Container_Catalog.rs`, `Ontology_Classification.rs`, `Container_Scan.rs` | Maintain Validate validators `container-measurement`, `container-placeholder`, `container-ownership`, `container-catalog` and `ontology-classification` over the `Substrate/Carrier` core, `Common::Notice` re-exports and the Canonical Type Ontology layer; each has a negative-control test and a VerificationMatrix row. |
| FeatureMatrix  | `Configuration/Source/FeatureMatrix.rs`, `Configuration/Source/FeatureMatrix/`, `Element/Maintain/FeatureMatrix/Source/` | Typed feature-matrix view contract, Cargo manifest reader and knowledge fact reader: `Contract`, `Cargo` and `Facts` live in the `FeatureMatrix` leaf crate; Maintain keeps `Derive`, `Matrix` and `Validate` adapters. |
| WorkspaceTopology | `Element/Maintain/WorkspaceTopology/Source/` | The pure workspace-topology leaf crate: authored topology (`Owner`), workspace collection (`Collect`), schema and model (`Contract`, `Model`), manifest splice (`Splice`), deterministic rendering (`Render`), write-if-changed emission (`Emit`), drift gate (`Check`), derivation adapter (`Domain`) and tests; Maintain keeps no separate WorkspaceTopology module. |
| FeatureCore    | `Configuration/Source/FeatureCore.rs`, `Configuration/Source/FeatureCore/`, `Element/Maintain/FeatureCore/Source/` | The unified feature and capability core: the canonical `Registry` and `Model` live in the `FeatureCore` leaf crate; Maintain keeps `Derive`, `Resolve`, `Graph`, `Render`, `Validate` and `Contract`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| Console        | `Configuration/Source/Console.rs`, `Configuration/Source/Code.rs`                                                  | The live Console over the Knowledge store and its typed code mode.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| Mine           | `Element/Maintain/Mine/Source/`                                                                                    | One miner round over the assembly port (begin, derive, gate, measure, apply, settle, retire).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Oracle         | `Element/Maintain/Oracle/Source/`                                                                                  | The declaration surface of upstream source, read from pinned text.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| Plan           | `Element/Maintain/Plan/Source/`                                                                                    | The frozen result of a resolution.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| Receipt        | `Element/Maintain/Receipt/Source/`                                                                                 | What was actually observed.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| Reconcile      | `Element/Maintain/Reconcile/Source/`                                                                               | Plan against receipt; the difference is the next requirement.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Resolve        | `Element/Maintain/Resolve/Source/`                                                                                 | The query that turns facts into a work queue.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Census         | `Element/Maintain/Census/Source/`                                                                                  | The Rust tree census leaf crate: counts files, lines, tests, panic-prone tokens, raw capability attributes and Element assembly declarations; `Fn` and `By_Crate` entry points.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| Gate           | `Configuration/Source/Gate.rs`                                                                                     | Re-runnable checks over the shared models, returning `Outcome` rows.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| Performance    | `Configuration/Source/Performance.rs`, `Configuration/Source/Performance/`, `Element/Maintain/PerformanceCore/Source/`                                         | Portable relative performance budgets and benchmarks over existing traces: `Catalog`, `Trace`, `Evaluate`, `Gate` (`PerformanceBudgetCheck`) and the `Performance` verb; startup phases and activation bursts read the existing OTLP lifecycle spans/events, Mountain log and extension-host log. Pure benchmark vocabulary (`Catalog`, `Contract`, `Evaluate`, `Model`, `Store`) lives in `PerformanceCore`; Maintain Performance keeps `Command`, `Gate`, `Metrics` and `Trace`.                                                                                                                                                                                                                                                                                                                                                                           |
| TemplateCore   | `Element/Maintain/TemplateCore/Source/`                                                                            | The shared Element template primitives leaf crate: stage cache identity, CargoConfig/TsconfigCheck/NPMrc/Index Topcoat views and assets, Render and Model; reached through `::TemplateCore::<Module>`. |
| PerformanceDocumentation | `Element/Maintain/PerformanceDocumentation/Source/`                                                       | The process-local documentation cache reuse counters leaf crate: `Row`, `Kind`, `Collector` and `Snapshot` over Template/Manual/CoverageMatrix cache decisions; pure counters plus one process-local mutex. |
| PerformanceCore | `Element/Maintain/PerformanceCore/Source/`                                                                       | The pure performance benchmark vocabulary leaf crate (`Catalog`, `Contract`, `Evaluate`, `Model`, `Store`), reached through `::PerformanceCore::<Module>`; Maintain `Performance` keeps `Command`, `Gate`, `Metrics` and `Trace`. |
| Assembly       | `Element/Maintain/MaintainDeclaration/Source/`                                                                     | The [Maintain][Maintain] 💪🏻 Element's `Composite` assembly declaration in the `MaintainDeclaration` leaf crate (`Assembly`).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| Adapter        | `Element/Maintain/MaintainDeclaration/Source/`                                                                     | How [Maintain][Maintain] 💪🏻 is derived, gated, measured and applied (`Adapter` in the `MaintainDeclaration` leaf crate).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| Boundary       | `Element/Maintain/Boundary/Source/`                                                                                | The maintenance-plane boundary gate (`MaintainBoundary`).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| TelemetryStack | `Element/Maintain/TelemetryStack/Source/`                                                                          | Telemetry stack commands (`Up`, `Down`, `ConsoleUp`, `ConsoleDown`); the former `Container` crate and verb were renamed `TelemetryStack` to keep the Carrier/Container row name unambiguous.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| Icon           | `Element/Maintain/Icon/Source/`                                                                                    | App icon set generation from the selected Land-local SVG template, including the Reactor reticle variant.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| Fixture        | `Element/Maintain/Fixture/Source/`                                                                                 | The store fixture and the environment checks it lives in.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| Query          | `Element/Maintain/Query/Source/`                                                                                   | The typed construction exchange (`Query::Exchange`) [Maintain][Maintain] 💪🏻 reads and writes; enabled by the `Query` feature.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Manifest       | `Element/Maintain/Manifest/Source/`                                                                                | The dependency manifest model: Cargo, NPM and Python files and their entries.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| TypeCheck      | `Element/Maintain/Generator/Source/TypeCheck.rs`                                                                   | Type-check TypeScript with the `tsrs` compiler library through the one `Syntactic::TypeScript::Validate` session.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| Uses           | `Element/Maintain/MaintainDeclaration/Source/`                                                                     | Sealed doors for tools the Console declares a `Need` for (`Uses` in the `MaintainDeclaration` leaf crate).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| Verify         | `Element/Maintain/Verify/Source/`                                                                                  | Compare what a derivation produced with what it produced before.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| Viewer         | `Element/Maintain/Viewer/Source/`                                                                                  | The `ConsoleViewer` container, projected and launched.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| DecisionPolicy | `Element/Maintain/DecisionPolicy/Source/` | The operation-class decision-policy derivation, TypeScript/Rust projections, derived rows and gate. |
| Serve          | `Element/Maintain/Serve/Source/` | The read-only static HTTP host for a browser-shell Rest tree. |
| StateAuthority | `Element/Maintain/StateAuthority/Source/` | The state-authority matrix derivation, TypeScript projection, derived rows and gate. |
| Watch          | `Element/Maintain/Watch/Source/` | The incremental watch loop: debounced filesystem changes mapped to affected stages, knowledge shards and variants. |
| Lexeme         | `Configuration/Source/Lexeme.rs`                                                                                   | [Maintain][Maintain] 💪🏻's local lexeme over the shared substrate.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |

---

## Crates 🧩

| Crate                     | Path                   | Role                                                                                                                                                                                                                                |
| ------------------------- | ---------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`Maintain`][Maintain] 💪🏻 | `Configuration/Source` | [Maintain][Maintain] itself (rlib + bin): the bounded contexts, the CLI and the `Maintain::*` module paths.                                                                                                                         |
| `Codegen*`                | `Codegen*`             | The split code-generation leaf crates: contract, diagnostic registry, directory fence, endpoint, engine, environment descriptor/registry, identity, language feature surface, main-thread protocol, object ownership, output, path layout, product, protocol, reverse, services, SkyBridge adapters, surface, sync, terminal registry, URI scheme registry and value converters. |
| `Derive`                  | `Derive`               | The base source-derivation leaf crate (`Command`, `Define`, `Diff`, `IPC`, `Registration`, `Relay`, `Table`); the split `Derive*` leaf crates hold the projection contexts over upstream modules.                                |
| `FeatureCore`             | `FeatureCore`          | The canonical feature and capability registry leaf crate: the declared feature rows, capability rows and typed model.                                                                                                               |
| `Generator`               | `Generator`            | The shared generator support leaf crate: the one error enum, emit record, table template, codegen write stage, TypeScript type-check gate, template filler, typed fact reader, regeneration instruction and stage telemetry bridge. |
| `Grammar`                 | `Grammar`              | Proc-macro crate: `Grammar::Closed_Forms!` (the closed Console command grammar), `Grammar::Template!` (the Element template registry) and `Grammar::ModuleTree!`.                                                                   |
| `Implementation`          | `Implementation`       | The implementation-state ledger leaf crate: the derived surface, handler, claim, route and channel rows published as typed `DerivedImplementationState` rows.                                                                       |
| `Intake`                  | `Intake`               | The typed construction exchange between an Element build and [Maintain][Maintain] 💪🏻 (lib plus the `Feature` bin).                                                                                                                  |
| `Knowledge`               | `Knowledge`            | The typed knowledge-database leaf crate: the database, export, read-only, record, scope, identity and `Reader` owners over the `Knowledge.redb` records.                                                                            |
| `KnowledgeCore`           | `KnowledgeCore`        | The pure knowledge records and operations leaf crate: `Ask`, `Claim`, `Dispatch`, `Duplicate`, `Ingest`, `Publish`, `Reconcile`, `Round` and `Workaround` over the typed store; Maintain `Knowledge` keeps the Build-backed `Pages`/`Placement` adapters. |
| `LanguageAssociations`    | `LanguageAssociations` | The pure language-association leaf crate: typed tables (`Model`), normalization (`Compute`) and canonical Rest/authored fact inputs (`Facts`); Maintain keeps `Derive`, `Gate`, `Render` and `Tests` adapters. |
| `AssetTables`             | `AssetTables`          | The pure static-asset leaf crate: typed MIME rows and shipped-theme contribution tables (`Model`), pure projection (`Compute`) and canonical Rest/NLS/MIME inputs (`Facts`); Maintain keeps `Derive`, `Gate`, `Render` and `Tests` adapters. |
| `ContributionGraph`       | `ContributionGraph`    | The pure contribution-graph leaf crate: typed graph rows (`Model`) and canonical Rest/store input facts (`Facts`); Maintain keeps graph computation, liveness, DCE, adapters, gate, render and tests. |
| `VerificationMatrix`      | `VerificationMatrix`   | The pure verification-matrix leaf crate: typed matrix schema (`Model`), authored rows (`Registry`), projection (`Evaluate`) and deterministic Markdown/JSON rendering (`Render`); Maintain keeps the tree-checking `Gate` and `Tests`. |
| `FeatureMatrix`           | `FeatureMatrix`        | The pure feature-matrix leaf crate: typed view contract (`Contract`), Cargo manifest reader (`Cargo`) and knowledge fact reader (`Facts`); Maintain keeps `Derive`, `Matrix` and `Validate` adapters. |
| `WorkspaceTopology`       | `WorkspaceTopology`    | The pure workspace-topology leaf crate: package/export/tsconfig/alias collection (`Collect`), typed model (`Model`, `Contract`, `Owner`), manifest splice (`Splice`), deterministic rendering and emission (`Render`, `Emit`), drift gate (`Check`) and derivation adapter (`Domain`). |
| `Format`                  | `Format`               | The formatting pass leaf crate: the format context, rules, programs and typed reports.                                                                                                                                              |
| `Icon`                    | `Icon`                 | The SVG icon and workbench logo leaf crate: variants, SVG roles, rasterization and deterministic publication.                                                                                                                       |
| `Oracle`                  | `Oracle`               | The upstream declaration-surface leaf crate: module parsing, scans, origin sources and evidence.                                                                                                                                    |
| `Query`                   | `Query`                | The tracked identity query leaf crate: demand evaluation, tracked inputs and the exchange surface (enabled by the `Query` feature).                                                                                                 |
| `Release`                 | `Release`              | The release leaf crate: version bump, member manifests, changelog notes and release plans.                                                                                                                                          |
| `Repository`              | `Repository`           | The git repository leaf crate: work-tree reads, remote access, upkeep and integration.                                                                                                                                              |
| `Runtime`                 | `Runtime`              | The shared runtime leaf crate: the process seam, ordered/blocking pools, root resolver, shell resolver, directory walk, host label, report vocabulary and generated-file write.                                                     |
| `Dependency`              | `Dependency`           | The dependency-pin, drift and toolchain leaf crate: Cargo/extension/gitlink/upstream manifest pins, read-only projections, drift, provenance, package managers and toolchains. |
| `ServiceGraph`            | `ServiceGraph`         | The static service-graph derivation leaf crate: workbench DI, Sky/Wind service bag and Mountain Tauri state graph construction, parsing, profile reachability, validation and reporting. |
| `PerformanceDocumentation` | `PerformanceDocumentation` | The process-local documentation cache reuse counters leaf crate: `Row`, `Kind`, `Collector` and `Snapshot` over Template/Manual/CoverageMatrix cache decisions; pure counters plus one process-local mutex. |
| `TemplateCore`            | `TemplateCore`         | The shared Element template primitives leaf crate: `Stage` cache identity, `CargoConfig`/`TsconfigCheck`/`NPMrc`/`Index` Topcoat views and assets, `Render` and `Model`. |
| `Manual`                  | `Manual`               | The generated build manual leaf crate: catalog, authored Text templates, Topcoat-rendered pages, JSON index, icon publication and write/check entry points for every profile, flavor, shell and preset. |
| `Facts`                   | `Facts`                | The Maintain facts adapter leaf crate over `Generator::Facts`: `Check`, `Ensure`, `Rest`, `Read_Only`, optional Reactor `Prelude`/`Proactor`; forwards the `Reactor` feature and injects the stage-cached Rest runner. |
| `ToolsCore`               | `ToolsCore`            | The pure maintenance utilities leaf crate: `BuildConfig`, `CoverageMatrix`, `NLS`, `PruneIncremental`, `TauriConfig`, `TauriGlobalAPI` and `TauriScripts`; Maintain `Tools` keeps dispatch, `TauriSurface`, `TauriPatchBoundary` and `Derive` adapters. |
| `ConfigurationCore`       | `ConfigurationCore`    | The pure `land-config.json` schema-sections leaf crate: `Binary`, `CLI`, `Environment`, `Feature`, `Output::Format`, `Parse` and `Template`; Maintain `Configuration` keeps the `Struct` root and `Build`/`Load`/`Profile`/`Workbench` relations. |
| `PerformanceCore`         | `PerformanceCore`      | The pure performance benchmark vocabulary leaf crate: `Catalog`, `Contract`, `Evaluate`, `Model` and `Store`; Maintain `Performance` keeps `Command`, `Gate`, `Metrics` and `Trace`. |
| `Census`                  | `Census`               | The Rust tree census leaf crate: `Fn`/`By_Crate` counts over `Element`/`Substrate` crates (files, lines, tests, panic-prone tokens, raw capability attributes, Element assembly declarations). |
| `CLIEliminate`            | `CLIEliminate`         | The eliminate command's argument set and filesystem layer leaf crate: `Format`, `Process`, `Run` and `Stats`; the text transform remains in the `Eliminate` library crate. |
| `MaintainDeclaration`     | `MaintainDeclaration`  | Maintain's Element-level declarations leaf crate: `Adapter` (Store adapter row), `Assembly` (Composite assembly) and `Uses` (sealed tool doors); reached through `::MaintainDeclaration::<Module>`. |
| `DocumentationCore`       | `DocumentationCore`    | The pure documentation primitives leaf crate: `Active`, `Header`, `Policy`, `Scope`, `Tree` and `Verb`; Maintain `Documentation` keeps `Publish`, `Render`, `Run` and `Verify`. |
| `RunFallback`             | `RunFallback`          | The pure run fallback literals leaf crate: `Const`, `Flavour`, `Path`, `Port` and `Switch`; zero dependencies. |
| `RunVariable`             | `RunVariable`          | The pure run environment variable names leaf crate: the dependency, directory, level, live-reload-port, Node.js, Node.js version, profile and workbench environment variable names; zero dependencies. |
| `RunArgument`             | `RunArgument`          | The environment-driven run switches clap parser leaf crate: `Struct`; depends on `ConfigurationCore`, `RunFallback`, `RunVariable` and `clap`. |
| `RunSwitch`               | `RunSwitch`            | The pure run environment switch leaf crate: `Apply`, `Debug`, `HotReload` and `Watch`; depends on `RunFallback` and `bbtree`. |
| `RunError`                | `RunError`             | The pure development-run error leaf crate: `Enum` failure variants and `Result::Type<T>`, over `serde_json` and `thiserror`. |
| `RunRender`               | `RunRender`            | The pure run environment display leaf crate: sorted `KEY = VALUE` rendering (`Format::Fn`) with `(empty)` for empty values, over `bbtree`. |
| `RunWorkbench`            | `RunWorkbench`         | The pure run workbench leaf crate: `Fn` selects the first enabled workbench from the fixed `Names::Const` precedence list (`Browser`, `Wind`, `Mountain`, `Electron`), over `bbtree`. |
| `RunMerge`                | `RunMerge`             | The pure run environment filter and validator leaf crate: `Filter` keeps run-owned variables and `Validate` reports missing Node/workbench/port problems, over `Lexeme`, `RunWorkbench` and `bbtree`. |
| `RunProfileModel`         | `RunProfileModel`      | The pure run-profile model leaf crate: `Entry` (`name`, `description`, `workbench`, `env`, `run_config`), `Config`, `Settings` and default settings, over `RunFallback`, `bbtree` and `serde`. |
| `RunResolve`              | `RunResolve`           | The pure run environment merge leaf crate: four-layer merge (`Fn`: template defaults, shell, profile, overrides) plus `ApplyTemplateDefaults`, `MergeShellEnvironment` and `ShellVariables`, over `BuildTarget`, `Common`, `Hosted`, `RunError`, `RunFallback`, `RunProfileModel`, `RunWorkbench`, `Runtime` and `bbtree`. |
| `RunLog`                  | `RunLog`               | The pure run status-line leaf crate: `Line` and `Status` line writers (`Complete`, `Failure`, `Header`, `HotReload`, `Start`, `Success`, `Warning`, `Watch`), over `Evidential`, `Runtime` and `colored`. |
| `RunWatcher`              | `RunWatcher`           | The pure run hot-reload watcher leaf crate: polling snapshots (`Snapshot`, `Changed`, `Stamp`, `Period`, `Skip`, `Handle`), `Fn`/`Start`/`Attach`/`Candidates` over `Evidential`, `Hosted`, `RunError`, `Runtime` and `bbtree`; dev `TestSupport`. |
| `RunConfig`               | `RunConfig`            | The pure resolved run configuration leaf crate: `Struct` (`profile_name`, `workbench`, `env_vars`, switches) with `New`, `IsDebug` and `Selected`, over `RunArgument`, `RunFallback`, `RunWorkbench`, `bbtree` and `serde`. |
| `RunProfile`              | `RunProfile`           | The pure run-profile resolution leaf crate: `Apply` (merge and validation) and `Resolve` (alias, default, environment and loader), over `Hosted`, `Lexeme`, `RunError`, `RunFallback`, `RunProfileModel`, `bbtree` and `serde_json`. |
| `BuildVariable`           | `BuildVariable`        | The pure build environment-variable name leaf crate: `Build` (CargoFeatures, Compiler, Dependency), `Flavour` (Browser, Bundle, Clean, Compile, Debug, Electron, Mountain), `Identity` (Dir, Name, Prefix) and `Node` (Node, NodeVersion) variable names; zero dependencies. |
| `BuildFallback`           | `BuildFallback`        | The pure build fallback literals leaf crate: `Const` (`Element/Mountain`), `Name` (`Mountain`) and `Prefix` (`land.editor.binary`); zero dependencies. |
| `BuildTarget`             | `BuildTarget`          | The pure build target leaf crate: `Architecture`, `Current`, `Detect`, `Node` and `Supported` platform tables and host triple detection, over `Hosted`. |
| `BuildEnvironment`        | `BuildEnvironment`     | The pure bundle environment leaf crate: `Cocoon` (`CocoonTierDefine`), `Plist` (`LSEnvironment` collector) and the `LandDisable`, `LandInspect`, `LandRecord` and `LandTrace` switch variable names, over `Common`, `Evidential`, `Runtime` and `bbtree`. |
| `BuildManifest`           | `BuildManifest`        | The pure build manifest leaf crate: `Struct` deserialises the `Cargo.toml` `[package]` section, `Version` reads `package.version` and `Meta` is the nested `[package]` table; `serde` dependency. |
| `BuildError`              | `BuildError`           | The pure build error leaf crate: closed `thiserror` `Enum` of build failures, over `json5`, `plist`, `serde_json`, `thiserror`, `toml` and `toml_edit`. |
| `BuildArgument`           | `BuildArgument`        | The environment-driven build argument leaf crate: clap `Struct` parser for every build switch, over `BuildEnvironment`, `BuildFallback`, `BuildVariable` and `clap`. |
| `ValidateModel`           | `ValidateModel`        | The shared validator model leaf crate: report/severity model, option bag, read-only repository helpers and parser-backed extractors (`Report`, `Options`, `Repository`, `Parse`); Maintain's `Validate` context keeps the harness, registry, selection, incremental cache and gates. |
| `Scenario`                | `Scenario`             | The declarative scenario runner leaf crate: model, runner, adapters, fixtures, assertions and reports.                                                                                                                              |
| `Boundary`                | `Boundary`             | The maintenance-plane boundary leaf crate: forbidden token, file, dependency and cross-plane facade scans plus the Maintain boundary gate.                                                                                         |
| `TelemetryStack`          | `TelemetryStack`       | The telemetry stack leaf crate: compose stack command and verb execution.                                                                                                                                                          |
| `DecisionPolicy`          | `DecisionPolicy`       | The decision-policy derivation leaf crate: operation-class decisions, projections, derived rows and gate.                                                                                                                          |
| `Fixture`                 | `Fixture`              | The store fixture environment leaf crate: scratch stores, cosmetic transforms, poison detection and provenance checks.                                                                                                             |
| `Manifest`                | `Manifest`             | The manifest reader leaf crate: Cargo, lock and npm manifest scanning, bare text and dependency/version parsing.                                                                                                                   |
| `Mine`                    | `Mine`                 | The knowledge mining leaf crate: workflow cycle, filter, propose, rank, split, promote and triage over the Store.                                                                                                                  |
| `Plan`                    | `Plan`                 | The plan model leaf crate: typed plan selection, input, check, write and fault shapes.                                                                                                                                             |
| `Receipt`                 | `Receipt`              | The verification receipt leaf crate: observe, persist, show and write typed receipts over Resolve and Verify.                                                                                                                      |
| `Reconcile`               | `Reconcile`            | The reconciliation leaf crate: typed delta, check and show over plan and export rows.                                                                                                                                              |
| `Resolve`                 | `Resolve`              | The fact resolution leaf crate: candidate, schema, load and service resolution over typed facts.                                                                                                                                   |
| `Serve`                   | `Serve`                | The development viewer server leaf crate: MIME lookup, pathname normalization, request/response mapping and the TCP listener.                                                                                                      |
| `StateAuthority`          | `StateAuthority`       | The state-authority matrix derivation leaf crate: matrix, TypeScript projection, derived rows and gate.                                                                                                                             |
| `Transfer`                | `Transfer`             | The tree transfer leaf crate: deterministic file and repository copy plans, crawl, compare and apply.                                                                                                                              |
| `Verify`                  | `Verify`               | The verification replay leaf crate: replay, fault and report checks over recorded verification evidence.                                                                                                                           |
| `Viewer`                  | `Viewer`               | The documentation viewer leaf crate: document, publish, asset compose and Dockerfile emission.                                                                                                                                     |
| `Watch`                   | `Watch`                | The incremental watch leaf crate: debounced filesystem changes mapped to affected stages, knowledge shards and variants.                                                                                                           |

`Grammar` is a proc-macro crate with one consumer, so it lives with
[Maintain][Maintain] 💪🏻; `Intake` is a lib plus a `Feature` binary at
`Intake/Configuration/Source/Bin/Feature.rs`.

---

## Project Structure 🗺️

```text
Maintain/
├── Configuration/
│   ├── Build.rs                # Build script (Compositional, Identity, Lexeme, toml)
│   └── Source/                 # Crate root: bounded contexts, CLI, top-level modules
│       ├── Library.rs          # Schema index - declares children, re-exports nothing
│       ├── Main.rs             # Binary entry
│       ├── CLI/                # Verb.rs, Root.rs, Version.rs, Build.rs, Run/
│       ├── Build/              # Contract, Driver, Resolution, Transaction: profiles, variants, flavors, lock, Tauri, editing
│       ├── Codegen/            # Engine (All, Reconcile, Run, Verb): the dispatch declared by Codegen::Engine::Verb::Enum; generator families live in the Codegen* leaf crates
│       ├── Configuration/      # .vscode/land-config.json model
│       ├── Documentation/      # rustdoc render, verify, policy, scope, tree
│       ├── Inventory/          # Fork, Manifest, Row
│       ├── Knowledge/          # Ask, Claim, Dispatch, Reader, Reconcile and the store round trip
│       ├── Policy/             # compiled policy and defaults
│       ├── Run/                # Development server, environment merge, profiles
│       ├── Script/             # Profile, Environment, Marker, Clean, Capture, Sign, Notarize, Updater
│       ├── Template/           # Registry, model rendering (Grammar::Template!)
│       ├── Test/               # Cargo test/check wrapper and telemetry scan
│       ├── Update/             # Plan, Apply, Install, Pin, Verify, Tools, Scopes
│       ├── Code.rs             # Typed code mode of the Console
│       ├── Console.rs          # Live Console over the Knowledge store
│       ├── Debug.rs            # Diagnostic dump
│       ├── Gate.rs             # Shared-model validation gates
│       └── Lexeme.rs           # Local lexeme
├── Boundary/                   # Maintenance-plane boundary leaf crate (Check, Contract, Elements, Manifest, Report, Scan)
├── TelemetryStack/             # Telemetry stack leaf crate (Run, Verb)
├── DecisionPolicy/             # Decision-policy derivation leaf crate (Derive, Gate, Model, Policy, Render, Rows)
├── Fixture/                    # Store fixture environment leaf crate (Environment, Scratch, Cosmetic, Poison)
├── Manifest/                   # Manifest reader leaf crate (Bare, Cargo, Kind, Lock, NPM)
├── Mine/                       # Knowledge mining leaf crate (Cycle, Filter, Outcome)
├── Plan/                       # Plan model leaf crate (Check, Fault, Input, Schema, Selection, Type, Write)
├── Receipt/                    # Verification receipt leaf crate (Fault, Observe, Observed, Persist, Schema, Show, Type, Write)
├── Reconcile/                  # Reconciliation leaf crate (Delta, Fault, Fn)
├── Resolve/                    # Fact resolution leaf crate (Candidate, Fact, Fault, Fn, Load, Resolution, Schema, Service)
├── Serve/                      # Development viewer server leaf crate (Command, Launcher, MapPath, MIME, ParseArgument, Pathname, Request, Resolve, Response, Server)
├── StateAuthority/             # State-authority matrix derivation leaf crate (Library.rs)
├── Transfer/                   # Tree transfer leaf crate (Copy, File, Repository)
├── Verify/                     # Verification replay leaf crate (Fault, Fn, Replay)
├── ValidateModel/              # Shared validator model leaf crate (Report, Options, Repository, Parse)
├── Dependency/                 # Dependency-pin, drift and toolchain leaf crate (Manifest, Project, Drift, Provenance, Check, Crate_Pin, Toolchain, Package_Manager, Gitlink, Extension, Upstream)
├── ServiceGraph/               # Static service-graph derivation leaf crate (Graph, Model, Analysis, Bag, Tauri, Validate, Report, Check, Result, Facts, Profile, Derive)
├── Viewer/                     # Documentation viewer leaf crate (Document, Publish, assets)
├── Watch/                      # Incremental watch leaf crate (Apply, Environment, Port, Run, Variant, Verb)
├── Grammar/                    # Proc-macro crate (Closed_Forms!, Template!, ModuleTree!)
│   ├── Cargo.toml
│   └── Source/Library.rs
├── Generator/                  # Shared generator support leaf crate (Runtime::Error, Generator::Codegen::Engine::{Emit,Show,Table}, Generator::Codegen::Output::Eliminated, TypeCheck, Render::Template, Fact, Stage, Provenance, KnowledgeDCE, ContributionGraph)
│   ├── Cargo.toml
│   └── Source/
│       ├── Library.rs
│       ├── Lexeme.rs
│       ├── Fact.rs + Fact/{Read,Legacy}
│       ├── Render.rs + Render/Template
│       ├── Runtime.rs
│       ├── Runtime/Error.rs
│       ├── Stage.rs
│       ├── TypeCheck.rs
│       ├── Provenance.rs + Provenance/{Contract,Digest,Model}
│       ├── KnowledgeDCE.rs + KnowledgeDCE/{Contract,Digest,JSON}
│       ├── ContributionGraph.rs + ContributionGraph/Facts.rs
│       └── Codegen/
│           ├── Table.ts
│           ├── Engine.rs + Engine/{Emit,Show,Table}
│           └── Output.rs + Output/Eliminated
├── GeneratorRegistry/          # Pure generation-registry data tables leaf crate (owners, findings, overlaps, splice-allow, generators, derivations, extra artifacts, input declarations, CLI verbs)
│   ├── Cargo.toml
│   └── Source/Library.rs
├── Implementation/             # Implementation-state ledger leaf crate (Derive, Declared, Parse, Read, Record, Surface, Table)
│   ├── Cargo.toml
│   └── Source/
│       ├── Library.rs
│       ├── Lexeme.rs
│       └── Implementation/         # Derive.rs, Declared.rs, Parse.rs, Read.rs, Record.rs, Surface.rs, Table.rs and their leaf directories
├── Runtime/                    # Shared runtime leaf crate (Command, Host, Pool, Report, Root, Project, Shell, Walk)
│   ├── Cargo.toml
│   └── Source/
│       ├── Library.rs
│       ├── Lexeme.rs
│       └── Runtime/              # Library.rs declares Command, Pool, Project, Report, Root, Shell and Walk at the crate root
├── Derive/                     # Base source-derivation leaf crate (Command, Define, Diff, IPC, Registration, Relay, Table)
├── Derive*/                    # Split derivation leaf crates (Channel, DTO, Discard, Editor, FactKeys, Handler, Implementation, Reverse, Run, Runtime, SkyChannel, Track, Transport)
├── Codegen*/                   # Split code-generation leaf crates (Contract, DTO, DTOModel, DiagnosticRegistry, DirectoryFence, Endpoint, Engine, EnvironmentDescriptor, EnvironmentRegistry, Identity, LanguageFeatureSurface, MainThreadProtocol, ObjectOwnership, Output, PathLayout, Product, Protocol, Reverse, Services, SkyBridgeAdapters, Surface, Sync, TerminalRegistry, Tier, Transport, URISchemeRegistry, ValueConverters)
├── FeatureCore/                # Canonical feature and capability registry leaf crate (Model, Registry)
│   ├── Cargo.toml
│   └── Source/
│       ├── Library.rs
│       ├── Model.rs
│       └── Registry.rs
├── Format/                     # Formatting pass leaf crate (Context, Kind, Model, Outcome, Program, Rule, Target, Write)
├── Icon/                       # SVG icon and workbench logo leaf crate (Fn, Raster, Set, SVG, Variant, Workbench)
├── Oracle/                     # Upstream declaration-surface leaf crate (Build, Contract, Module, Origin, Record, Scan, Support)
├── Query/                      # Tracked identity query leaf crate (Build, Demand, Exchange, Input)
├── Release/                    # Release leaf crate (Bump, Member, Note, Plan)
├── Repository/                 # Git repository leaf crate (Gitlink, Read, RemoteAccess, Upkeep, Integration)
├── Scenario/                   # Declarative scenario runner leaf crate (Adapter, Assertion, Builtin, Command, Conformance, Fixture, Log, Model, Observer, ProductionParity, Report, Runner, Schema)
├── Knowledge/                  # Typed knowledge-database leaf crate (Database, Export, Identity, ReadOnly, Reader, Record, Scope)
│   ├── Cargo.toml
│   └── Source/
│       ├── Library.rs
│       └── Database/ + Export/ + Identity/ + ReadOnly/ + Record/ + Scope/
├── KnowledgeCore/              # Pure knowledge records and operations leaf crate (Ask, Claim, Dispatch, Duplicate, Ingest, Publish, Reconcile, Round, Workaround)
├── LanguageAssociations/       # Pure language-association tables leaf crate (Compute, Facts, Model)
├── AssetTables/                # Pure static-asset tables leaf crate (Compute, Facts, Model)
├── ContributionGraph/          # Pure contribution-graph leaf crate (Facts, Model)
├── VerificationMatrix/         # Pure verification-matrix leaf crate (Evaluate, Model, Registry, Render)
├── FeatureMatrix/              # Pure feature-matrix leaf crate (Cargo, Contract, Facts)
├── WorkspaceTopology/          # Pure workspace-topology leaf crate (Check, Collect, Contract, Domain, Emit, Model, Owner, Render, Splice, Tests)
├── PerformanceDocumentation/   # Process-local documentation cache reuse counters leaf crate (Row, Kind, Collector, Snapshot)
├── TemplateCore/               # Shared Element template primitives leaf crate (Stage, CargoConfig, TsconfigCheck, NPMrc, Index, Render, Model + assets)
├── Manual/                     # Generated build manual leaf crate (Catalog, Text, Render, JSON, Write, Model, Pages, Paths, Run)
├── Facts/                      # Maintain facts adapter leaf crate (Check, Ensure, Prelude, Proactor, Read_Only, Rest)
├── ToolsCore/                  # Pure maintenance utilities leaf crate (BuildConfig, CoverageMatrix, NLS, PruneIncremental, TauriConfig, TauriGlobalAPI, TauriScripts)
├── ConfigurationCore/          # Pure land-config.json schema-sections leaf crate (Binary, CLI, Environment, Feature, Output::Format, Parse, Template)
├── PerformanceCore/            # Pure performance benchmark vocabulary leaf crate (Catalog, Contract, Evaluate, Model, Store)
├── Census/                     # Rust tree census leaf crate (By_Crate, Fn, Report, Walk; Library, Lexeme)
├── CLIEliminate/               # Eliminate command argument set and filesystem leaf crate (Format, Process, Run, Stats)
├── MaintainDeclaration/        # Maintain Element-level declarations leaf crate (Adapter, Assembly, Uses)
├── DocumentationCore/          # Pure documentation primitives leaf crate (Active, Header, Policy, Scope, Tree, Verb)
├── RunFallback/                # Pure run fallback literals leaf crate (Const, Flavour, Path, Port, Switch)
├── RunVariable/                # Pure run environment variable names leaf crate (Dependency, Dir, Level, LiveReloadPort, Node, NodeVersion, Profile, Workbench)
├── RunArgument/                # Environment-driven run switches clap parser leaf crate (Struct)
├── RunSwitch/                  # Pure run environment switch leaf crate (Apply, Debug, HotReload, Watch)
├── RunError/                   # Pure development-run error leaf crate (Enum, Result::Type)
├── RunRender/                  # Pure run environment display leaf crate (Format)
├── RunWorkbench/               # Pure run workbench leaf crate (Fn, Names)
├── RunMerge/                   # Pure run environment filter and validator leaf crate (Filter, Validate)
├── RunProfileModel/            # Pure run-profile model leaf crate (Entry, Config, Settings)
├── RunResolve/                 # Pure run environment merge leaf crate (ApplyTemplateDefaults, MergeShellEnvironment, ShellVariables)
├── RunLog/                     # Pure run status-line leaf crate (Line, Status)
├── RunWatcher/                 # Pure run hot-reload watcher leaf crate (Changed, Handle, Period, Skip, Snapshot, Stamp)
├── RunConfig/                  # Pure resolved run configuration leaf crate (IsDebug, New, Selected)
├── RunProfile/                 # Pure run-profile resolution leaf crate (Apply, Resolve)
├── BuildVariable/              # Pure build environment-variable name leaf crate (Build, Flavour, Identity, Node)
├── BuildFallback/              # Pure build fallback literals leaf crate (Const, Name, Prefix)
├── BuildTarget/                # Pure build target leaf crate (Architecture, Current, Detect, Node, Supported)
├── BuildEnvironment/           # Pure bundle environment leaf crate (Cocoon, Plist + switch variable names)
├── BuildManifest/              # Pure build manifest leaf crate ([package] version reader)
├── BuildError/                 # Pure build error leaf crate (Enum)
├── BuildArgument/              # Environment-driven build argument leaf crate (clap Struct)
├── Intake/                     # Typed construction exchange (lib + Feature bin)
│   ├── Cargo.toml
│   └── Configuration/Source/
│       ├── Library.rs
│       ├── Feature.rs
│       └── Bin/Feature.rs
├── Model/                      # Changes.md, Features.md, Reductions.md
├── Source/
│   └── Template.rs             # The template source rendered by Grammar::Template!
├── Test/                       # Assembly, Boundary, Census, DispatchRoutes, DTOManifest, Export, Gate, GenerationEffect, Icon, Infer, Oracle, RelayTable, Report, Reverse, Static, Substitute, TypeScript, TypeScriptValidation; Build/, Codegen/, Documentation/, Format/, Identity/, Knowledge/, Repository/ and the remaining suite subdirectories
├── Documentation/              # GitHub/ (Architecture.md, DeepDive.md, README.md) and Rust/doc
├── Cargo.toml
└── README.md
```

---

## In the Land Project 🔌

[**Maintain**][Maintain] 💪🏻 is the maintenance layer of the [**Land**][Land] 🏞️
Code Editor. It reads the [`Land`][Land] 🏞️ tree, resolves the policy, keeps the
repositories and manifests, runs the generators and renderers, guards the shared
models, and keeps the knowledge store so every maintenance act has one address
and one spelling.

[**Maintain**][Maintain] 💪🏻 sits alongside the Elements it maintains - it enters
each Element through `Documentation`, `Template`, `Policy`, `Format` and
`Census`, and it builds and runs [**Mountain**][Mountain] ⛰️ from profiles.

### Integration 🔗

| Consumer                    | How [Maintain][Maintain] 💪🏻 is Used                                                                                                                                               |
| --------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [**Land**][Land] 🏞️         | The Land root `package.json` scripts `Format` and `Update` call `Maintain Format` and `Maintain Update`. `pnpm run Format` and `pnpm run Update` use the same PascalCase surface. |
| **Elements** 🧩             | Each Element's `Documentation`, `Template`, `Policy` and `Format` passes are driven from here; `Census` counts them.                                                              |
| [**Mountain**][Mountain] ⛰️ | `Build` and `Run` read the profile, resolve it, invoke the configuration-driven build and start the development server.                                                           |
| **Factory** 🏭              | `Manifest` reads and validates a Factory expansion manifest, its record count and digest.                                                                                         |
| **Store** 🗄️                | [Maintain][Maintain] 💪🏻 keeps the verbs; the table names live below every Element so an Element polls the same tables.                                                            |
| **Console** 🖥️              | `Console` and `Code` query and advance the Knowledge store live as you develop.                                                                                                   |
| **Composite** 🧱            | `Catalogue` and `Assembly` validate the catalogue addresses and the Element assembly declarations.                                                                                |
| **Intake** 📥               | The typed construction exchange an Element build uses to ask [Maintain][Maintain] 💪🏻 for construction records.                                                                    |

### Naming Authority 🧭

Internal spelling is **PascalCase** everywhere: verbs, long flags, value enums,
modules, files and exports. External contracts are pinned, not renamed:

- `.vscode/land-config.json` keys keep their shipped spelling
- environment variables keep their shipped spelling
- external tool arguments (`cargo`, `prettier`, `git`, `pnpm`) keep theirs
- file paths on disk keep theirs
- `--By-Crate` is the one hyphenated long flag

### The Address Rule 📏

Every definition has one file and one address:
`Configuration/Source/<Context>/<Operation>/<Relation...>/Subject.rs`. The
export names the kind (`Fn`, `Struct`, `Enum`, `Const`, `Trait`, `Type`) and the
`//!` doc states the contract, why it exists and what it refuses. `Library.rs`
is a schema index: it declares its children and re-exports nothing, so a caller
names the leaf instead of importing a facade. A file with two definitions, or a
re-export at any visibility, is refused.

### Scripts 📜

[Maintain][Maintain] 💪🏻 ships no `.sh` scripts. Each Element keeps its own
build/smoke scripts (`prepublishOnly.sh`, and `Run.sh` where present), alongside
`Element/Common/Source/RestBinary.source`, `Element/Vine/Test/Run.sh` and
`Element/Mountain/Configuration/Source/Environment/Runtime/Terminal/ZSHrc.template`.

### Telemetry 📡

Telemetry is OTLP-only and opt-in for development. `.env.Land.Telemetry` sets
`Pipe=http://127.0.0.1:4318`, `Emit=false`, `Capture=false`, `Trace=` (empty)
and `Record=0`; code fallback defaults are `Emit=true`, `Capture=true` and
`Trace=all`. `Record` gates [Mountain][Mountain] ⛰️'s dev-log file sink, not an
OTLP payload mirror. `Dev` prints the records captured by the development
telemetry ring, and `Test --Telemetry` scans built output for forbidden
telemetry symbols. Span timestamps are Unix-epoch nanoseconds.

---

## Getting Started 🚀

### Prerequisites 📦

- **Rust** 1.85.0 or later (edition 2024; the workspace pins the toolchain with
  `rustfmt`, `clippy` and `rust-src`)
- **git** for the `Repository` operations and `git2`-backed checks
- **Node.js** and **pnpm** for the `Prettier` pass and `TypeCheck`
- **cargo** for the `Test` wrapper and the `Build` profiles

### Build 📦

```bash
cd Element/Maintain
cargo build -p Maintain
cargo build -p Grammar   # proc macros
cargo build -p Intake    # typed construction exchange + Feature bin
```

### Test 🧪

```bash
# Run the Maintain test suite
cargo test -p Maintain

# Run the named integration suites
cargo test -p Maintain --test Assembly
cargo test -p Maintain --test Boundary
cargo test -p Maintain --test Gate
cargo test -p Maintain --test Census
cargo test -p Maintain --test Repository
cargo test -p Maintain --test Rebase
cargo test -p Maintain --test Absorb
cargo test -p Maintain --test Derivation
cargo test -p Maintain --test Knowledge
cargo test -p Maintain --test Documentation
cargo test -p Maintain --test RelayTable
cargo test -p Maintain --test DispatchRoutes
cargo test -p Maintain --test Reverse
cargo test -p Maintain --test Icon
cargo test -p Maintain --test TypeScript

# RelayTable validates Cocoon Relay's 570-entry MethodTable (565 upstream +
# 5 explicit legacy rows) against the generated MainThreadProtocol
# (86 shapes with methods / 565 methods) and the Mountain wire vocabulary
# (5 known unresolved legacy keys)

# Run with logging
RUST_LOG=debug cargo test
```

> [!NOTE] Generated tables and `Target/` are outputs: rerun
> `Maintain Codegen Sync` and the suites above after changing a generator. The
> full target list is declared in `Cargo.toml`.

### CLI 📟

Run these from `Element/Maintain`.

```sh
# print the resolved policy
cargo run -p Maintain -- Policy

# list the manifests the policy lets the update pass see
cargo run -p Maintain -- Scopes

# inspect or repair the tree's repositories
cargo run -p Maintain -- Repository Status
cargo run -p Maintain -- Repository Rebase

# plan the dependency update without writing anything
cargo run -p Maintain -- Update --Mode Outdated --Ecosystem Cargo --DryRun

# format the tree; print the per-pass counts and change nothing
cargo run -p Maintain -- Format --DryRun

# run one generator over the tree
cargo run -p Maintain -- Codegen Product --Check

# render every Element's exported template into its Markdown index
cargo run -p Maintain -- Template --Check

# generate or verify the per-build manual and icon sets
cargo run -p Maintain -- Manual
cargo run -p Maintain -- Manual --Check

# render the app icon set for a flavor
# (the default output is Element/Mountain/Target/Icon/<key> under the Land root)
cargo run -p Maintain -- Icon --Flavor RustOnly
cargo run -p Maintain -- Icon --Flavor NodeFirst

# verify the checked-in baseline icons against the SVG source
cargo run -p Maintain -- Icon --Check

# build or verify the rustdoc tree of every Element
cargo run -p Maintain -- Documentation Verify --Only Maintain

# run an environment or release script
cargo run -p Maintain -- Script Environment --Action Validate

# plan a release from a range
cargo run -p Maintain -- Release --Version 1.2.0 --From v1.1.0 --To Current --DryRun

# run the shared-model gates
cargo run -p Maintain -- Gate

# print the portable relative performance benchmark catalog
cargo run -p Maintain -- Performance --Plan

# evaluate recorded traces against the accepted baseline and fail only on meaningful regressions
cargo run -p Maintain -- Performance --Sample build.warm=Target/performance/build-warm.jsonl --Check

# record packaged startup phase samples from a collected OTLP trace payload and the Mountain dev log
cargo run -p Maintain -- Performance --Sample startup.phase.prelude=Target/performance/mountain-otlp.json --Sample startup.mountain-log=Target/performance/Mountain.dev.log --Check

# count the tree, per Element and Substrate crate
cargo run -p Maintain -- Census --By-Crate --Out Target/Census.json

# validate Maintain's own assembly and print its graph counts
cargo run -p Maintain -- Assembly

# build the debug-mountain profile
cargo run -p Maintain -- Build --Profile debug-mountain

# build one shell variant with flavor overlays
cargo run -p Maintain -- Build --Variant Mountain --Flavor RustOnly

# start the development server
cargo run -p Maintain -- Run --Profile debug-mountain

# inline single-use bindings in one tree
cargo run -p Maintain -- Eliminate --Path ./Source --Glob '**/*.rs' --DryRun

# type-check a TypeScript file with the tsrs compiler library
cargo run -p Maintain -- TypeCheck --Path ./CodegenIdentity/Source/ProductIdentity.ts

# fill the knowledge store, then poll what was published
cargo run -p Maintain -- Knowledge --Ingest ./Fact.json
cargo run -p Maintain -- Ask --Element Maintain --Kind Tree
```

The Land root `package.json` scripts `Format` and `Update` call
`Maintain Format` and `Maintain Update`. `pnpm run Format` and `pnpm run Update`
use the same PascalCase surface.

### As a Library 📦

```rust
use Maintain::Census;

// Count Rust files, lines, tests and panic-prone tokens in one tree
let Report = Census::Fn::Fn(std::path::Path::new("Element"))?;

println!(
    "files={} lines={} tests={}",
    Report.Files, Report.Lines, Report.Tests
);
```

```rust
use Maintain::Gate;

// Run the shared-model gates and report pass/fail
for Outcome in Gate::Fn() {
    println!("{} {} {}", Outcome.Name, Outcome.Passed, Outcome.Detail);
}
```

### Key Dependencies 🧩

| Crate                                                    | Purpose                                                                                                |
| -------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| `clap`                                                   | CLI parsing for the [`Maintain`][Maintain] 💪🏻 binary                                                   |
| `serde`, `serde_json`, `schemars`                        | Canonical JSON rows and reports                                                                        |
| `syn`, `quote`, `proc-macro2`                            | The emitted Rust source and the `Eliminate` inliner's Rust pass                                        |
| `Syntactic`                                              | The shared parser layer (OXC/tsrs/lightningcss facades) [Maintain][Maintain] 💪🏻 consumes               |
| `redb`, `bbtree`, `Store`                                | The knowledge store tables and the Console/Query features                                              |
| `Runtime`                                                | Parallel passes over the tree (`Runtime` owns the crossbeam-deque walk; `Receipt` owns the rayon pool) |
| `walkdir`, `prun`, `regex`                               | Tree traversal, ignore rules and pattern matching                                                      |
| `toml`, `toml_edit`, `json5`, `plist`                    | Manifest editing and plist output                                                                      |
| `Grammar`                                                | [Maintain][Maintain] 💪🏻's proc macros                                                                  |
| `Evidential`, `Console`                                  | The shared tab grammar and the Console telemetry pipe                                                  |
| `Lexeme`, `Composite`                                    | Workspace substrates and the catalogue                                                                 |
| `Constructive`, `Projective`, `Factory`, `Pulse`         | Workspace construction, projection, expansion and pulse types                                          |
| `Eliminate`                                              | The shared single-use inliner library                                                                  |
| `Hosted`                                                 | Canonical builders for text, lines, Markdown, JSON, hex and Rust/TS emission                           |
| `Compile`, `Compositional`                               | The TypeScript template compiler and build composition                                                 |
| [`Rest`][Rest] ⛱️, `Lower`, `Identity`                   | [Rest][Rest] fact reflection, lowering and identity                                                    |
| `DocumentationCore`                                      | Pure documentation primitives leaf crate                                                               |
| `LanguageAssociations`                                   | Pure language-association tables leaf crate (Hosted, Store, bbtree, serde, serde_json)                 |
| `AssetTables`                                            | Pure static-asset tables leaf crate (Common, Hosted, Icon, Store, bbtree, serde, serde_json)           |
| `ContributionGraph`                                      | Pure contribution-graph leaf crate (Common, Generator, Hosted, Store, serde, serde_json)               |
| `VerificationMatrix`                                     | Pure verification-matrix leaf crate (GeneratorRegistry, bbtree, serde, serde_json)                     |
| `FeatureMatrix`                                          | Pure feature-matrix leaf crate (Hosted, Store, bbtree, serde_json, toml)                               |
| `WorkspaceTopology`                                      | Pure workspace-topology leaf crate (Hosted, bbtree, serde_json, toml)                                  |
| `MaintainDeclaration`                                    | Maintain Element-level declarations leaf crate                                                         |
| `CLIEliminate`                                           | Eliminate command argument/filesystem leaf crate (globset)                                             |
| `Census`                                                 | Pure Rust tree census leaf crate                                                                       |
| `PerformanceCore`                                        | Pure performance benchmark vocabulary leaf crate                                                       |
| `ConfigurationCore`                                      | Pure `land-config.json` schema sections leaf crate                                                     |
| `RunFallback`                                            | Pure run fallback literals leaf crate (zero dependencies)                                              |
| `RunArgument`                                            | Clap run switches parser leaf crate (ConfigurationCore, RunFallback, RunVariable)                      |
| `RunSwitch`                                              | Pure run environment switch leaf crate (RunFallback, bbtree)                                           |
| `RunWorkbench`                                           | Pure run enabled-workbench selection leaf crate (bbtree)                                               |
| `RunMerge`                                               | Pure run environment filter and validator leaf crate (Lexeme, RunWorkbench, bbtree)                    |
| `RunProfileModel`                                        | Pure run-profile model leaf crate (RunFallback, bbtree, serde)                                         |
| `RunResolve`                                             | Pure run environment four-layer merge leaf crate (9 deps)                                              |
| `RunLog`                                                 | Pure run status-line leaf crate (Evidential, Runtime, colored)                                         |
| `RunWatcher`                                             | Pure run hot-reload polling watcher leaf crate (Evidential, Hosted, RunError, Runtime)                 |
| `RunConfig`                                              | Pure resolved run configuration leaf crate (RunArgument, RunFallback, RunWorkbench, bbtree, serde)     |
| `RunProfile`                                             | Pure run-profile resolution leaf crate (Hosted, Lexeme, RunError, RunFallback, RunProfileModel)        |
| `RunError`                                               | Pure development-run error leaf crate (serde_json, thiserror)                                          |
| `BuildTarget`                                            | Pure build target platform table/detection leaf crate (Hosted)                                         |
| `BuildEnvironment`                                       | Pure bundle environment leaf crate (Common, Evidential, Runtime, bbtree)                               |
| `BuildManifest`                                          | Pure build manifest [package] version leaf crate (serde)                                               |
| `BuildError`                                             | Pure build error leaf crate (json5, plist, serde_json, thiserror, toml, toml_edit)                     |
| `BuildArgument`                                          | Clap build switches parser leaf crate (BuildEnvironment, BuildFallback, BuildVariable)                 |
| `Codegen*`, `Derive*`, `Boundary`..`Watch` (leaf crates) | Split leaf workspace crates owning the build, validate, tools, derive and codegen contexts             |

---

## Compatibility 🔌

[Maintain][Maintain] 💪🏻 is designed to be compatible with:

| Target                      | Integration                                                                                                               |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| [**Land**][Land] 🏞️         | The Land root `package.json` scripts `Format` and `Update` call the same PascalCase surface.                              |
| **Elements** 🧩             | `Documentation`, `Template`, `Policy`, `Format` and `Census` enter each Element through the same address grammar.         |
| [**Mountain**][Mountain] ⛰️ | `Build` and `Run` resolve the profile, invoke the configuration-driven build and start the development server.            |
| **Factory** 🏭              | `Manifest` reads and validates a Factory expansion manifest, its record count and digest.                                 |
| **Store** 🗄️                | The table names live below every Element so an Element polls the same tables [Maintain][Maintain] 💪🏻 keeps the verbs for. |
| **Console** 🖥️              | `Console` and `Code` query and advance the Knowledge store live.                                                          |
| **Composite** 🧱            | `Catalogue` and `Assembly` validate the catalogue addresses and the Element assembly declarations.                        |
| **Intake** 📥               | The typed construction exchange between an Element build and [Maintain][Maintain] 💪🏻.                                     |

---

## API Reference 📖

- **[Rust API Documentation](https://rust.documentation.maintain.editor.land/)** 📖
- [Architecture](https://github.com/CodeEditorLand/Maintain/tree/Current/Documentation/GitHub/Architecture.md) -
  bounded contexts, the address grammar and the CLI surface
- [Deep Dive](https://github.com/CodeEditorLand/Maintain/tree/Current/Documentation/GitHub/DeepDive.md) -
  in-depth technical details

---

## Related Documentation 📖

- [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md) -
  complete documentation index
- [CHANGELOG](https://github.com/CodeEditorLand/Maintain/tree/Current/CHANGELOG.md) -
  version history
- [**Mountain**][Mountain] ⛰️ - main application process -
  [GitHub](https://github.com/CodeEditorLand/Mountain)
- **Composite** 🧱 - shared catalogue and assembly model -
  [GitHub](https://github.com/CodeEditorLand/Composite)
- **Factory** 🏭 - expansion manifests -
  [GitHub](https://github.com/CodeEditorLand/Factory)
- **Store** 🗄️ - shared store schema -
  [GitHub](https://github.com/CodeEditorLand/Store)
- **Console** 🖥️ - shared Console capability -
  [GitHub](https://github.com/CodeEditorLand/Console)

---

## License ⚖️

This project is released into the public domain under the **Creative Commons CC0
Universal** license. You are free to use, modify, distribute, and build upon
this work for any purpose, without any restrictions. For the full legal text,
see the
[`LICENSE`](https://github.com/CodeEditorLand/Maintain/tree/Current/LICENSE)
file.

---

## Changelog 📜

Stay updated with our progress! See
[`CHANGELOG.md`](https://github.com/CodeEditorLand/Maintain/tree/Current/CHANGELOG.md)
for a history of changes.

---

## Funding & Acknowledgements 🙏🏻

[**Land**][Land] 🏞️ is proud to be an open-source endeavor. Our journey is
significantly supported by the organizations and projects that believe in the
future of open-source software.

This project is funded through
[NGI0 Commons Fund](https://NLnet.NL/commonsfund), a fund established by
[NLnet](https://NLnet.NL) with financial support from the European Commission's
[Next Generation Internet](https://ngi.eu) program. Learn more at the
[NLnet project page](https://NLnet.NL/project/Land).

<table>
	<thead>
		<tr>
			<th align="left">
				<strong>
					Land
				</strong>
			</th>
			<th align="left">
				<strong>
					PlayForm
				</strong>
			</th>
			<th align="left">
				<strong>
					NLnet
				</strong>
			</th>
			<th align="left">
				<strong>
					NGI0 Commons Fund
				</strong>
			</th>
		</tr>
	</thead>
	<tbody>
		<tr>
			<td align="left" valign="middle">
				<a href="https://editor.land">
					<img width="60" src="https://raw.githubusercontent.com/CodeEditorLand/Asset/refs/heads/Current/Logo/Land.svg" alt="Land" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://PlayForm.Cloud">
					<img width="76" src="https://raw.githubusercontent.com/PlayForm/Asset/refs/heads/Current/Logo/PlayForm.svg" alt="PlayForm" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL">
					<img width="240" src="https://NLnet.NL/logo/banner.svg" alt="NLnet" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL/commonsfund">
					<img width="240" src="https://NLnet.NL/image/logos/NGI0CommonsFund_tag_black_mono.svg" alt="NGI0 Commons Fund" />
				</a>
			</td>
		</tr>
	</tbody>
</table>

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
