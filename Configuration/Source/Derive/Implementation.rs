//! # Derive::Implementation: the derived implementation-state ledger
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, InFlight:&[Flight]) -> Result<Ledger, String>`: derive
//!   one row per Water surface, RPC dispatch method, IPC handler, effect claim,
//!   reverse route, Track domain, Relay method, Sky event, Common channel, Rest
//!   surface and Rest proxy from the committed tables and facts, merge the
//!   override table over the generated surface table, mark the three RPC gaps
//!   `Missing`, mark rows whose path is inside an active change scope
//!   `InFlight`, and return the ledger with states, transitions, invariants,
//!   sources, module trees, counts, pins, candidates and the static
//!   verification record.
//! - `Rows::Fn(&Ledger) -> Vec<Store::Derived::Row::Type>`: project every
//!   ledger section into typed `Derived::ImplementationState` rows.
//! - `Write(LandRoot:&Path, InFlight:&[Flight]) -> Result<(), String>`: derive
//!   the ledger and replace the typed `Derived::ImplementationState` rows in
//!   `Target/Knowledge.redb`; no JSON artifact is written.
//! - `MUST` derive every row from an existing table or fact; the ledger holds
//!   no surface list of its own (mechanism: `Table`, `Claims`, `Wires`,
//!   `JSONArray`, `JSON`).
//! - `MUST` merge overrides by surface so one surface has one effective row;
//!   the override provider wins and the stage records `Authored` (mechanism:
//!   the `Effective` map insertion order).
//! - `MUST` keep `InFlight` an overlay: the derived `State`, `Provider` and
//!   `Stage` are retained and only `InFlight`/`Task` change (mechanism:
//!   `Mark`).
//! - `MUST` keep every evidence path relative to the Land root and check the
//!   handler file exists before calling a handler `Implemented` (mechanism:
//!   `LandRoot.join` and `is_file`).
//! - `MUST` count unique surfaces in `ModuleTree` rows: the generated table's
//!   `NATIVE` handler table repeats `SURFACES` rows, so `WaterRows` and
//!   `Missing` are derived from the deduplicated surface set (mechanism:
//!   `BTreeSet` over `GeneratedRows`).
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
//!
//! Because: the implementation state is a projection of the tables the owners
//! already generate; duplicating those lists in a monitor would create a
//! second source of truth that drifts on the next generation.

#[path = "Implementation/Derive.rs"]
pub mod Derive;

#[path = "Implementation/Parse.rs"]
pub mod Parse;

#[path = "Implementation/Path.rs"]
pub mod Path;

#[path = "Implementation/Read.rs"]
pub mod Read;

#[path = "Implementation/Record.rs"]
pub mod Record;

#[path = "Implementation/Surface.rs"]
pub mod Surface;

#[path = "Implementation/Table.rs"]
pub mod Table;
