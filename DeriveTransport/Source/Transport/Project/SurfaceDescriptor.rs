//! # DeriveTransport::Transport::Project::SurfaceDescriptor: the canonical SurfaceDescriptor projection
//!
//! ## Contract
//!
//! - `Derive::Fn(Model, LandRoot) ->
//!   Result<Vec<Common::Notice::SurfaceDescriptor>, String>` projects one
//!   canonical `Common::Notice::SurfaceDescriptor` (`Container<SurfaceKind>` /
//!   `Row<SurfaceKind>`: `NoticeID` identity + `Body:
//!   Surface::Descriptor::Struct`) row per typed VS Code surface member from
//!   the existing owners: transport manifest entries and channels, derived
//!   `MainThreadProtocol` rows, EffectClaims rows, derived `Surface` rows,
//!   `ProviderRegistration` families, `ObjectOwnership` families, `ContextKey`
//!   rows, `FeatureGraph` nodes, `VSCodeDTSSurface` declarations (every
//!   top-level namespace, including ambient declarations without `export`)
//!   verified against the typed `VSCodeAPI` keys so every typed key has a
//!   canonical row and an uncovered key refuses derivation (never an API-only
//!   routing descriptor), the Air daemon gRPC `AirService` RPCs parsed from
//!   `Element/Air/Proto/Air.proto` (ExternalProtocol / RequestResponse rows; no
//!   hand table) and one capability `Service` row per FeatureCore capability
//!   classified by the one `FeatureCore::Service` owner
//!   (Kind/Pattern/Owner/Tier/Host/Strategy/Implementation; Family `Service`).
//! - Command rows project the Rest contribution dispatch rows
//!   (`Store::Derived::ContributionRegistry` keys `Command/*`) through
//!   `CommandDispatch::Rows`: one `Contribution:Command.<ID>` row per unique
//!   command id with `Provider` = dispatch class, `ReplyPolicy` = reply shape,
//!   `Owner` = mapped owning plane, `Guard` = `OwnerGate:<dispatch owner>`
//!   (`;Reason:<reason>` when typed), `Match` = `Source:<source>;Side:<merged
//!   side>`, `Tile` = `Command`, and Disabled rows as Implementation Disabled /
//!   State Owned / Verification None; missing, duplicate, unbound or stale
//!   dispatch rows refuse the derivation.
//! - Every row carries the closed `SurfaceKind` and `Pattern`, the typed
//!   address `<SurfaceKind>:<Shape>.<Member>`, TS/contract type signature,
//!   owner, codec, reply/effect/guard/scope policy, capability/tier,
//!   provenance, tests anchor, family/source, Verified Contract Unit state
//!   (`State`, `Implementation`, `Verification`) and portable `Weight`.
//! - Policy rows formerly projected by the retired DispatchGraph live here:
//!   - `SwallowPolicy` rows (Shape `Swallow`, Member = pattern, Family
//!     `SwallowPolicy`) carry the routing label `SWALLOW:<Owner>` or
//!     `DISCARD:<Owner>` in `Guard` and `SwallowPolicy` in `EffectPolicy`;
//!   - `SkyEvent` rows (Shape `SkyEvent`, Member = wire, Family `SkyEvent`) are
//!     the Sky bridge/dispatch event rows;
//!   - `Reverse` rows carry the proxy ID in `Handle` and the proxy interface in
//!     `Key` for `ReactorSchema::Reverse` / `ReactorParity`;
//!   - `DisablePolicy` rows project `Common::Disable::Policy` (3 Witness
//!     selections + 2 Retained suffixes) as `Implementation::Disabled`,
//!     `State::Owned`, `Verification::None` owned disable decisions (`Owner`
//!     Rest, `Source` `Common::Disable::Policy`);
//!   - `BuiltInShippingPolicy` rows (`BuiltInPolicy::Rows`) project one row per
//!     upstream built-in extension and one per upstream `product.json`
//!     `builtInExtensions` pin from `Store::Upstream::ContributionExtension`,
//!     the typed `Rest::Exclude::BuiltIn` shipping decision and upstream
//!     `product.json` (`proposals` grant policy,
//!     `builtInExtensionsEnabledWithAutoUpdates`, package-closure fields).
//! - `ProductIdentity` and `EnvironmentInput` rows
//!   (`EnvironmentIdentity::Rows`) project one row per
//!   `Common::Generated::ProductIdentity::Identity_Fields` field from the
//!   product identity projection and one row per
//!   `Hosted::Environment::Registry` `Scope::Baked` build-only input.
//! - Derived `Surface` rows classify effective provider: an `Override` row from
//!   `ExtensionAPI` (manual-tile `Native`, tile/handler `Relay`, typed
//!   `Discard` disabled decision, explicit `Passthrough`) sets `RowState`
//!   `Override`; `Native` is native glue (`Implementation::Native`), `Relay` is
//!   the shared-owner bridge (`Implementation::Bridge`), `Discard` is an
//!   explicit typed `Disabled` decision (`State::Owned`, `Verification::None`,
//!   effect policy `Disabled`) and every other provider is stock-owned. No-sink
//!   route policy rows (`Family` `NoRendererSink`, `Shape` `Capability`,
//!   `Member` `NoRendererSink:<Route>`) come from
//!   `Common::Surface::Policy::NoSink_Routes` and carry `ReplyPolicy`
//!   `RefuseNoRenderer`; the route-local `AwaitRenderer` MainThread rows carry
//!   the same typed refusal reply policy.
//! - `Store::DerivedRows::Fn` maps the same rows to
//!   `Store::Derived::Kind::SurfaceDescriptor` rows plus one `Summary`
//!   measurement row, one `RowKind = Edge` row per universal Graph edge and one
//!   `GraphSummary` row; `Render::Rust::Fn` and `Render::TypeScript::Fn` emit
//!   the typed Rust and TypeScript projections from the same rows and append
//!   the universal Graph edges (`SurfaceGraph`), typed edge accessors, graph
//!   evaluator and consumer OwnerGate/Router/Codec/EffectLedger lookups.
//! - The canonical `VSCodeAPI` family derives from the `VSCodeDTSSurface` pairs
//!   (every top-level namespace, including ambient ones without `export`, keeps
//!   its overload-indexed row identity) and verifies every
//!   `Store::Upstream::VSCodeAPI` typed key has a canonical pair. An uncovered
//!   typed key refuses derivation; no typed-only surface row is synthesized and
//!   no API-only routing descriptor exists.
//! - `MUST` derive only from upstream facts and existing typed owners; no
//!   hand-maintained descriptor table exists (mechanism: reads
//!   `Store::Upstream` and `Store::Derived` plus Common tables).
//! - Declares the leaves: `Derive` (`Fn`), `Store` (`DerivedRows`, plus
//!   `TextColumn`/`UnsignedColumn`), `Render` (`Rust`/`TypeScript`, plus
//!   `ColumnNames`/`Field`/`ColumnIdentifier`), `BuiltInPolicy` (`Rows`),
//!   `CommandDispatch` (`Rows`), `EnvironmentIdentity` (`Rows`), and the
//!   internal `Row`, `Cell`, `Classify`, `Identifier`, `LanguageFeature` and
//!   `Parse` helpers.
//!
//! ## Limits
//!
//! - Descriptor derivation only; emission and publishing live in
//!   `CodegenTransport::Output::Transport::Fn` and validation lives in
//!   `Common::Surface::Validate`.
//! - Every row's `Provenance` carries the stored upstream fact identity
//!   (`upstream=<version>@<digest>` from `Store::Upstream::FactSnapshot`) when
//!   known; version overlays are classified by
//!   `Rest::Fact::Upstream::Compatibility` (universal
//!   `Common::Surface::Gap::Graph` nodes/edges), never a hand-maintained
//!   version table.

#[path = "SurfaceDescriptor/BuiltInPolicy.rs"]
pub mod BuiltInPolicy;

#[path = "SurfaceDescriptor/Cell.rs"]
mod Cell;

#[path = "SurfaceDescriptor/Classify.rs"]
mod Classify;

#[path = "SurfaceDescriptor/CommandDispatch.rs"]
pub mod CommandDispatch;

#[path = "SurfaceDescriptor/Derive.rs"]
pub mod Derive;

#[path = "SurfaceDescriptor/EnvironmentIdentity.rs"]
pub mod EnvironmentIdentity;

#[path = "SurfaceDescriptor/Identifier.rs"]
mod Identifier;

#[path = "SurfaceDescriptor/LanguageFeature.rs"]
mod LanguageFeature;

#[path = "SurfaceDescriptor/Parse.rs"]
mod Parse;

#[path = "SurfaceDescriptor/Render.rs"]
pub mod Render;

#[path = "SurfaceDescriptor/Row.rs"]
mod Row;

#[path = "SurfaceDescriptor/Store.rs"]
pub mod Store;
