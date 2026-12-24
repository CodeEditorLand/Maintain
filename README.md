# **Maintain**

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

The Maintenance Toolkit for `Land` 💪🏻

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

## Overview 📋

**Maintain** is the single Rust entry point for **Land** maintenance. It owns
the dependency policy, the repositories, the manifests, the dependency update,
format, codegen, documentation, template, derivation, script, release,
integration, inventory, test, transfer, debug, build, run, knowledge and
eliminate passes.

Maintain keeps the **Land** monorepo healthy. It reads the policy, plans
dependency updates, repairs repositories and formats the tree.

It also renders the Element indexes, builds the documentation, plans releases
and guards the shared models. Every Element and the editor build from the tree
it keeps consistent.

**Plane / Owner** - Maintain is the **Maintenance** plane, owner `Maintain`. It
acts on product repositories, manifests and maintenance outputs. It never reads
`Research/Keys` or Water/Route ledgers, and it carries no driver/Water
dependency. `Maintain::Boundary::Check::Fn` (reported as the `MaintainBoundary`
gate) enforces the boundary, and `Test/Boundary.rs` pins it.

The source tree is **atomic**: one independent definition per file, addressed by
`Configuration/Source/<Context>/<Operation>/<Relation...>/Subject.rs`. The kind
is named by the export (`Fn`, `Struct`, `Enum`, `Const`, `Trait`, `Type`).
`Configuration/Source/Library.rs` is a schema index: it declares its children
and re-exports nothing, so a caller names the leaf (`Policy::Defaults::Fn`,
`Census::Fn`). The path grammar and the `//!` module docs are the architecture.

Every command, long flag and value-enum spelling is **PascalCase**. One clap
`Enum` (`CLI::Verb`) is matched exhaustively by one dispatcher (`CLI::Run::Fn`),
so a verb cannot be added to the parser and forgotten.

**Maintain is engineered to:**

1. **Own the Policy** - Read the compiled policy once and list the manifests it
   lets the pass see. Drive the update plan from it (`Policy`, `Update`).
2. **Keep the Tree** - Inspect and repair the git repositories and format every
   language pass. Copy trees and run the cargo test/check wrapper (`Repository`,
   `Format`, `Transfer`, `Test`).
3. **Generate and Render** - Run the code generators and render every Element's
   exported template into its Markdown index. Build or verify the rustdoc tree,
   and project upstream modules into the behavioural IR (`Codegen`, `Template`,
   `Documentation`, `Derive`).
4. **Guard the Shared Models** - Run the re-runnable checks over the shared
   models and count the tree. Parse and validate assembly, graph, manifest,
   cell, provider, material, activation, receipt and invocation files (`Gate`,
   `Assembly`, `Census`, `Catalogue`).
5. **Read and Reconcile** - Fill the knowledge store from facts, freeze a plan
   and record a receipt. Compare plan against receipt, rank the services a fact
   declares and drive the live Console (`Knowledge`, `Plan`, `Receipt`,
   `Reconcile`, `Resolve`, `Console`, `Mine`).
6. **Build and Run** - Run the configuration-driven build and development server
   from profiles, and inline single-use `let` bindings. Run the inference and
   substitution procedures (`Build`, `Run`, `Eliminate`, `Infer`, `Substitute`).

---

## Key Features 💪🏻

- **One Verb Enum.**

    `Configuration/Source/CLI/Verb.rs` declares every verb, each with its
    command spelling written out. Every flag is declared PascalCase, so a clap
    upgrade cannot rename the surface. `CLI::Run::Fn` matches the enum
    exhaustively and invents nothing.

- **Atomic Source Tree.**

    Every definition lives in one file addressed
    `Configuration/Source/<Context>/<Operation>/<Relation...>/Subject.rs`. The
    export names the kind and the `//!` doc states the contract, what it refuses
    and why it exists. `Library.rs` holds only declarations.

- **Policy and Update.**

    `Policy` prints the resolved policy and its compiled defaults. `Update`
    plans, applies or inspects dependency updates across ecosystems, with
    `--DryRun`, `--Mode` and `--Ecosystem`. `Scopes` lists the manifests the
    policy lets the pass see.

- **Repository Operations.**

    `Repository` dispatches one closed operation over the whole tree. The
    operations include `Status`, `Hooks`, `Init`, `Modules`, `License`, `Reset`,
    `Identity`, `Setting`, `Merge`, `Rebase`, `Pin`, `Default`, `Rename`,
    `Sync`, `Configure`, `Transport`, `Origin`, `Advance`, `Branch`, `Absorb`,
    `Garbage`, `CommitGraph`, `PruneRemote` and `Save`. `Rebase` brings every
    `Integration` up to its `Current` without writing `Current`.

- **Format Passes.**

    `Format` runs the tree passes: `Shell`, `Rust`, `Prettier`, `Python` and
    `Markdown`. It also handles line endings and Markdown tables. It prints
    per-pass counts and changes nothing under `--DryRun`.

