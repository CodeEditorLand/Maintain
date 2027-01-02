//! # Registry: the one typed registry of codegen verbs, derivation gates and validators
//!
//! ## Contract
//!
//! - Holds Maintain's function-pointer registry rows: `Codegen::Verb::Struct`
//!   and `Codegen::Verbs::Fn()`, `Derivation::Gate::Struct` and
//!   `Derivation::Gates::Fn()`, `Validator::Struct` and `Validators::Fn()`, the
//!   derived `Codegen::Operations::Fn()` / `Codegen::Find::Fn()` /
//!   `Codegen::Help::Fn()` consumers, `Drift::Findings_From::Fn` /
//!   `Drift::Findings::Fn()` and `Drift::Validate::Fn()`.
//! - The pure generation-registry data tables (`Schema`/`Generation_Schema`,
//!   `Owner`, `Ledger_Finding`, `Section`, `Ledger_Row`, `Generator`,
//!   `Derivation`, `Extra_Artifact`, `Input_Kind`/`Input_Declaration` and
//!   `Declare_*`, `CLI_Kind`/`CLI_Verb`, `Owners()`, `Findings()`,
//!   `Overlaps()`, `Emission_Exemptions()`, `Emission_Baselines()`,
//!   `Generators()`, `Derivations()`, `Other_Artifacts()`, `Find_Derivation()`,
//!   `CLI_Verbs()`) live in the lower `::GeneratorRegistry` owner so the
//!   `Implementation` leaf crate and every other lower consumer read them
//!   without Maintain.
//! - `Ledger`: the owned in-memory generation-ledger view derived from the same
//!   `Projection::Rows()` that renders `Store::Derived::Kind::
//!   GenerationRegistry` rows for cross-Element consumers such as Exchange (no
//!   parallel ledger mapping and no JSON round-trip).
//! - `Codegen::Verbs::Fn()`: every `Codegen::Engine::Verb::Enum` spelling with
//!   its clap help description, enum order, build-operation order (or explicit
//!   non-operation classification) and dispatch function pointer. The owned
//!   generator ledger id is derived from the single `Generators()` `Verb` link
//!   through `Codegen::Ledger_ID::Fn()`; no verb row authors it twice.
//! - `Derivation::Gates::Fn()`: every `Gate::Derivation::Fn` outcome with its
//!   runner and declared inputs.
//! - `Validators::Fn()`: every `Validate::Registry::All` checker with its
//!   runner and declared inputs.
//! - `Drift::Findings::Fn(Root)`: fails on any missing, duplicate, unexpected
//!   or drifted row/section between the published `DerivedGenerationRegistry`
//!   rows and these typed tables (no JSON round-trip).
//! - `Drift::Validate::Fn()`: structural and cross-table checks (duplicates,
//!   empty columns, policy vs outputs, certificate in outputs, codegen verb
//!   links, operation/enum order, gate resolution, behavior domain id/version).
//!   It covers `Generators()`, `Derivations()` and `Other_Artifacts()` (Rest
//!   fact families, generated VS Code absorption consumers and the shared
//!   template/build/registry artifacts), sharing one ledger-id namespace and
//!   one gate-resolution table across derivations and other artifacts.
//!
//! ## Limits
//!
//! - Behaviour stays typed in its owner: `Catalog::Behavior::List::Fn` holds the
//!   per-domain Run/Emit/Check closures, `Codegen::Engine::Run::Fn` calls the
//!   `Run` pointer on the matching `Codegen::Verb::Struct`, and gate/validator
//!   runners stay in their modules. This module is the single metadata source.
//! - `Verb::Enum` and `Operations::Const` remain Rust/clap declarations;
//!   `Drift::Validate::Fn()` and `Test/Derivation/Registration.rs` compare them
//!   against `Codegen::Verbs::Fn()` (names, help docs, enum order, operation
//!   order) so a hand edit that diverges fails the gate/test.
//! - `Gate::Fn` rows and `Gate::Generation` checks are not in
//!   `Derivation::Gates::Fn()`; ledger `Gate` names owned by `Gate::Fn` resolve
//!   through `Gate.rs` source membership exactly as before.
//!
//! Because: generators, derivations, gates, validators and CLI verbs used to be
//! hand-edited in several lists and drifted; one typed table renders the ledger
//! and drives catalog, codegen dispatch, gate rows, validator rows and pins.
//!
//! Schema index: `Registry` declares its children and owns no definition of its
//! own.

pub mod Anchor;

pub mod Codegen;

pub mod Derivation;

pub mod Drift;

pub mod Ledger;

pub mod Projection;

pub mod Validator;

pub mod Validators;
