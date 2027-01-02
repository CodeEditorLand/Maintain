//! # CodegenSkyBridgeAdapters::SkyBridgeAdapters: emit the typed Sky bridge adapters
//!
//! ## Contract
//!
//! - `Run::Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the typed Rest
//!   protocol rows (`Store::Upstream::VSCodeProtocol` in
//!   `Target/Knowledge.redb`), the typed ownership and wire rows in
//!   `Store::Derived::Kind::Enum::MainThreadProtocol`
//!   (`Target/Knowledge.redb`), and the authored
//!   `Element/Maintain/Configuration/Codegen/SkyBridgeAdaptersPolicy.json`;
//!   render the typed Sky bridge adapter projection as split TypeScript modules
//!   with per-family registration tables, DTO decoders, a typed handle map, and
//!   owner/origin guards; write the compatibility barrel
//!   `Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters.ts` plus
//!   `SkyBridgeAdapters/Shared.ts`, `SkyBridgeAdapters/MethodRows.ts` and one
//!   `SkyBridgeAdapters/<Family>.ts` module per policy family through
//!   `Generator::Codegen::Engine::Emit::Write` only when bytes differ and
//!   `DryRun` is false; the shared write stage gates each changed `.ts` output
//!   once at its real Sky path so relative imports resolve. Shared is emitted
//!   first so later modules can resolve `./Shared.js` on a clean tree.
//! - `MUST` derive every method row (parameters, return type, register/event
//!   flags, wire name, owner, explicit `RawRelay`/`MountainForward`/`Guard`/
//!   `Origin`) from the Rest facts plus the generated MainThreadProtocol rows,
//!   never from hand-authored method lists (mechanism: `Methods_For_Shape`
//!   joins facts with `ProtocolRows`).
//! - `MUST` refuse a policy family whose shape is absent from facts, a method
//!   without an explicit owner/wire/RawRelay/MountainForward/Guard/Origin row,
//!   a provider row naming an upstream register method that does not exist, or
//!   an unknown decoder type (mechanism: collected `Errors` return
//!   `Enum::Manifest` before rendering).
//! - `MUST` derive `StockOwnsExtHost` from `RawRelay && !MountainForward` and
//!   the native guard from the explicit `Guard`/`Origin` rows, never from an
//!   `Owner` heuristic (mechanism: `Render_Family`).
//! - Every split module probes the shared `Hosted::Stage::Cache` through
//!   `Emit::Skip::Begin` with the canonical facts/policy/protocol-row material,
//!   renderer identity and producer before rendering; when every module hits
//!   whose existing output still has its recorded SHA-256 the render is skipped
//!   entirely, and a miss renders only the missed modules (family modules in
//!   parallel on the bounded ordered pool), writes each missed module through
//!   the one write stage in declaration order and records the pre-render marker
//!   on a real run.
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives
//!   `DryRun`).
//! - No JSON artifact is emitted: the policy is an authored input overlay and
//!   the typed TypeScript projections are the consumer surface. The barrel
//!   re-exports every split module so existing consumers keep their imports;
//!   family-specific consumers import the family module directly to avoid
//!   evaluating the other families and the method-row table.
//!
//! ## Limits
//!
//! - Does not compile-check the rendered TypeScript itself; the shared write
//!   stage gates each changed `.ts` output once at its real path.
//! - Does not publish a new redb row kind; ownership/wire rows stay owned by
//!   `MainThreadProtocol` and are consumed here as typed derived rows.
//! - The policy names DOM relays, registry keys and payload field paths; Sky
//!   channels derive from the generated SurfaceDescriptor SkyEvent rows (the
//!   former policy Channels overlay was retired in task-185); all protocol
//!   method facts come from Rest.
//!
//! ## Hierarchy
//!
//! - `Run`: public entry leaf (`pub fn Fn(LandRoot, DryRun)`).
//! - `Constants`: authored constants module split into one-const leaves.
//! - Data leaves: `Generated_Bullet`, `Family_Declaration`, `Family_Declarations`
//!   (static rows), `Parameter_Row`, `Method_Row` (struct + `Registration`),
//!   `Protocol_Row`.
//! - Helper leaves: `Module_Header`, `Family_Header`, `Str`, `Quote`, `Bool`,
//!   `Read_Protocol_Rows`, `Row_Text`, `Row_Flag`, `Provider_Minted`, `Parameters`,
//!   `Methods_For_Shape`, `Uniform_Owner`, `Intern`, `Render_Channel`, `Access`,
//!   `Predicate`, `Annotation`, `Render_Decoder`, `Render_Family`, `Render`.

pub mod Constants;

pub mod Generated_Bullet;

pub mod Module_Header;

pub mod Family_Declaration;

pub mod Family_Declarations;

pub mod Family_Header;

pub mod Parameter_Row;

pub mod Method_Row;

pub mod Protocol_Row;

pub mod Run;

pub mod Str;

pub mod Quote;

pub mod Bool;

pub mod Read_Protocol_Rows;

pub mod Row_Text;

pub mod Row_Flag;

pub mod Provider_Minted;

pub mod Parameters;

pub mod Methods_For_Shape;

pub mod Uniform_Owner;

pub mod Intern;

pub mod Render_Channel;

pub mod Access;

pub mod Predicate;

pub mod Annotation;

pub mod Render_Decoder;

pub mod Render_Family;

pub mod Render;