- **Codegen.**

    `Codegen` runs one generator over the tree: `Product`, `Identity`, `Sync`,
    `Contract`, `Reconcile`, `Tier`, `SwallowRules`, `Reverse`, `Services`,
    `Transport` or `DTO`. Every TypeScript output is rendered by the OXC
    TypeScript machine (parse, OXC codegen, round-trip, tsrs gate) from typed
    `Syntactic::TypeScript::Model` values or OXC-parsed authored text, never by
    a hand-written printer. `Reverse` renders
    `Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts` from the Reverse
    Phase 1a derivation (the policy's authored tables, Rest proxies/schemas and
    the sender scan; 688 rows: 347 notifications, 341 requests, 684 distinct
    keys). `Services` renders the Sky bridge `Services.d.ts` from
    `Element/Sky/Model/Services.json`. `Transport` renders the Rust and
    TypeScript transport manifest tables (2121 entries, 266 channels, 717
    classified rows). `DTO` renders the 26 Common DTO families (207 declared
    names, 52 outputs: 26 Sky `.d.ts` and 26 Mountain `.rs`; classification
    Mapped 22 / Pending 61 / Allow 26 = 109 Mountain serde derive sites). The
    generator registry is `Element/Maintain/Model/Generation.json` (31
    generators, 87 outputs: 4 `Registered`, 1 `Migrated`, 26 `Legacy`); Exchange
    projects it into `Element/Exchange/Configuration/Generated/Generation.json`.
    It supports `--DryRun` and `--Check`.

- **Template Rendering.**

    `Template` renders every Element's exported template into its Markdown index
    through `Grammar::Template!`. It also projects the shared `.npmrc` and
    `.cargo/config.toml` blocks across the root and Elements. It supports
    `--DryRun`, `--Check` and `--Out`. Template source lives in sibling assets
    (`Template/CargoConfig/{Head,Tail}.toml`, `Template/NPMrc/Source.npmrc`,
    `Template/Index/Heading.md`, `Template/TsconfigCheck/Source.json.template`).
    The Rust modules only parse, substitute variables, lay out and render.

- **Documentation Tree.**

    `Documentation` builds or verifies the rustdoc tree of every Element
    (`Render`, `Verify`). `--Only` restricts the scope.

- **Derivation.**

    `Derive` projects one upstream module into the behavioural IR a consumer
    reads. It takes a source, revision and dependency set, and writes an output
    tree.

- **Scripts and Release.**

    `Script` runs one environment or release script over the tree (`Profile`,
    `Environment`, `Marker`, `Clean`, `Capture`, `Sign`, `Notarize`, `Updater`).
    `Sign`, `Notarize` and `Updater` are the distribution verbs (host signing,
    macOS notarization/staple and updater signing plus `latest.json`); `Action`
    lists, shows or validates them (`List`, `Show`, `Validate`, `Workbenches`,
    `Features`). The host release order, updater environment variables and the
    explicit cryptographic limits (the script verifies each `.sig` is a minisign
    box whose key id matches `pubkey` before manifest/publish, but does not
    perform the Ed25519 verification; Tauri verifies at install time) are
    documented in `Documentation/GitHub/Building.md` under "Release workflow".
    Windows signing accepts a certificate file (`certificate`) or a
    certificate-store thumbprint (`thumbprint`); macOS notarization accepts
    Apple-ID or App Store Connect API-key (`key_path`/`key_id`/`issuer`)
    credentials. `Release` plans or writes a release: the version, its crates
    and its notes, from a `--From`/`--To` range.

- **Knowledge Store.**

    `Knowledge` fills the store from a fact or shows what it holds. `Place`,
    `Pages`, `Workaround`, `Claim`, `Publish` and `Ask` declare placements,
    publish artefacts and poll what was published. `Duplicates`, `Tick`,
    `Dispatch` and `Resolve` report duplicate digests, run the automaton,
    dispatch producer builds and rank services. `Plan`, `Receipt`, `Verify` and
    `Reconcile` freeze a plan, record and compare receipts.

- **Mined Motifs.**

    `Explore` and `Review` run one loop round and print the review worklist.
    `Mine` runs one miner round over the assembly port, and `Eval` evaluates a
    held-out split. `Triage` and `Ignore` triage unclaimed motifs and record
    ignore decisions. `Promote` promotes admitted candidates, and `Corpus`
    exports recorded Console sessions as redacted JSONL.

- **Live Console.**

    `Console` is a live Console over the Knowledge store: query facts, rails and
    machines, insert machines and advance reducers as you develop. `Code` is the
    typed code mode of the same Console. `Uses` seals the doors for tools the
    Console declares a need for.

