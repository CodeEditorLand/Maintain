# **Maintain**

The Rust maintenance toolkit for Land - CLI for policy, update, format, codegen,
release, build, run and eliminate.

[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](https://github.com/CodeEditorLand/Maintain/tree/Current/LICENSE)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)

---

## Overview 📋

`Maintain` is the single Rust entry point for Land maintenance: the dependency
policy, the repositories, the manifests, the dependency update, format, codegen,
script, release, integration, inventory, test, transfer, debug, build, run and
eliminate passes.

The source tree is **atomic**: one independent definition per file, addressed by
`Source/[Context]/[Operation]/[Relation...]/Subject.rs`, with the kind named by
the export (`Fn`, `Struct`, `Enum`, `Const`, `Trait`, `Type`). Every file's
`//!` doc states its contract, so the path grammar and the module docs are the
architecture.

## CLI ⌨️

Every command, long flag and value-enum spelling is **PascalCase**.

| Verb                                   | What it does                                                                                                                                 |
| -------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `Policy`                               | Print the resolved policy.                                                                                                                   |
| `Scopes`                               | List the manifests the policy lets the pass see.                                                                                             |
| `Repository <Operation>`               | Inspect or repair the tree's git repositories (see below).                                                                                   |
| `Update [Operation]`                   | Plan, apply or inspect the dependency update (`Plan`, `Apply`, `Install`, `Pin`, `Verify`, `Tools`, `Scopes`).                               |
| `Format [--Only]`                      | Format the tree: line endings, Markdown tables and the four language passes (`Shell`, `Rust`, `Prettier`, `Python`, `Markdown`, `Dos2Unix`). |
| `Codegen <Operation>`                  | Run a generator (`Product`, `Identity`, `Route`, `Sync`).                                                                                    |
| `Documentation [Operation]`            | Build or verify the rustdoc tree of every Element (`Render`, `Verify`; `--Only` to restrict).                                                |
| `Script <Operation> [Action]`          | Run an environment or release script (`Profile`, `Environment`, `Marker`, `Clean`, `Capture`, `Sign`).                                       |
| `Release --Version`                    | Plan or write a release.                                                                                                                     |
| `Integration [--Apply]`                | Print the branch state every integration decision reads.                                                                                     |
| `List`                                 | List every crate and package.                                                                                                                |
| `Test [--Check]`                       | Run the crate's tests, or check it, through cargo.                                                                                           |
| `Transfer --Source --Destination`      | Copy one tree into another, only the files that differ.                                                                                      |
| `Debug`                                | Print the resolved policy, the repositories and the manifests.                                                                               |
| `Build <Command>`                      | Run the configuration-driven build (`Build`, `ListProfiles`, `ShowProfile`, `ValidateProfile`, `Resolve`).                                   |
| `Run <Command>`                        | Run the configuration-driven development server.                                                                                             |
| `Eliminate`                            | Inline single-use Rust `let` bindings across a file or tree.                                                                                 |
| `Dev`                                  | Print the records captured by the development telemetry ring.                                                                                |
| `Graph [--Path]`                       | Parse a graph file, validate it, print its digest, node degrees and roots/leaves; without `--Path`, validate Maintain's own assembly graph.  |
| `Assembly [--Path]`                    | Parse an assembly file, check it and print its digest; without `--Path`, check Maintain's own assembly and print its graph counts.           |
| `Material --Path`                      | Parse a material file, check it and print its address.                                                                                       |
| `Provider --Path`                      | Parse a provider file, check its qualification and print its operation.                                                                      |
| `Cell --Path`                          | Parse a cell file, check it and print its digest.                                                                                            |
| `Manifest --Path`                      | Read a Factory expansion manifest, check it and print its record count and digest.                                                           |
| `Catalogue`                            | Validate and list every Division/Operation address in the Materia catalogue.                                                                 |
| `Census [--Tree] [--Out] [--By-Crate]` | Count Rust files, lines, tests and panic-prone tokens; `--Out` writes the report, `--By-Crate` reports per Element/Shared crate.             |
| `Gate [--Out]`                         | Run the shared-model validation gates (catalogue, assembly declaration/graph, Backplane fold) and report pass/fail.                          |
| `Declare --Path [--All]`               | Parse authored declarations; Error declarations validate code/message grammar, `--All` lists every declaration.                              |
| `Activation --Path`                    | Parse an activation file, check it and print its digest.                                                                                     |
| `ReceiptFile --Path`                   | Parse an activation receipt file, check it and print its digest.                                                                             |
| `Invocation --Path`                    | Parse an invocation file, check it and print its digest.                                                                                     |

`Repository` dispatches one operation over the whole tree. The closed set is
`Status`, `Init`, `Branch`, `Merge`, `Rebase`, `Sync`, `Configure`, `Modules`,
`License`, `Reset`, `Identity`, `Setting`, `Default`, `Rename`, `Absorb`,
`Garbage`, `CommitGraph`, `Pin`, `PruneRemote`, `Hooks` and `Save`. `Rebase`
brings every `Integration` up to its `Current`: a strict ancestor is
fast-forwarded, a patch set is replayed onto `Current`, and `Current` itself is
never written.

```bash
# Format the tree; print the per-pass counts and change nothing.
Maintain Format --DryRun

# Update every ecosystem from the policy.
Maintain Update --Mode Outdated --Ecosystem Cargo --DryRun

# Build the debug-mountain profile.
Maintain Build --Profile debug-mountain

# Start the development server.
Maintain Run --Profile debug-mountain

# Inline single-use bindings in one tree.
Maintain Eliminate --Path ./Source --Glob '**/*.rs' --DryRun
```

The `Land/package.json` scripts `Format` and `Update` call `Maintain Format` and
`Maintain Update`, so `dum Format` / `dum Update` (or `pnpm run Format` /
`pnpm run Update`) use the same PascalCase surface.

## Architecture 🏗

`Source/Library.rs` is the crate root (a schema index over the contexts);
`Source/Main.rs` is the binary entry point. The contexts are:

`Build`, `CLI`, `Codegen`, `Configuration`, `Debug`, `Derive`, `Documentation`,
`Eliminate`, `Format`, `Identity`, `Integration`, `Inventory`, `Knowledge`,
`Manifest`, `Oracle`, `Policy`, `Query`, `Release`, `Repository`, `Run`,
`Runtime`, `Script`, `Test`, `Transfer`, `Update`.

| Context                 | Role                                                                                                                    |
| ----------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| `Source/Build/`         | The configuration-driven build: profiles, Tauri invocation, TOML/JSON/plist editing, the Rhai engine, target detection. |
| `Source/Run/`           | The development run: the dev server, environment merge, profile resolution, process handling.                           |
| `Source/Eliminate/`     | The AST inliner: `syn` + `prettyplease`, the span-splice path and the safety predicates.                                |
| `Source/Configuration/` | `.vscode/land-config.json`: the profile, workbench, feature and environment model.                                      |
| `Source/Policy/`        | `Policy.json`: the resolved policy and its sections.                                                                    |
| `Source/Update/`        | The plan/apply/refuse decision and the tooling inventory.                                                               |
| `Source/Repository/`    | The git operations: status, hooks, sync, absorb, garbage, commit-graph, prune.                                          |
| `Source/Format/`        | The six formatting passes.                                                                                              |
| `Source/Codegen/`       | The four generators.                                                                                                    |
| `Source/Documentation/` | The rustdoc trees: the per-Element and aggregate render, and the currency check.                                        |
| `Source/Script/`        | The six environment and release scripts.                                                                                |
| `Source/Release/`       | The version, the members and the notes.                                                                                 |
| `Source/Integration/`   | The branch-state plan.                                                                                                  |
| `Source/Inventory/`     | The manifest inventory.                                                                                                 |
| `Source/Test/`          | The cargo test/check wrapper.                                                                                           |
| `Source/Transfer/`      | The tree copy.                                                                                                          |
| `Source/Debug/`         | The diagnostic dump.                                                                                                    |
| `Source/Runtime/`       | The `Error` enum, the one process seam (`Command`), `Root/Resolve`.                                                     |
| `Source/CLI/`           | The one PascalCase parser and dispatch.                                                                                 |

External contracts are pinned, not renamed: `Policy.json` keys, environment
variables, external tool arguments and file paths keep their shipped spelling.

## Verification ✅

From `Land/`:

```sh
cargo fmt -p Maintain -- --check
cargo check -p Maintain --all-targets
cargo test -p Maintain
cargo clippy -p Maintain --all-targets -- -D warnings
```

## License

[CC0-1.0](https://github.com/CodeEditorLand/Maintain/tree/Current/LICENSE)
