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
				Maintain
			</h3>
		</td>
	</tr>
</table>

---

# **Maintain** Architecture

`Maintain` is the `Rust` CLI and library that maintains the `Land` tree. It is
driven by one exhaustive verb enum, not by shell scripts.

- `Configuration/Source/CLI/Verb.rs` declares 62 verbs with explicit command
  spellings and PascalCase flags.
- `CLI::Run::Fn` matches the enum exhaustively; no verb is invented at the call
  site.
- Every definition lives in one atomic file addressed
  `Configuration/Source/<Context>/<Operation>/<Relation...>/Subject.rs`.
- Maintain has no `.sh` scripts. The only shell script across the Elements is
  each Element's `prepublishOnly.sh`.

---

## Overview 📋

| Component                                    | Description                                                                                                    | Implementation                                            |
| -------------------------------------------- | -------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------- |
| `CLI`                                        | Verb dispatcher                                                                                                | `clap`, one `Verb` enum                                   |
| `Policy` / `Update`                          | Resolved policy and dependency updates                                                                         | `Configuration/Source/Policy.rs`, `Update.rs`             |
| `Repository`                                 | Closed git operations over the whole tree                                                                      | `Configuration/Source/Repository.rs`                      |
| `Format`                                     | Shell, Rust, Prettier, Python, Markdown passes                                                                 | `Configuration/Source/Format.rs`                          |
| `Transfer`                                   | Copy trees or move repositories                                                                                | `Configuration/Source/Transfer.rs`                        |
| `Test`                                       | Cargo test/check wrapper and built-output telemetry scan                                                       | `Configuration/Source/Test.rs`                            |
| `Codegen`                                    | Product, Identity, Sync, Contract, Reconcile, Tier, SwallowRules, Reverse, Services, Transport, DTO generators | `Configuration/Source/Codegen.rs`                         |
| `Template` / `Documentation` / `Derive`      | Render templates, build/verify rustdoc, project behavioural IR                                                 | `Configuration/Source/{Template,Documentation,Derive}.rs` |
| `Build` / `Run`                              | Configuration-driven builds and development runs                                                               | `Configuration/Source/Build.rs`, `Run.rs`                 |
| `Knowledge`                                  | Knowledge store, plans, receipts, reconcile, console                                                           | `Configuration/Source/Knowledge.rs`                       |
| `Gate` / `Assembly` / `Census` / `Catalogue` | Shared-model gates and tree counts                                                                             | `Configuration/Source/Gate.rs`, etc.                      |

---

## Architecture 🏗️

```mermaid
graph TB
    subgraph Maintain["Maintain CLI"]
        VERB["Configuration/Source/CLI/Verb.rs<br/>62 verbs"]
        DISPATCH["CLI::Run::Fn<br/>exhaustive match"]
        POLICY["Policy / Update"]
        REPO["Repository"]
        FORMAT["Format"]
        TEST["Test"]
        GEN["Codegen / Template / Documentation / Derive"]
        KNOW["Knowledge / Plan / Receipt / Reconcile"]
        BUILD["Build / Run / Eliminate / Infer / Substitute"]
        GATES["Gate / Assembly / Census / Catalogue"]
    end

    VERB --> DISPATCH
    DISPATCH --> POLICY
    DISPATCH --> REPO
    DISPATCH --> FORMAT
    DISPATCH --> TEST
    DISPATCH --> GEN
    DISPATCH --> KNOW
    DISPATCH --> BUILD
    DISPATCH --> GATES
```

### Verb Groups

- **Policy and update** - `Policy` prints the compiled defaults; `Update` plans,
  applies, or inspects dependency updates with `--DryRun`, `--Mode`, and
  `--Ecosystem`; `Scopes` lists the manifests in scope.
- **Repository** - `Repository` dispatches one closed operation: `Status`,
  `Hooks`, `Init`, `Modules`, `License`, `Reset`, `Identity`, `Setting`,
  `Merge`, `Rebase`, `Pin`, `Default`, `Rename`, `Sync`, `Configure`,
  `Transport`, `Origin`, `Advance`, `Branch`, `Absorb`, `Garbage`,
  `CommitGraph`, `PruneRemote`, and `Save`.
- **Format** - runs `Kind`: `Shell`, `Rust`, `Prettier`, `Python`, `Markdown`
  plus line-ending and Markdown-table handling; `--DryRun` reports counts.