- **Shared-Model Gates.**

    `Gate` runs the re-runnable checks over the shared models plus the shell
    decision checks (`ShellAllowlist`, `ShellShebang`, `ShellInvocation`) over
    the Element/Substrate tree. `MountainEffectClaimsCheck` byte-compares the
    committed `Generated/Rest/EffectClaims.rs` with a fresh
    `Rest::Fact::Upstream::EffectClaims::Fn::Fn` reflection rendered through
    `Build::Transaction::Mountain::Fact::EffectClaims::Fn`, and `TrackModelCheck` compares the
    committed `Generated/Rest/TrackModel.rs` with a fresh `Lower::Track`
    derivation. It reports pass/fail. `Catalogue` prints every
    Division/Operation address in the `Composite` catalogue. `Assembly` and
    `Graph` parse, validate and digest an assembly or graph file, or Maintain's
    own when `--Path` is absent.

- **Tree Census.**

    `Census` counts Rust files, lines, tests and panic-prone tokens. It writes a
    report with `--Out` and reports per Element/Shared crate with `--By-Crate`.

- **Type-Check and Parse.**

    `TypeCheck` type-checks a TypeScript file or project with the `tsrs`
    compiler library (`--Fast`, `--SkipLibCheck`). `Parse` summarises one source
    file's declarations and imports.

- **Configuration-Driven Build and Run.**

    `Build` and `Run` read the profile from `.vscode/land-config.json` and the
    configuration CLI. The configuration covers profiles, workbench, node
    version, environment, dependency, TOML/JSON/plist editing, the Rhai engine
    and target detection. `Build` resolves, lists, shows and validates profiles;
    the canonical route record defines 39 build profiles mapped onto 23 Mountain
    presets (including `oxc-bundle` and `swc-bundle`).

- **AST Inliner.**

    `Eliminate` inlines single-use Rust and TypeScript bindings. The text
    transform is the `Eliminate` library crate (`Eliminate::Stage::Source::Fn`), so an
    emitter can inline its own output before writing. Maintain adds the
    filesystem layer (`--Path`, `--Glob`, `--DryRun`, `--MaxSize`,
    `--Reformat`).

- **Procedures.**

    `Infer` runs the inference procedure (`Procedure/Infer`) or prints its plan.
    `Substitute` runs the substitution procedure (`Procedure/Substitute`) for
    one service. `Legacy` runs the environment-driven legacy build path.

---

## Core Architecture Principles 🏗️

| Principle                       | Description                                                                                                                                                                         | Key Components                 |
| ------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------ |
| **Path Is The Address**         | One independent definition per file at `Configuration/Source/<Context>/<Operation>/<Relation...>/Subject.rs`; the export names the kind, the `//!` doc names the contract.          | `Library`, every context       |
| **PascalCase Surface**          | Every verb, long flag and value-enum spelling is written out PascalCase; a lowercase flag or a derived `rename_all` is refused.                                                     | `CLI::Verb`, `CLI::Root`       |
| **One Enum, One Dispatcher**    | `CLI::Verb::Enum` is the only verb list and `CLI::Run::Fn` matches it exhaustively, so a verb cannot be parsed and then forgotten.                                                  | `CLI`, `Runtime`               |
| **Library Is A Schema Index**   | `Library.rs` declares its children and re-exports nothing, so the module graph stays readable as the address grammar the tree implements.                                           | `Library`                      |
| **Typed Construction Exchange** | `Intake` is the typed request/reply/record exchange between an Element build and Maintain; the table names live below every Element in `Store` so an Element polls the same tables. | `Intake`, `Knowledge`, `Store` |
| **External Contracts Pinned**   | Environment variables, external tool arguments and file paths keep their shipped spelling; only the internal surface is PascalCase.                                                 | `Configuration`, `Build`       |
| **Explicit Refusal**            | Every module documents what it refuses and returns a named error instead of guessing or silently dropping a row.                                                                    | All contexts                   |

---

## System Architecture 🏗️

