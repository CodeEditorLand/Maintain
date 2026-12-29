//! # Boundary: the Maintain plane boundary gate
//!
//! ## Contract
//!
//! - `Contract::Plane::Const`: `"Maintenance"` - Maintain is the
//!   maintenance/control plane, not a Product Element, Research/Driver, Probe,
//!   Parity agent or Water/Route owner.
//! - `Contract::Owner::Const`: `"Maintain"` - one owner for maintenance acts.
//! - `Contract::ForbiddenTokens::Const`: research/driver/Water artifacts
//!   Maintain must never reference (`Keys.json`, `Keys.rs`, `Research/`,
//!   `Classification.json`, `RouteState.json`, `Coverage.json`, `Parity.json`,
//!   `Replay.json`, `Unobservable.json`, `Water Emit`).
//! - `Contract::ForbiddenDeps::Const`: crates Maintain must never depend on
//!   (`Water`, `Schema`, `Policy`, `Extension`, `Harness`, `Oracle`, `Shock`,
//!   `Coverage`, `Parity`, `Reverse`, `Flow`, `Addon`, `Script`, `Compile`,
//!   `Keys`, `Research`, `Driver`).
//! - `Scan::Scan_Text::Fn(Text) -> Vec<(usize, &'static str)>`: line-numbered
//!   hits of a forbidden token in code lines; `//` comments are not facts.
//! - `Manifest::Deps_Of::Fn(Manifest) -> Vec<String>`: forbidden dependency
//!   names declared under `[dependencies]`, `[build-dependencies]` or
//!   `[dev-dependencies]`.
//! - `Manifest::Package_Deps_Of::Fn(Manifest) -> Vec<String>`: forbidden
//!   package names declared under `dependencies`, `devDependencies`,
//!   `peerDependencies` or `optionalDependencies` in a `package.json` manifest.
//! - `Contract::ElementForbiddenFiles::Const`: research/driver/Water artifact
//!   files no Element may keep under its own tree (`Keys.json`, `Keys.rs`,
//!   `Classification.json`, ledgers and generated contracts).
//! - `Report::Fn(LandRoot) -> Result<Summary::Struct, String>`: scans
//!   Maintain's `Configuration/Source` (and `Override`/`Generated` when
//!   present) and `Cargo.toml`, checks forbidden references, files,
//!   dependencies and `pub use` facades.
//! - `Report::Summary::Passed`: no forbidden references, files, dependencies or
//!   facades.
//! - `Elements::Fn(LandRoot) -> Result<Vec<ElementSummary::Struct>, String>`:
//!   audits every Element for its README plane/owner declaration, forbidden
//!   references, files, `Cargo.toml` dependencies, `package.json` dependencies,
//!   `pub use` facades and typed `Store::Derived::Kind::WaterEmitState` emit
//!   state read from `Target/Knowledge.redb`; Mountain's Water tree is audited
//!   at `Configuration/Generated/Water`, while Vine and Cocoon keep their own
//!   `Configuration/Generated`.
//! - `Check::Check_Elements::Fn(LandRoot) -> Result<String, String>`: hard
//!   cross-Element gate over `Elements`.
//! - `Check::Fn(LandRoot) -> Result<String, String>`: hard gate.
//! - `MUST NOT` read a Water/Route ledger or Research/Keys artifact to decide:
//!   the gate is a static boundary check over Maintain itself.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; only `//` comments are stripped.
//! - Skips `Target`, `node_modules` and `.git` while walking.
//! - Does not validate Maintain's behaviour; it proves only that Maintain stays
//!   on the maintenance/control side of the boundary.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Check;

pub mod Contract;

pub mod Elements;

pub mod Manifest;

pub mod Report;

pub mod Scan;
