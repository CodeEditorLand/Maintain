//! # LibraryMaintain::Test::Substitute: the substitution driver folds the plan and renders its artefacts
//!
//! ## Contract
//!
//! - `Store::Workflow::Procedure::Plan::Fn(&Port, "Substitute", <Service>)`:
//!   derives one `Pending` step per non-retire hook in port order: `resolve`,
//!   `contract`, `lower`, `wire`, `verify`, `settle`.
//! - `Substitute::Pipeline::Run::Fn(&Plan, &Context) ->
//!   (Vec<Store::Workflow::Step::Type>, Result<(), String>)`: marks `resolve`
//!   `Ran` with command `Store::Contract::Service::Read` and gate `service
//!   declared`, refuses `contract` when no store exists, and leaves later steps
//!   `Pending`.
//! - `Substitute::Pipeline::Handler_For::Fn(&str) -> Option<Handler>`: resolves
//!   each hook in `Store::Workflow::Procedure::Substitute_Handlers::Const` to
//!   its handler, and returns `None` for `retire` and an unknown hook. A
//!   one-step plan for each hook reaches that handler through the runner and is
//!   marked `Ran` or `Refused`, never refused as an unknown hook.
//! - `contract` renders `Target/Substitute/Contract.rs` from the boundary
//!   schemas (a `pub trait` per schema, private members omitted, overloads
//!   deduplicated, modifier names resolved) or, with no schema rows, from the
//!   `Editor` plan pilot (`pub struct` fields and operation comments).
//! - `lower` renders `Target/Substitute/Provider.rs` from `Contract.rs` and
//!   refuses an absent contract file by name; `wire` renders
//!   `Target/Substitute/Wire.rs` from reaching channels or an in-process node
//!   service with node consumers and refuses when none reaches; `settle`
//!   digests `settle|<Service>` with gate `Every_Settled_Step_Has_A_Receipt`;
//!   `verify` reports `Store::Build::Check::Run::Fn` and `0 diagnostics`.
//! - `MUST NOT` accept a hand-written plan: every case drives the real
//!   `Store::Workflow::Procedure::Plan::Fn` and `Advance` (mechanism: `Planned`
//!   reads `Store::Workflow::Port::Defaults`).
//! - Refuses a hook without a handler or an artefact render failure by its own
//!   message (mechanism: `Result` asserted by message).
//!
//! ## Limits
//!
//! - Proves the driver and artefact text in scratch directories; it does not
//!   test `Substitute::CLI`, the store persistence after `Run`, or a successful
//!   `verify` against a populated store.
//! - Scratch directories live under the system temporary directory and are
//!   removed at the end of each test.
//!
//! Test harness: `Planned`, `Context` and `DispatchContext` build the port
//! plan and fixture contexts shared by the test cases.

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

#[path = "Substitute/Plan.rs"]
pub mod Plan;

#[path = "Substitute/Render.rs"]
pub mod Render;

#[path = "Substitute/Support.rs"]
pub mod Support;