```mermaid
graph LR
    classDef surface  fill:#f0d0ff,stroke:#9b59b6,stroke-width:1px,color:#2c0050;
    classDef context  fill:#e0f0ff,stroke:#2471a3,stroke-width:1px,color:#001030;
    classDef store    fill:#fff3c0,stroke:#f39c12,stroke-width:1px,color:#5a3e00;
    classDef external fill:#ebebeb,stroke:#888,stroke-width:1px,stroke-dasharray:5 5,color:#333;

    subgraph SURFACE["Command Surface"]
    Verb["CLI::Verb - 63 PascalCase verbs"]:::surface
        Root["CLI::Root - parse + dispatch"]:::surface
        Grammar["Grammar::Closed_Forms! / Template!"]:::surface
        Verb --> Root
        Grammar --> Verb
    end

    subgraph TREE["Bounded Contexts - Configuration/Source/<Context>/..."]
        Policy["Policy / Configuration / Update"]:::context
        Repository["Repository / Format / Transfer / Test"]:::context
        Codegen["Codegen / Template / Documentation / Derive"]:::context
        Gate["Gate / Assembly / Census / Catalogue"]:::context
        Knowledge["Knowledge / Plan / Receipt / Reconcile / Resolve"]:::context
        Build["Build / Run / Eliminate / Infer / Substitute"]:::context
        Console["Console / Code / Mine / Oracle / Identity"]:::context
    end

    subgraph STORES["Stores and Outputs"]
        KnowledgeStore["Knowledge.redb - facts, rails, machines"]:::store
        PolicyFile[".vscode/land-config.json"]:::store
        Docs["Documentation/Rust/doc - rustdoc tree"]:::store
        Model["Model/*.md - rendered templates"]:::store
    end

    Land["Land tree - Elements, Shared, crates"]:::external
    Mountain["Mountain ⛰️ - profiles and build"]:::external

    Root --> Policy
    Root --> Repository
    Root --> Codegen
    Root --> Gate
    Root --> Knowledge
    Root --> Build
    Root --> Console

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

| Path                                   | Protocol / Mechanism                | Use Case                                                         |
| -------------------------------------- | ----------------------------------- | ---------------------------------------------------------------- |
| `Land` 🏞️ → Maintain 💪🏻 (calls)        | `package.json` scripts + cargo      | `Format` and `Update` enter through the same PascalCase surface  |
| Maintain 💪🏻 → `Land` tree              | File reads, canonical writes, git   | Policy, repositories, format, templates, documentation, census   |
| Maintain 💪🏻 → Knowledge store          | `Store` over `redb` / `bbtree`      | Facts, rails, machines, published artefacts and receipts         |
| Element build → Maintain 💪🏻 (`Intake`) | Typed request/reply/record exchange | Construction queries from an Element build                       |
| Maintain 💪🏻 → `Mountain` ⛰️            | Profile-driven build and run        | Configuration-driven build, run and Tauri invocation             |
| Maintain 💪🏻 → rustdoc tree             | `Documentation` render and verify   | Per-Element and aggregate documentation currency                 |
| `Grammar` 🧬 → Maintain 💪🏻             | Proc macros at compile time         | Closed Console command grammar and the Element template registry |

---

## Key Components 🧩

| Component     | Path                                                      | Description                                                                                                                                                                                                                |
| ------------- | --------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Library Entry | `Configuration/Source/Library.rs`                         | The crate root: declares the bounded contexts and re-exports nothing.                                                                                                                                                      |
| Binary Entry  | `Configuration/Source/Main.rs`                            | The `Maintain` binary: hands `std::env::args` to `CLI::Run::Fn`.                                                                                                                                                           |
| CLI Verb      | `Configuration/Source/CLI/Verb.rs`                        | The one clap `Enum`; every command and flag spelling is written out.                                                                                                                                                       |
| CLI Root      | `Configuration/Source/CLI/Root.rs`                        | The parser, the PascalCase spelling rules and the exhaustive dispatch.                                                                                                                                                     |
| CLI Version   | `Configuration/Source/CLI/Version.rs`                     | The version line the binary reports.                                                                                                                                                                                       |
| Runtime       | `Configuration/Source/Runtime.rs`, `Runtime/`             | The `Error` enum, the one process seam (`Command`) and `Root/Resolve`.                                                                                                                                                     |
| Policy        | `Configuration/Source/Policy.rs`, `Policy/`               | The compiled policy: its sections and defaults.                                                                                                                                                                            |
| Configuration | `Configuration/Source/Configuration/`                     | `.vscode/land-config.json`: the profile, workbench, feature and environment model.                                                                                                                                         |
| Repository    | `Configuration/Source/Repository.rs`, `Repository/`       | The git operations: status, hooks, init, modules, license, reset, identity, setting, merge, rebase, pin, default, rename, sync, configure, transport, origin, advance, branch, absorb, garbage, commit-graph, prune, save. |
| Update        | `Configuration/Source/Update/`                            | The plan/apply/refuse decision and the tooling inventory (`Plan`, `Apply`, `Install`, `Pin`, `Verify`, `Tools`, `Scopes`).                                                                                                 |
| Format        | `Configuration/Source/Format.rs`, `Format/`               | The format passes (`Shell`, `Rust`, `Prettier`, `Python`, `Markdown`), line endings, Markdown tables and the report.                                                                                                       |
| Codegen       | `Configuration/Source/Codegen.rs`, `Codegen/`             | The generators (`Product`, `Identity`, `Sync`, `Contract`, `Reconcile`, `Tier`, `SwallowRules`, `Reverse`, `Services`, `Transport`, `DTO`) and the emitted table.                                                          |
| Documentation | `Configuration/Source/Documentation.rs`, `Documentation/` | The rustdoc trees: per-Element and aggregate render, the currency check and the policy.                                                                                                                                    |
| Template      | `Configuration/Source/Template.rs`, `Template/`           | An Element's exported template rendered by Topcoat through `Grammar::Template!` into its Markdown index.                                                                                                                   |
| Derive        | `Configuration/Source/Derive.rs`, `Derive/`               | Project one upstream module into the behavioural IR (`Channel`, `Command`, `Diff`, `Editor`, `Handler`, `IPC`, `Registration`, `Relay`, `Reverse`, `Runtime`, `SkyChannel`, `Track`).                                      |
| Script        | `Configuration/Source/Script.rs`, `Script/`               | The environment and release scripts (`Profile`, `Environment`, `Marker`, `Clean`, `Capture`, `Sign`, `Notarize`, `Updater`) and their `Action` surface.                                                                    |
| Release       | `Configuration/Source/Release.rs`, `Release/`             | The version, the members and the notes, from a `--From`/`--To` range.                                                                                                                                                      |
| Integration   | `Configuration/Source/Integration.rs`                     | The branch-state plan every integration decision reads.                                                                                                                                                                    |
| Inventory     | `Configuration/Source/Inventory.rs`, `Inventory/`         | The manifest inventory: `Fork`, `Manifest`, `Row`.                                                                                                                                                                         |
| Test          | `Configuration/Source/Test.rs`                            | The cargo test/check wrapper and the built-output telemetry scan.                                                                                                                                                          |
| Transfer      | `Configuration/Source/Transfer.rs`                        | Copy a tree, or move a repository between organisations, only the files that differ.                                                                                                                                       |
| Debug         | `Configuration/Source/Debug.rs`                           | The diagnostic dump of the resolved policy, the repositories and the manifests.                                                                                                                                            |
| Build         | `Configuration/Source/Build.rs`, `Build/`                 | The configuration-driven build: profiles, Tauri invocation, TOML/JSON/plist editing, the Rhai engine, target detection, infer and substitute.                                                                              |
| Run           | `Configuration/Source/Run.rs`, `Run/`                     | The development run: the dev server, environment merge, profile resolution, process handling.                                                                                                                              |
| Eliminate     | `Configuration/Source/CLI/Eliminate.rs`, `CLI/Eliminate/` | Maintain's filesystem layer for the inliner (walk, format, verb); the text transform is the `Eliminate` library crate (`Eliminate::Stage::Source::Fn`).                                                                           |
| Knowledge     | `Configuration/Source/Knowledge.rs`, `Knowledge/`         | The knowledge store verbs: `Ask`, `Claim`, `Dispatch` and the store round trip.                                                                                                                                            |
| Console       | `Configuration/Source/Console.rs`, `Code.rs`              | The live Console over the Knowledge store and its typed code mode.                                                                                                                                                         |
| Mine          | `Configuration/Source/Mine.rs`                            | One miner round over the assembly port (begin, derive, gate, measure, apply, settle, retire).                                                                                                                              |
| Oracle        | `Configuration/Source/Oracle.rs`                          | The declaration surface of upstream source, read from pinned text.                                                                                                                                                         |
| Plan          | `Configuration/Source/Plan.rs`                            | The frozen result of a resolution.                                                                                                                                                                                         |
| Receipt       | `Configuration/Source/Receipt.rs`                         | What was actually observed.                                                                                                                                                                                                |
| Reconcile     | `Configuration/Source/Reconcile.rs`                       | Plan against receipt; the difference is the next requirement.                                                                                                                                                              |
| Resolve       | `Configuration/Source/Resolve.rs`                         | The query that turns facts into a work queue.                                                                                                                                                                              |
| Census        | `Configuration/Source/Census.rs`                          | Counts over the Land Rust tree: files, lines, tests, panic-prone tokens.                                                                                                                                                   |
| Gate          | `Configuration/Source/Gate.rs`                            | Re-runnable checks over the shared models, returning `Outcome` rows.                                                                                                                                                       |
| Assembly      | `Configuration/Source/Assembly.rs`                        | The Maintain Element's `Composite` assembly declaration.                                                                                                                                                                   |
| Adapter       | `Configuration/Source/Adapter.rs`                         | How Maintain is derived, gated, measured and applied.                                                                                                                                                                      |
| Identity      | `Configuration/Source/Identity.rs`, `Identity/`           | Canonical capture, coverage, dependency, digest, evidence, fingerprint, inventory, schema and seal.                                                                                                                        |
| Query         | `Configuration/Source/Query.rs`, `Query/`                 | The typed construction exchange (`Query::Exchange`) Maintain reads and writes.                                                                                                                                             |
| Manifest      | `Configuration/Source/Manifest.rs`, `Manifest/`           | A `Factory` expansion manifest: records, count and digest.                                                                                                                                                                 |
| TypeCheck     | `Configuration/Source/TypeCheck.rs`                       | Type-check TypeScript with the `tsrs` compiler library.                                                                                                                                                                    |
| Uses          | `Configuration/Source/Uses.rs`                            | Sealed doors for tools the Console declares a `Need` for.                                                                                                                                                                  |
| Verify        | `Configuration/Source/Verify.rs`                          | Compare what a derivation produced with what it produced before.                                                                                                                                                           |
| Viewer        | `Configuration/Source/Viewer.rs`                          | The `ConsoleViewer` container, projected and launched.                                                                                                                                                                     |
| Lexeme        | `Configuration/Source/Lexeme.rs`                          | Maintain's local lexeme over the shared substrate.                                                                                                                                                                         |

---

## Crates 🧩

| Crate      | Path                       | Role                                                                                                                                      |
| ---------- | -------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| `Maintain` | `Element/Maintain`         | Maintain itself (rlib + bin): the bounded contexts, the CLI and the `Maintain::*` module paths.                                           |
| `Grammar`  | `Element/Maintain/Grammar` | Proc-macro crate: `Grammar::Closed_Forms!` (the closed Console command grammar) and `Grammar::Template!` (the Element template registry). |
| `Intake`   | `Element/Maintain/Intake`  | The typed construction exchange between an Element build and Maintain (lib plus the `Feature` bin).                                       |

`Grammar` is a proc-macro crate with one consumer, so it lives with Maintain;
`Intake` is a lib plus a `Feature` binary at
`Intake/Configuration/Source/Bin/Feature.rs`.

---

## Project Structure 🗺️

```text
Maintain/
├── Configuration/
│   ├── Build.rs                # Build script (Connective, Lexeme, git2, serde, sha2, toml)
│   └── Source/                 # Crate root: bounded contexts, CLI, top-level modules
│       ├── Library.rs          # Schema index - declares children, re-exports nothing
│       ├── Main.rs             # Binary entry
│       ├── CLI/                # Verb.rs, Root.rs, Version.rs, Build.rs, Run/, Eliminate.rs + Eliminate/
│       ├── Build/              # Profiles, Tauri invocation, TOML/JSON/plist, Rhai, targets
│       ├── Codegen/            # Product, Identity, Sync, Contract, Reconcile, Tier, SwallowRules, Reverse, Services, Transport, DTO
│       ├── Configuration/      # .vscode/land-config.json model
│       ├── Derive/             # Channel, Command, Diff, Editor, Handler, IPC, Registration, Relay, Reverse, Runtime, SkyChannel, Track
│       ├── Documentation/      # rustdoc render, verify, policy, scope, tree
│       ├── Format/             # Shell, Rust, Prettier, Python, Markdown, line endings, tables
│       ├── Identity/           # Canonical, Capture, Coverage, Digest, Evidence, Seal, Snapshot
│       ├── Inventory/          # Fork, Manifest, Row
│       ├── Knowledge/          # Ask, Claim, Dispatch and the store round trip
│       ├── Manifest/           # Factory expansion manifest
│       ├── Policy/             # compiled policy and defaults
│       ├── Query/              # Typed construction exchange
│       ├── Release/            # Version, members, notes
│       ├── Repository/         # Git operations (Status ... Save)
│       ├── Run/                # Development server, environment merge, profiles
│       ├── Runtime/            # Error, Command, Root/Resolve
│       ├── Script/             # Profile, Environment, Marker, Clean, Capture, Sign, Notarize, Updater
│       ├── Template/           # Registry, model rendering (Grammar::Template!)
│       ├── Test/               # Cargo test/check wrapper
│       ├── Transfer/           # Tree copy and repository move
│       ├── Update/             # Plan, Apply, Install, Pin, Verify, Tools, Scopes
│       ├── Viewer/             # ConsoleViewer projection
│       ├── Adapter.rs          # Derived, gated, measured, applied
│       ├── Assembly.rs         # Maintain's Composite assembly
│       ├── Census.rs           # Counts over the Land Rust tree
│       ├── Code.rs             # Typed code mode of the Console
│       ├── Console.rs          # Live Console over the Knowledge store
│       ├── Debug.rs            # Diagnostic dump
│       ├── Gate.rs             # Shared-model validation gates
│       ├── Integration.rs      # Branch-state plan
│       ├── Lexeme.rs           # Local lexeme
│       ├── Mine.rs             # Miner round
│       ├── Oracle.rs           # Declaration surface of upstream source
│       ├── Plan.rs             # Frozen resolution
│       ├── Receipt.rs          # Observed state
│       ├── Reconcile.rs        # Plan against receipt
│       ├── Resolve.rs          # Facts into a work queue
│       ├── TypeCheck.rs        # tsrs compiler library
│       ├── Uses.rs             # Sealed tool doors
│       ├── Verify.rs           # Derivation replay gate
│       └── Viewer.rs           # ConsoleViewer launch
├── Grammar/                    # Proc-macro crate (Closed_Forms!, Template!)
│   ├── Cargo.toml
│   └── Source/Library.rs
├── Intake/                     # Typed construction exchange (lib + Feature bin)
│   ├── Cargo.toml
│   └── Configuration/Source/
│       ├── Library.rs
│       ├── Feature.rs
│       └── Bin/Feature.rs
├── Model/                      # Generation.json (generator registry), ImplementationState.json (derived ledger), Changes.md, Features.md, Reductions.md
├── Source/
│   └── Template.rs             # The template source rendered by Grammar::Template!
├── Test/                       # Assembly, Census, Gate, Oracle, Report, Static, Identity/, Knowledge/, Repository/, Documentation/, Format/ (Eliminate tests live in Substrate/Eliminate/Test/)
├── Documentation/              # GitHub/ (Architecture.md, DeepDive.md) and Rust/doc
├── Cargo.toml
└── README.md
```

---

## In the Land Project 🔌

**Maintain** is the maintenance layer of the **Land** Code Editor. It reads the
`Land` tree, resolves the policy, keeps the repositories and manifests, runs the
generators and renderers, guards the shared models, and keeps the knowledge
store so every maintenance act has one address and one spelling.

**Maintain** sits alongside the Elements it maintains - it enters each Element
through `Documentation`, `Template`, `Policy`, `Format` and `Census`, and it
builds and runs **Mountain** ⛰️ from profiles.

### Integration 🔗

| Consumer         | How Maintain is Used                                                                                                                                                     |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **Land** 🏞️      | `Land/package.json` scripts `Format` and `Update` call `Maintain Format` and `Maintain Update`. `pnpm run Format` and `pnpm run Update` use the same PascalCase surface. |
| **Elements** 🧩  | Each Element's `Documentation`, `Template`, `Policy` and `Format` passes are driven from here; `Census` counts them.                                                     |
| **Mountain** ⛰️  | `Build` and `Run` read the profile, resolve it, invoke the configuration-driven build and start the development server.                                                  |
| **Factory** 🏭   | `Manifest` reads and validates a Factory expansion manifest, its record count and digest.                                                                                |
| **Store** 🗄️     | Maintain keeps the verbs; the table names live below every Element so an Element polls the same tables.                                                                  |
| **Console** 🖥️   | `Console` and `Code` query and advance the Knowledge store live as you develop.                                                                                          |
| **Composite** 🧱 | `Catalogue` and `Assembly` validate the catalogue addresses and the Element assembly declarations.                                                                       |
| **Intake** 📥    | The typed construction exchange an Element build uses to ask Maintain for construction records.                                                                          |

### Naming Authority 🧭

Internal spelling is **PascalCase** everywhere: verbs, long flags, value enums,
modules, files and exports. External contracts are pinned, not renamed:

- `.vscode/land-config.json` keys keep their shipped spelling
- environment variables keep their shipped spelling
- external tool arguments (`cargo`, `prettier`, `git`, `pnpm`) keep theirs
- file paths on disk keep theirs

### The Address Rule 📏

Every definition has one file and one address:
`Configuration/Source/<Context>/<Operation>/<Relation...>/Subject.rs`. The
export names the kind (`Fn`, `Struct`, `Enum`, `Const`, `Trait`, `Type`) and the
`//!` doc states the contract, why it exists and what it refuses. `Library.rs`
is a schema index: it declares its children and re-exports nothing, so a caller
names the leaf instead of importing a facade. A file with two definitions, or a
re-export at any visibility, is refused.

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
cargo test -p Maintain --test Gate
cargo test -p Maintain --test Census
cargo test -p Maintain --test Repository
cargo test -p Maintain --test Rebase
cargo test -p Maintain --test Absorb
cargo test -p Maintain --test Derivation
cargo test -p Maintain --test Knowledge
cargo test -p Maintain --test Documentation
cargo test -p Maintain --test RelayTable

