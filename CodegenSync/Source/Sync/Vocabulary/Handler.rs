//! # CodegenSync::Sync::Vocabulary::Handler: the Mountain handler registry from DeriveHandler::Handler
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path) -> Type<Artefact::SyncArtefact>`: walk the
//!   Mountain handler tree, read every handler export (`pub async fn handle_*`,
//!   and the ARRT `pub [async] fn Fn` / `Route` exports classified by
//!   Descriptor-derived handler-target pins and vocabulary/channel resolution) through
//!   `DeriveHandler::Handler::Extract::Read::Join::Fn`, sort the rows by wire
//!   name and render the typed Rust `HandlerRegistry.rs` table; the same
//!   artefact also carries the derived `WIRE_OWNERS` per-wire owner
//!   classification and `STOCK_CHANNELS` stock main-process channel mapping
//!   from `WireOwner::Fn`, and generation fails on an unowned wire or an
//!   unmapped stock channel.
//! - `MUST` derive the rows from
//!   `DeriveHandler::Handler::Extract::Read::Join::Fn`, never from a regex over
//!   the file text (mechanism: the one extract call).
//! - `MUST` fail on a dispatched ARRT module whose wire is ambiguous or has no
//!   exact wire and no vocabulary/channel match (mechanism: the one
//!   `WireTable::Derived` + `Extract::Read::Join::Fn` call).
//! - `MUST` sort by `WireName` so the output is independent of walk order
//!   (mechanism: `sort_by`).
//! - `MUST` fail on an unreadable file (mechanism: `Read::Fn`).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - The ARRT wire name resolves through Descriptor-derived handler-target pins
//!   (`Extract::Record::Dispatch::Pins`, Common Descriptor handler targets)
//!   first, then
//!   `Store::Foundation::Vocabulary::IPC` and `Common::IPC::Channel` by
//!   normalised module name; a module exporting `Fn`/`Route` that is neither
//!   pinned nor resolvable is a derived helper leaf (no hand skip table).
//! - Does not verify the router dispatches a derived wire name.
//!
//! Because: the registry is a projection of one derived fact family, so the
//! build can derive it instead of a human running a scan.
//!
//! Schema index: `Handler` declares its children and owns no definition of its
//! own.

pub mod Constants;

pub mod Fn;

pub mod ModuleSchema;

mod Render;
