//! # Codegen::Generator::Reverse: the generated reverse route manifest and fact section
//!
//! ## Contract
//!
//! - `Render::Fn(Rows:&[Route::Struct]) -> Type<String>`: compose the derived
//!   rows as `Syntactic::TypeScript::Model::Value::Enum::Array` of
//!   `ReverseRouteRow` objects and run the TypeScript `Read -> Compose ->
//!   Validate -> Render -> Diff` machine over the authored `Reverse.ts`
//!   skeleton, where OXC AST codegen owns the row layout, replacing
//!   `ReverseRoutes` (`as const` typed rows), `ReverseRowCount`,
//!   `ReverseRouteCount`, `ReverseNotificationCount` and `ReverseRequestCount`
//!   from the same row list.
//! - `RenderPolicy::Fn(Rows:&[Route::Struct], Current:&str) -> Type<String>`:
//!   compose the derived rows as a
//!   `Syntactic::TypeScript::Model::Value::Enum::Array` of `RouteFacts` objects
//!   and run the TypeScript `Read -> Compose -> Validate -> Render -> Diff`
//!   machine over the current `ReversePolicy.ts` text. OXC parses the module,
//!   constructs the `RouteFacts` initialiser AST, renders it through
//!   `oxc_codegen`, round-trips it and replaces only that initialiser span,
//!   leaving the authored policy sections unchanged.
//! - `RenderProtocol::Fn(Protocol:&Project::Protocol::Struct) -> Type<String>`:
//!   render the typed `ReverseProtocol` projection (`ReverseProtocolProxies`
//!   and `ReverseProtocolShapes`) from the ExtHost protocol projection selected
//!   from the same Rest fact rows and validate the TypeScript through
//!   `Codegen::Engine::Table::Validate`.
//! - `Fn::Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: derive the rows and
//!   the ExtHost protocol projection through `Derive::Reverse::Fn::Derive`,
//!   render every output, validate the TypeScript through
//!   `Codegen::Engine::Table::Validate`, write
//!   `Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts`,
//!   `Element/Cocoon/Source/Protocol/Generated/ReverseAdapters.ts` and
//!   `Element/Cocoon/Source/Protocol/Generated/ReverseProtocol.ts` through
//!   `Codegen::Engine::Emit::Write`, and write the `RouteFacts` section of
//!   `Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts` only when
//!   their bytes differ and `DryRun` is false.
//! - `MUST` derive the facts, never read the committed `RouteFacts` as input
//!   (mechanism: `Derive::Reverse::Fn::Derive` ignores the generated section).
//! - `MUST` count distinct keys (`ReverseRouteCount`), notification rows,
//!   request rows and all rows from the same row list (mechanism: one pass over
//!   `Rows`).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and the policy write follows the `if DryRun` early return).
//! - Refuses a derivation, rendering, validation or write failure as
//!   `Enum::Manifest` / `Enum::IO`.
//!
//! ## Limits
//!
//! - Does not switch the runtime dispatcher to the generated rows; Phase 1a
//!   keeps `Protocol/Reverse.ts` authoritative for handler behaviour and the
//!   parity test proves the derived metadata still equals it.
//! - Does not verify that every route key has sender evidence; `Source` records
//!   `HandTable` when no witness is found.
//! - The TypeScript machine patches existing declaration initialisers; a
//!   skeleton without one of the five declarations or its initialiser is
//!   refused.
//! - Does not check the result of `create_dir_all`; the generated directory
//!   already exists in the tree.
//! - `ReversePolicy.ts` is authored except for the generated `RouteFacts`
//!   section, so that one section is compared and written directly; the shared
//!   write stage would stamp a second provenance banner and reformat the
//!   authored sections.
//!
//! Because: the manifest and the fact section are pure projections of
//! `Derive::Reverse`, so the build and `Codegen --Check` compare the same
//! bytes.
//!
//! Schema index: `Reverse` declares its children and owns no definition of its
//! own.

mod Constants;

pub mod Fn;

pub mod Render;

pub mod RenderAdapters;

pub mod RenderPolicy;

pub mod RenderProtocol;