# RelayTable validates Cocoon Relay's 67-entry MethodTable against the
# generated MainContext (89 shapes / 565 methods) and the Mountain wire
# vocabulary (62 resolve, 5 known unresolved keys)

# Run with logging
RUST_LOG=debug cargo test
```

> [!NOTE] Verification debt: generated tables and `Target/` are current only
> after `Maintain Codegen Sync` and the suites above are rerun. The following
> source areas are static edits and have not been exercised by a build,
> typecheck or test:
>
> - Editor inset paint and `IWebviewService` exposure in Rest/Sky; quick-input
>   `sky://quickpick/hide` / `sky://input-box/hide` channels and the generated
>   `SkyChannels.ts` count; per-method `ReverseAudit` allowlist; webview
>   serializer-options limit note; Cocoon browser DOM worker limit note.
> - Save target, tab/group close, workspace-symbol registry, comments snapshot
>   replay, notebook event forwarding, tree icon pair, search pagination,
>   keybinding per-entry recovery, sync validation, DAP observer routing,
>   webview serializer options, localization placeholders, dialog refusal, Air
>   Ed25519 verification and the `SkyChannels.ts` catalog (182 wires).
> - External `env.openExternal` routing, `showTextDocument` round-trip, numeric
>   message-action handles, debug breakpoint removal, the
>   TreeView/task/inline-completion/SCM/test bridge fixes and the doc rows.
> - Windows certificate-store `thumbprint` signing, App Store Connect API-key
>   notarization, updater `.sig` minisign key-id verification before manifest
>   and publish, and the matching `Build::Driver::Export` checks; no `Maintain` cargo
>   test or build has exercised the `signtool /sha1`, `notarytool --key` or
>   updater verification paths.
>
> Rerun `Maintain Codegen Sync` and the suites above before treating generated
> tables or `Target/` as current.

