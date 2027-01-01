//! # CodegenReverse::Reverse: the generated reverse route manifest and fact section
//!
//! ## Contract
//!
//! - `Render::Fn(Rows:&[Route::Struct]) -> Type<String>`: render the
//!   `ReverseRoutes` module as one shared string pool over the repeated
//!   `Shape`/`Proxy`/`Source` columns plus positional rows decoded at load by
//!   `DecodeReverseRouteRow`, deriving `Family` and `HandlerID` from the row
//!   exactly as `DeriveReverse::Reverse` does, and emit `ReverseRowCount`,
//!   `ReverseRouteCount`, `ReverseNotificationCount` and `ReverseRequestCount`
//!   from the same row list.
//! - `RenderPolicy::Fn(Rows:&[Route::Struct], Current:&str) -> Type<String>`:
//!   render the `RouteFacts` initialiser as a shared string pool over
//!   `Shape`/`Proxy` plus positional rows and splice only that initialiser span
//!   through `Syntactic::TypeScript::Rewrite::Fn::Fn`, leaving the authored
//!   policy sections byte-identical.
//! - `RenderProtocol::Fn(Protocol:&Project::Protocol::Struct) -> Type<String>`:
//!   render the typed `ReverseProtocol` projection (`ReverseProtocolProxies`
//!   and `ReverseProtocolShapes`) from the ExtHost protocol projection selected
//!   from the same Rest fact rows as one shared string pool over the
//!   `ID`/`Interface`/`Name`/`Methods` columns plus positional numeric rows
//!   decoded at load; exported interfaces, arrays, row order and values are
//!   unchanged. `RenderAdapters::Fn(Rows:&[Route::Struct]) -> Type<String>`
//!   renders `ReverseAdapters` the same way for every derived row with a shared
//!   `Key`/`Shape`/`Proxy`/`Parameters`/`Codecs`/`Mode` projection, positional
//!   rows and flat parameter/codec index arrays; the shared write stage gates
//!   each changed `.ts` output once at its real path.
//! - `Fn::Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: derive the rows and
//!   the ExtHost protocol projection through
//!   `DeriveReverse::Reverse::Fn::Derive`, render every output, write
//!   `Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts`,
//!   `Element/Cocoon/Source/Protocol/Generated/ReverseAdapters.ts` and
//!   `Element/Cocoon/Source/Protocol/Generated/ReverseProtocol.ts` through
//!   `Generator::Codegen::Engine::Emit::Write`, and write the `RouteFacts`
//!   section of `Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts`
//!   only when their bytes differ and `DryRun` is false; the changed authored
//!   policy is type-checked once through `Table::Validate` because it is
//!   written directly, while the shared write stage gates the emitted `.ts`
//!   outputs.
//! - `MUST` derive the facts, never read the committed `RouteFacts` as input
//!   (mechanism: `DeriveReverse::Reverse::Fn::Derive` ignores the generated
//!   section).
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
//! - The runtime registry consumes the generated rows as the dispatch surface:
//!   generated adapter rows own the transparent `Arguments`/`Single`/`Codec`
//!   default, hand-authored route modules own provider semantics and dynamic
//!   selectors, and the emitted rows must be regenerated after a policy or
//!   derivation change.
//! - Does not verify that every route key has sender evidence; `Source` records
//!   `HandTable` when no witness is found.
//! - `RenderPolicy` rewrites only the `RouteFacts` declaration initialiser; a
//!   policy text without that declaration or its initialiser is refused.
//! - Does not check the result of `create_dir_all`; the generated directory
//!   already exists in the tree.
//! - `ReversePolicy.ts` is authored except for the generated `RouteFacts`
//!   section, so that one section is compared and written directly; the shared
//!   write stage would stamp a second provenance banner and reformat the
//!   authored sections.
//!
//! Because: the manifest and the fact section are pure projections of
//! `DeriveReverse::Reverse`, so the build and `Codegen --Check` compare the
//! same bytes.
//!
//! Schema index: `Reverse` declares its children and owns no definition of its
//! own.

mod Constants;

pub mod Fn;

pub mod Render;

pub mod RenderAdapters;

pub mod RenderPolicy;

pub mod RenderProtocol;