- **Codegen** - runs one generator (`Product`, `Identity`, `Sync`, `Contract`,
  `Reconcile`, `Tier`, `SwallowRules`, `Reverse`, `Services`, `Transport`,
  `DTO`) with `--DryRun` and `--Check`. TypeScript outputs are rendered by the
  OXC TypeScript machine (parse, OXC codegen, round-trip, tsrs gate). `Reverse`
  renders the Cocoon `Generated/ReverseRoutes.ts` Phase 1a derived parity
  manifest (688 rows: 347 notifications, 341 requests, 684 distinct keys) from
  the policy's authored tables, Rest proxies/schemas and the sender scan; the
  generated `RouteFacts` section is an output, not an input. `Services` renders
  the Sky bridge `Services.d.ts` from `Element/Sky/Model/Services.json`.
  `Transport` renders the Rust and TypeScript transport manifest tables (2121
  entries, 266 channels, 717 classified rows); `DTO` renders the 26 Common DTO
  families (207 names, 52 outputs; classification Mapped 22 / Pending 61 / Allow
  26 = 109 serde sites). `Element/Maintain/Model/Generation.json` is the
  generator registry (31 generators, 87 outputs: 4 `Registered`, 1 `Migrated`,
  26 `Legacy`), projected by Exchange into
  `Element/Exchange/Configuration/Generated/Generation.json`.
- **Template and documentation** - `Template` renders each Element's template
  into its Markdown index; `Documentation` renders or verifies rustdoc trees;
  `Derive` projects an upstream module into behavioural IR.
- **Script and release** - `Script` runs one environment or release script
  (`Profile`, `Environment`, `Marker`, `Clean`, `Capture`, `Sign`, `Notarize`,
  `Updater`) and lists, shows, or validates them; `Release` plans or writes a
  version and its notes from a `--From`/`--To` range.
- **Knowledge** - `Knowledge` fills the store from facts; `Place`, `Pages`,
  `Workaround`, `Claim`, `Publish`, `Ask`, `Duplicates`, `Tick`, `Dispatch`,
  `Resolve`, `Plan`, `Receipt`, `Verify`, and `Reconcile` manage placements,
  artefacts, plans, and receipts.
- **Build and run** - `Build` runs the configuration-driven build (profiles,
  Tauri invocation, TOML/JSON/plist editing, Rhai configuration, target
  detection, infer, substitute); `Run` runs the development server and profile
  resolution.
- **Gates** - `Gate`, `Assembly`, `Census`, and `Catalogue` run re-runnable
  checks over shared models and count the tree. `Gate` includes
  `MountainEffectClaimsCheck` and `TrackModelCheck`, which byte-compare the
  committed `Generated/Rest/EffectClaims.rs` and `Generated/Rest/TrackModel.rs`
  against fresh source derivations.

---

## Integration Points 🔌

| Connecting Element               | Direction     | Mechanism               | Description                                                |
| -------------------------------- | ------------- | ----------------------- | ---------------------------------------------------------- |
| **Mountain**                     | Build target  | `cargo build`           | Compiles Mountain in build groups                          |
| **Air**                          | Build target  | `cargo build`           | Compiles the daemon                                        |
| **Echo**                         | Build target  | `cargo build`           | Compiles the scheduler                                     |
| **Rest**                         | Build target  | `cargo build`           | Builds the Rest compiler binary                            |
| **Exchange**                     | Build target  | `cargo build`           | Builds the Element-agnostic export registry                |
| **SideCar**                      | Build target  | `cargo build`           | Builds the Node sidecar helper                             |
| **Wind / Sky / Cocoon / Worker** | Build trigger | `pnpm` / Maintain verbs | Frontend and host packages built through Maintain profiles |

> [!NOTE]
>
> Rest owns the compiled VS Code tree consumed by Cocoon and Sky. There is no
> separate compiled-tree Element, and Maintain does not invoke a shell script
> for that step.

---

## Platform Support 🌐

`TargetArchitecture` supports `aarch64-apple-darwin`, `x86_64-apple-darwin`,
`x86_64-unknown-linux-gnu`, and `x86_64-pc-windows-msvc`; unknown triples report
`IsSupported = false`.

---

## Security 🛡️

| Layer                | Mechanism                                                            |
| -------------------- | -------------------------------------------------------------------- |
| Deterministic builds | Explicit environment declarations; no implicit tool versions         |
| AST transformation   | `Eliminate/Transform/Safe` checks mutation, captures, and single-use |
| Dry-run mode         | `--DryRun` previews changes without writing                          |
| Type safety          | `toml_edit`, `json5`, and `plist` for structured edits               |
| Read-only Rhai       | `get_env` exposes read-only environment access                       |

---

## Related Documentation 📖

- [DeepDive](./DeepDive.md)
- [Maintain README](https://github.com/CodeEditorLand/Maintain/tree/Current/README.md)
- [BuildPipeline](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/BuildPipeline.md)
- [Common](https://github.com/CodeEditorLand/Common/tree/Current/Documentation/GitHub/Architecture.md)

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Maintain) |
[Report an Issue](https://github.com/CodeEditorLand/Maintain/issues)