> [!NOTE] OXC output reconciliation follow-ups: the committed
> `Element/Sky/Source/Function/Sky/Bridge/Services.d.ts`
> (`Maintain Codegen Services`) and
> `Element/Cocoon/Configuration/Generated/MainContext.ts` (`Water Emit`) still
> carry the pre-OXC layout. Rerun those generators before comparing their
> committed bytes with the renderer (see
> `Configuration/Source/Codegen/Services.rs` and
> `Element/Water/Emit/Source/Protocol/Cocoon.rs` Limits).

### CLI 📟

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

# render the one app-icon SVG for a build variant
cargo run -p Maintain -- Icon --Variant RustOnly
cargo run -p Maintain -- Icon --Variant NodeFirst --Output Element/Mountain/Target/Icon/nodefirst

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

# count the tree, per Element and Shared crate
cargo run -p Maintain -- Census --By-Crate --Out Target/Census.json

# validate Maintain's own assembly and print its graph counts
cargo run -p Maintain -- Assembly

# build the debug-mountain profile
cargo run -p Maintain -- Build --Profile debug-mountain

# start the development server
cargo run -p Maintain -- Run --Profile debug-mountain

# inline single-use bindings in one tree
cargo run -p Maintain -- Eliminate --Path ./Source --Glob '**/*.rs' --DryRun

