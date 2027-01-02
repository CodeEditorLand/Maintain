//! # Implementation: the derived implementation-state ledger leaf
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, InFlight:&[Flight]) -> Result<Ledger, String>`: derive
//!   one row per surface, RPC dispatch method, IPC handler, effect claim,
//!   reverse route, Track domain, Relay method, Sky event, Common channel, Rest
//!   surface and Rest proxy from the committed tables and facts, merge the
//!   override table over the generated surface table, mark the three RPC gaps
//!   `Missing`, mark rows whose path is inside an active change scope
//!   `InFlight`, and return the ledger with states, transitions, invariants,
//!   sources, module trees, counts, pins, candidates and the static
//!   verification record.
//! - `Rows::Fn(&Ledger) -> Vec<Store::Derived::Row::DerivedRowType>`: project
//!   every ledger section into typed `Derived::ImplementationState` rows.
//! - `Rows::Publish(LandRoot, InFlight) -> Result<usize, String>`: the
//!   `Maintain.Implementation` stage. It derives one declared input identity
//!   (`Declared::Identity`) from the single declared input list
//!   (`Declared::All`, also used by `Derive::Fn` for its `Sources` and reads),
//!   probes `Hosted::Stage::Cache` with
//!   `::Generator::Provenance::Digest::Declared::Outputs_Current::Fn` on
//!   `Target/Knowledge.redb#DerivedImplementationState`, and skips the
//!   derivation scan when the identity matches and the recorded output is
//!   current (stage telemetry `Hit`/`Current`/`Changed:false`, `Ok(0)`). On a
//!   write-path output-missing/changed miss the recorded section object is
//!   verified and restored through `Provenance::Digest::Section::Restore_Stage::Fn`
//!   before the derivation runs; a refused restore, cold, input-changed,
//!   generator-changed or configuration-changed probe runs the derivation and
//!   `Store::Derived::Replace` as before and records the marker and section
//!   bytes in `Hosted::Stage::Cache::Manager_Of(LandRoot)` (no parallel cache).
//!   The input identity covers every declared file/tree/directory digest, the
//!   canonical row digest of each logical Rest fact key (`schemas`, `surfaces`,
//!   `proxies`, `services`, `channels`, `events`, and `commands` read by the
//!   transport derivation) resolved to its typed Store family through
//!   `Read::JSON`, the derived row sections (`DerivedSurface`,
//!   `DerivedProtocol`, `DerivedMainThreadProtocol`) resolved through the
//!   provenance section digest, the Common Domain Route source tables, the
//!   serialized `InFlight` overlay, the registry owner version
//!   (`ID@Version@Schema`), and the stage configuration digest.
//! - `Write(LandRoot:&Path, InFlight:&[Flight]) -> Result<(), String>`: derive
//!   the ledger and replace the typed `Derived::ImplementationState` rows in
//!   `Target/Knowledge.redb`; no JSON artifact is written.
//! - `MUST` derive every row from an existing table or fact; the ledger holds
//!   no surface list of its own (mechanism: the typed `Derived::Surface` and
//!   `Derived::Protocol` rows, `Table`, `Claims`, `Wires`, `JSON`,
//!   `DeriveReverse::Reverse::Fn`, `DeriveSkyChannel::SkyChannel::Rows` and
//!   `Common::Domain::Route`).
//! - `MUST` merge overrides by surface so one surface has one effective row;
//!   the override provider wins and the stage records `Authored` (mechanism:
//!   the `Effective` map insertion order).
//! - `MUST` keep `InFlight` an overlay: the derived `State`, `Provider` and
//!   `Stage` are retained and only `InFlight`/`Task` change (mechanism:
//!   `Mark`).
//! - `MUST` keep every evidence path relative to the Land root and check the
//!   handler file exists before calling a handler `Implemented` (mechanism:
//!   `LandRoot.join` and `is_file`).
//! - `MUST` count unique surfaces in `ModuleTree` rows: the `NATIVE` handler
//!   rows repeat `SURFACES` rows, so `SurfaceRows` and `Missing` are derived
//!   from the deduplicated generated surface set (mechanism: `BBTreeSet` over
//!   `GeneratedRows`).
//! - Refuses an unreadable or unparseable source as `Err(String)` naming the
//!   path (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The ledger is a static snapshot; it does not run a build, test, git or
//!   process probe.
//! - Channel `Authored` rows are wires without a `HandlerRegistry` entry that
//!   are covered by a parsed `DispatchMatch` prefix guard, exact arm literal,
//!   `Store::Foundation::Vocabulary::IPC` constant or the invoke entry; a wire
//!   with no handler and no dispatch coverage is `Missing`.
//! - Dispatch coverage is a static text scan of `DispatchMatch.rs`; helper
//!   routers reached from an arm are not followed.
//! - The active snapshot (`InFlight`) is caller-supplied; it is not read from a
//!   repository file. Element-wide catch-all scopes are not used for the row
//!   overlay.
//! - Rest schemas (105 MB) and the large events/services/channels facts are
//!   counted, not row-enumerated.
//! - The stage cache is advisory and keyed by declared input content: a changed
//!   input row, file, directory or in-flight overlay changes the key and forces
//!   a fresh derivation; a missing or changed output section also forces a
//!   fresh derivation and republish. Gate checks always derive fresh and never
//!   accept a cached result.
//! - Reverse route rows come from the typed `DeriveReverse::Reverse::Fn` owner
//!   and Sky channel listener rows from the typed
//!   `DeriveSkyChannel::SkyChannel::Rows` owner; the generated
//!   `ReverseRoutes.ts` and `SkyChannels.ts` text formats are not parsed here.
//!
//! Because: the implementation state is a projection of the tables the owners
//! already generate; duplicating those lists in a monitor would create a
//! second source of truth that drifts on the next generation.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[macro_use]
pub mod Lexeme;

#[path = "Implementation/Derive.rs"]
pub mod Derive;

#[path = "Implementation/Declared.rs"]
pub mod Declared;

#[path = "Implementation/Parse.rs"]
pub mod Parse;

#[path = "Implementation/Read.rs"]
pub mod Read;

#[path = "Implementation/Record.rs"]
pub mod Record;

#[path = "Implementation/Surface.rs"]
pub mod Surface;

#[path = "Implementation/Table.rs"]
pub mod Table;
