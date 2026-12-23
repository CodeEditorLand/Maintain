# Maintain: Deep Dive

Maintain is the Rust CLI and library that maintains the Land tree. It is not a
shell-script collection: every operation is a CLI verb matched exhaustively in
`Configuration/Source/CLI/Verb.rs`.

---

## Architecture

```mermaid
graph TB
    subgraph "Maintain CLI"
        Verb["Configuration/Source/CLI/Verb.rs<br/>62 verbs"]
        Dispatch["CLI::Run::Fn<br/>exhaustive dispatch"]
        Policy["Policy / Update"]
        Repository["Repository"]
        Format["Format"]
        Transfer["Transfer / Test"]
        Codegen["Codegen / Template / Documentation / Derive"]
        Knowledge["Knowledge / Plan / Receipt / Reconcile"]
        Build["Build / Run / Eliminate / Infer / Substitute"]
        Gates["Gate / Assembly / Census / Catalogue"]
    end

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

Maintain's definitions are atomic: one file per subject under
`Configuration/Source/<Context>/<Operation>/<Relation...>/Subject.rs`, with
`Library.rs` holding declarations only.

---

## Key Modules

| Path                                           | Description                                                                             |
| :--------------------------------------------- | :-------------------------------------------------------------------------------------- |
| `Configuration/Source/CLI/Verb.rs`             | One verb enum with explicit command spellings                                           |
| `Configuration/Source/CLI/Run.rs`              | Exhaustive verb dispatch                                                                |
| `Configuration/Source/Policy.rs`               | Resolved policy                                                                         |
| `Configuration/Source/Update.rs`               | Dependency update planning/applying                                                     |
| `Configuration/Source/Repository.rs`           | Closed git operation set                                                                |
| `Configuration/Source/Format.rs`               | Tree format passes                                                                      |
| `Configuration/Source/Transfer.rs`             | Tree copy and repository moves                                                          |
| `Configuration/Source/Test.rs`                 | Cargo test/check wrapper and telemetry scan                                             |
| `Configuration/Source/Codegen.rs`              | Generator dispatch (including `Reverse`, `Services`, `Transport` and `DTO`)             |
| `Configuration/Source/Template.rs`             | Template rendering                                                                      |
| `Configuration/Source/Documentation.rs`        | Rustdoc render/verify                                                                   |
| `Configuration/Source/Derive.rs`               | Behavioural IR derivation                                                               |
| `Configuration/Source/Script.rs`, `Release.rs` | Environment/release scripts and version planning                                        |
| `Configuration/Source/Knowledge.rs`            | Knowledge store and reconcile verbs                                                     |
| `Configuration/Source/Build.rs`, `Run.rs`      | Configuration-driven build and dev run                                                  |
| `Configuration/Source/Gate.rs`                 | Shared-model gates, including the committed `EffectClaims` and `TrackModel` byte checks |

---

## Verb Groups

1. **Plan from policy** - `Policy`, `Update`, `Scopes`.
2. **Keep the tree** - `Repository`, `Format`, `Transfer`, `Test`.
3. **Generate and render** - `Codegen`, `Template`, `Documentation`, `Derive`.
4. **Guard shared models** - `Gate`, `Assembly`, `Census`, `Catalogue`.
5. **Read and reconcile** - `Knowledge`, `Plan`, `Receipt`, `Reconcile`,
   `Resolve`, `Console`, `Mine`.
6. **Build and run** - `Build`, `Run`, `Eliminate`, `Infer`, `Substitute`.

---

## Scripts and Release

`Script` runs one environment or release script over the tree (`Profile`,
`Environment`, `Marker`, `Clean`, `Capture`, `Sign`, `Notarize`, `Updater`) and
can list, show, or validate them. `Sign`, `Notarize` and `Updater` are the
distribution verbs (host signing, macOS notarization/staple and updater signing
plus `latest.json`). `Release` plans or writes the version, its crates, and its
notes from a `--From`/`--To` range.

Maintain ships no `.sh` scripts. The only shell scripts in the workspace are
each Element's `prepublishOnly.sh`, which invokes Maintain verbs.

---

## Integration Points

| Connecting Element               | Direction     | Mechanism      | Description                      |
| :------------------------------- | :------------ | :------------- | :------------------------------- |
| **Mountain**                     | Build target  | `cargo build`  | Native host                      |
| **Air**                          | Build target  | `cargo build`  | Background daemon                |
| **Echo**                         | Build target  | `cargo build`  | Task scheduler                   |
| **Rest**                         | Build target  | `cargo build`  | Compiler binary                  |
| **Exchange**                     | Build target  | `cargo build`  | Element-agnostic export registry |
| **SideCar**                      | Build target  | `cargo build`  | Node sidecar helper              |
| **Wind / Sky / Cocoon / Worker** | Build trigger | Maintain verbs | Frontend and host builds         |

---

## Configuration

| Option        | CLI Flag                 | Description                                    |
| :------------ | :----------------------- | :--------------------------------------------- |
| Build profile | `--Profile`              | Selects the configuration-driven build profile |
| Variant       | `--Variant`              | Selects an Element variant (e.g. Sky pages)    |
| Dry run       | `--DryRun`               | Preview changes without writing                |
| Check         | `--Check`                | Verify generated output without rewriting      |
| Scope         | `--Only` / `--Ecosystem` | Restrict a pass                                |

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Maintain) |
[Report an Issue](https://github.com/CodeEditorLand/Maintain/issues)
