//! # Contract::Families: upstream MainThread DTO families beyond StatusBar/SourceControl/Storage
//!
//! ## Contract
//!
//! - `Definition::Types()` is the second authored schema slice of the one
//!   `Maintain.Codegen.DTO` contract owner. It adds the remaining upstream
//!   MainThread DTO families: Terminal, Task, Debug, Notebook, Comments,
//!   Webview, Authentication, Telemetry, TreeView, Output, Configuration,
//!   Workspace, Chat (chat/agents/language model) and Testing. Every type is a
//!   `Contract::Model::Type_Def` pinned to its authoritative upstream
//!   `extHost.protocol.ts`/`shared/tasks.ts`/`testTypes.ts`/`views.ts`
//!   interface or to its Rust producer (`rust-dto` / `emit-keys`).
//! - `Definition::Inputs` lists the extra authoritative files the pins read;
//!   `Fold::Validate(Root)` runs the shared `Facts::Validate_Schema` and
//!   `Facts::Check_Pins` over the slice and returns the report + schema digest.
//! - `Fold::Fold(&mut Vec<Type_Def>)` appends the slice to `Facts::Types()` so
//!   the one existing renderer (`Contract::Render::{TypeScript, Rust}`) emits
//!   the typed Rust structs/serde and TS interfaces/codecs, and the one
//!   `Contract::Derived::Rows` projects every type into the existing
//!   `Store::Derived::Kind::Enum::CrossLanguage` redb rows. No second
//!   generator, renderer, row kind or artifact family is introduced.
//!
//! ## Limits
//!
//! - Upstream interfaces that use inheritance (`extends`) or namespace-nested
//!   serialized shapes are not pinned by the shared narrow parser: only the
//!   declared body is compared, so extended DTOs are left for a later wave
//!   instead of authoring a body that would drop inherited wire fields.
//! - `json` fields are opaque (`serde_json::Value` / `JSONValue`); their inner
//!   shape is owned by the URI, enum and markdown codecs.
//! - `Output` bridge payloads are first-party wire contracts owned by this
//!   schema and carry no external pin: Mountain/Vine producers construct the
//!   generated `Output*DTO` structs, so Rust compilation is their drift check.
//! - `Fold::Fold` is applied by `Facts::Types()`; callers must not fold the
//!   returned schema a second time (it would duplicate every family type).

pub mod Definition;

pub mod Fold;

#[cfg(test)]
mod Tests;