# type-check a TypeScript project with the tsrs compiler library
cargo run -p Maintain -- TypeCheck --Path ./Configuration/TypeScript

# fill the knowledge store, then poll what was published
cargo run -p Maintain -- Knowledge --Ingest ./Fact.json
cargo run -p Maintain -- Ask --Element Maintain --Kind Tree
```

`Land/package.json` scripts `Format` and `Update` call `Maintain Format` and
`Maintain Update`. `pnpm run Format` and `pnpm run Update` use the same
PascalCase surface.

### As a Library 📦

```rust
use Maintain::Census;

// Count Rust files, lines, tests and panic-prone tokens in one tree
let Report = Census::Fn(std::path::Path::new("Element"))?;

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

| Crate                                            | Purpose                                                       |
| ------------------------------------------------ | ------------------------------------------------------------- |
| `clap`                                           | CLI parsing for the `Maintain` binary                         |
| `serde`, `serde_json`, `schemars`                | Canonical JSON rows and reports                               |
| `syn`, `prettyplease`, `quote`, `proc-macro2`    | The `Eliminate` inliner and the emitted Rust source           |
| `oxc_ast`, `oxc_parser`, `oxc_span`              | The shared parser the TypeScript and source passes read       |
| `tsrs_*`                                         | In-process TypeScript type-checking (`TypeCheck`)             |
| `syntax`, `Syntactic`                            | The shared parser layer Maintain consumes                     |
| `redb`, `bbtree`, `Store`                        | The knowledge store tables and the Console/Query features     |
| `rayon`                                          | Parallel passes over the tree                                 |
| `walkdir`, `prun`, `regex`                       | Tree traversal, ignore rules and pattern matching             |
| `git2`, `toml`, `toml_edit`, `plist`             | Repository operations, manifest editing and plist output      |
| `sha2`, `hex`                                    | Content digests and seals                                     |
| `Grammar`, `Intake`                              | Maintain's proc macros and the typed construction exchange    |
| `Evidential`, `Console`                          | The shared tab grammar and the Console telemetry pipe         |
| `Lexeme`, `Connective`, `Composite`              | Workspace substrates, connection types and the catalogue      |
| `Constructive`, `Projective`, `Factory`, `Pulse` | Workspace construction, projection, expansion and pulse types |

