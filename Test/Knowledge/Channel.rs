//! # LibraryMaintain::Test::Knowledge::Channel: the wire name the emitter and the listener share
//!
//! ## Contract
//!
//! - `Extract::Fn(<Text>, "SkyEvent.rs", "DefineSkyEvents")`: returns more than
//!   20 events, including `InputBoxShow` with wire `sky://input-box/show` and
//!   `UIShowMessageRequest`.
//! - `Extract::Call::Fn(<Source>, "UserInterfaceProvider.rs")`: finds
//!   `InputBoxShow` emitted in `ShowInputBox`.
//! - `Extract::Closure::Fn(<Events>, <Calls>)`: joins variant, wire name and
//!   enclosing function into one route.
//! - `Alias_Parity`: the channel and Sky event generators read Common's `const
//!   Aliases` through `DeriveChannel::Channel::Extract::Aliases::Fn` and apply
//!   the declared TypeScript spelling; the extracted tables are derived from
//!   the Common sources with no hand count pin.
//! - `SkyChannels_Coverage`: every `DefineSkyEvents!` wire appears in the
//!   derived Sky channel rows or the explicit `NoLiveEmitter` allowlist, every
//!   row has at least one `EmittedFrom` path, every `EmittedFrom` path exists,
//!   `ListenedFromSky` agrees with a fresh Sky listener scan, and the coverage
//!   and negative-control checks are derived from the source rows with no hand
//!   count pin.
//! - `Sky_Live_Caller_Provenance`: the four rows that previously named only
//!   legacy helpers name their live dispatcher or tile callers, and the dead
//!   task channels are absent; the webview find-in-frame rows name their
//!   `IPC/WindServiceHandlers/Webview.rs` emitter and none of the dynamic
//!   webview lifecycle files, and the dead terminal closed/opened channels are
//!   absent.
//! - `Handler_Unresolved_Refused`: `DeriveHandler::Handler::Extract::Join`
//!   refuses an ARRT module with neither a vocabulary/channel match nor an
//!   override row; `Handler_Registry_Resolves` keeps every derived registry row
//!   resolving without a hand count pin.
//!
//! ## Limits
//!
//! - Reads the pinned Common and Mountain sources; it does not prove every
//!   event is covered.
//! - Asserts one exact variant/wire pair and one call pair, not the full table.
//! - Does not assert the Sky bridge relay: the SkyBridge relay table is no
//!   longer a CI/test gate (the source stays).
//! - `Alias_Parity` pins the Common alias pairs by their declared spellings; it
//!   does not compare the checked-in Wind mirror bytes.
//! - `SkyChannels_Coverage` reads the derived channel rows from the generator
//!   owner and scans listeners with the same
//!   `DeriveSkyChannel::SkyChannel::Extract` visitor the generator uses;
//!   generated artifact freshness is enforced by `Maintain Codegen Sync
//!   --Check`, not by this test.
//!
//! Because: neither side writes the wire literal, so the join is derived from
//! the shared event table.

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

#[path = "Channel/Config.rs"]
pub mod Config;

#[path = "Channel/Coverage.rs"]
pub mod Coverage;

#[path = "Channel/Handler.rs"]
pub mod Handler;

#[path = "Channel/Table.rs"]
pub mod Table;
