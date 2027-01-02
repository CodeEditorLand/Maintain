//! # DeriveHandler::Handler::Extract: every handler symbol in one module
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Path:&str) -> Result<Vec<Handler::ProjectHandlerRow>,
//!   Vec<String>>`: parses the Rust source and returns one record per handler
//!   export, in source order: a legacy `pub async fn handle_*` item with the
//!   wire name `Project::Wire` derives, and a Mountain ARRT `pub [async] fn Fn`
//!   / `pub [async] fn Route` export under `WindServiceHandlers` with its
//!   `::`-joined module path in `Module` and the resolved, pinned or
//!   path-derived wire name.
//! - `MUST` recognise the symbol by its syntax (`syn::ItemFn`, `pub`
//!   visibility, name), never by regex (mechanism: `syn` visitor).
//! - `MUST` treat an ARRT export that is neither Descriptor-pinned nor
//!   vocabulary/channel-resolvable as a derived helper leaf (skip it); no hand
//!   skip list exists.
//! - `MUST` keep the declaration order of the file (mechanism: `Vec`).
//! - Refuses a source that does not parse with `Err(Vec<String>)` prefixed with
//!   `Path` (mechanism: `Result`).
//! - `MUST` refuse a dispatched ARRT module whose wire is ambiguous or has no
//!   exact wire and no vocabulary/channel match (mechanism:
//!   `Record::Dispatch::Pins` (Common Descriptor handler targets) and `Join`'s
//!   `Result`).
//!
//! ## Limits
//!
//! - ARRT exports are recognised only when `Path` is under
//!   `WindServiceHandlers/`; a file outside that tree yields no ARRT row.
//! - `Fn` path-derives an ARRT wire for fixtures; `Join` resolves it through a
//!   `Wires` table built from `Store::Foundation::Vocabulary::IPC` and
//!   `Common::IPC::Channel` by alphanumeric lower-case name (so
//!   `LocalPTYCreateProcess` matches `Local_PTY_Create_Process`), trying the
//!   whole module path and then each shorter suffix, with Descriptor-derived
//!   pins (`Record::Dispatch::Pins`, from Common Descriptor handler targets)
//!   winning over a suffix match; a module with neither is a derived helper
//!   leaf rather than a path-derived wire.
//! - Does not descend into trait default bodies or closures; only item
//!   functions (including those nested in modules and `impl` blocks).
//!
//! Cohesive mechanism: `Fn` and the private `Collector` visitor are one
//! selection pass over the parsed file.

#[path = "Extract/Contract.rs"]
pub mod Contract;

#[path = "Extract/Read.rs"]
pub mod Read;

#[path = "Extract/Record.rs"]
pub mod Record;