---

## Compatibility 🔌

Maintain is designed to be compatible with:

| Target           | Integration                                                                                                       |
| ---------------- | ----------------------------------------------------------------------------------------------------------------- |
| **Land** 🏞️      | `package.json` scripts `Format` and `Update` call the same PascalCase surface.                                    |
| **Elements** 🧩  | `Documentation`, `Template`, `Policy`, `Format` and `Census` enter each Element through the same address grammar. |
| **Mountain** ⛰️  | `Build` and `Run` resolve the profile, invoke the configuration-driven build and start the development server.    |
| **Factory** 🏭   | `Manifest` reads and validates a Factory expansion manifest, its record count and digest.                         |
| **Store** 🗄️     | The table names live below every Element so an Element polls the same tables Maintain keeps the verbs for.        |
| **Console** 🖥️   | `Console` and `Code` query and advance the Knowledge store live.                                                  |
| **Composite** 🧱 | `Catalogue` and `Assembly` validate the catalogue addresses and the Element assembly declarations.                |
| **Intake** 📥    | The typed construction exchange between an Element build and Maintain.                                            |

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
- **Mountain** ⛰️ - main application process -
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

**Land** 🏞️ is proud to be an open-source endeavor. Our journey is significantly
supported by the organizations and projects that believe in the future of
open-source software.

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

**Project Maintainers**: Source Open
([Source/Open@editor.land](mailto:Source/Open@editor.land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Maintain) |
[Report an Issue](https://github.com/CodeEditorLand/Maintain/issues) |
[Security Policy](https://github.com/CodeEditorLand/Maintain/security/policy)
