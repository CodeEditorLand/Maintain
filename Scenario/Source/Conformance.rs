//! # Scenario::Conformance: shared outcome invariants
//!
//! ## Contract
//!
//! - `Invariant::Enum`: the closed set of outcome invariants shared with the packaged
//!   verification harness: `status-item-once` (including optional exact
//!   normalized accessible name), `statusbar-duplicates-absent`, `dom-ids-unique`,
//!   `scm-provider-once`, `scm-rows-match-git`, `git-action-round-trip`,
//!   `edit-once`, `format-once`, `toast-once-per-request`,
//!   `dialog-once-per-request`, `command-executed-once`, `language-providers-unique`,
//!   `extension-host-clean`, `package-binding`, `effect-once-per-request` and
//!   `effect-counters-unique`.
//! - `Invariant::Parse_List::Fn(Text) -> Result<Vec<Invariant::Enum>, String>`: parses
//!   and validates the `invariants` JSON argument of a `conformance-assert` step.
//! - `Outcome::Evaluate_Outcome::Fn(Observations, Invariants, Scenario_ID, Step_ID) ->
//!   Assertion::Outcome`: evaluates every invariant against the named JSON
//!   observations captured by earlier steps and emits one
//!   `land.verification.outcome/1` document with per-invariant evidence
//!   (`expected`, `actual`, `pass`, `message`). The outcome schema is owned by
//!   `Assertion`; this module only supplies the invariant rules.
//! - Exactly one means `len == 1`; unique means no duplicate keys; a missing
//!   observation, ledger or version is a failure, never a silent pass.
//!   `scm-rows-match-git` compares the exact multiset (duplicate rows in the
//!   SCM tree fail even when every expected row is present); `package-binding`
//!   and other named-observation invariants also accept a nested `actual`
//!   observation (`{"package":{...},"extension":{...}}`) so negative-control
//!   fixtures stay inline without a launch.
//! - `MUST` stay pure: it reads only the observation map and never touches a
//!   file, socket or process.
//!
//! ## Limits
//!
//! - DOM interaction (Open/diff clicks, Stage/Unstage button clicks) is
//!   declared by the scenario's `cdp-evaluate` steps and packaged probe; these
//!   invariants verify the captured observations and the real Git index round
//!   trip recorded by `git-stage`/`git-unstage`.
//! - Effect invariants read the run-scoped `globalThis.__LAND_CONFORMANCE__`
//!   ledger or the Mountain DebugREPL `effects` snapshot; a missing ledger,
//!   entry without an `id` or counter above one fails instead of passing.
//!
//! ## Hierarchy
//!
//! - `Invariant`: `Enum` (`Kind`, `Identifier` and `Validate` method
//!   leaves), the serde `Fallback` defaults, `Parse_List`, `Require_Text`
//!   and `Schema`.
//! - `Observe`: `Named_Observation`; `JSON` (`Text_At`, `Number_At`,
//!   `Bool_At`, `Array_At`); `Text` (`Normalize_Whitespace`,
//!   `Normalize_Path`, `Count_Occurrences`, `Basename`); `Collection`
//!   (`Distinct_Count`, `Duplicate_Values`); `SCM` (`SCM_Row_State`,
//!   `Porcelain_Entry`); `Ledger` (`Ledger_Entry_Matches`, `Ledger_Count`).
//! - `Outcome`: `Evaluate`, `Evaluate_Outcome`, `Summary_Text`.
//! - `Rule`: `Evaluate_Rule` (dispatcher), `Finalize`, `Workbench`
//!   (`Evaluate_Status_Item_Once`, `Evaluate_Statusbar_Duplicates`,
//!   `Evaluate_Dom_IDs`), `SCM` (`Evaluate_SCM_Provider_Once`,
//!   `Evaluate_SCM_Rows_Match_Git`, `Evaluate_Git_Round_Trip`), `Edit`
//!   (`Evaluate_Edit_Once`, `Evaluate_Format_Once`), `Notification`
//!   (`Evaluate_Toast_Once`, `Evaluate_Dialog_Once`,
//!   `Evaluate_Command_Once`), `Effect` (`Evaluate_Effect_Once`,
//!   `Evaluate_Effect_Counters`, `Effect_Kind_Valid`, `Effect_Count`,
//!   `Effect_Entries`), `Extension` (`Evaluate_Language_Providers`,
//!   `Evaluate_Extension_Host_Clean`, `Evaluate_Package_Binding`).
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Invariant;

pub mod Observe;

pub mod Outcome;

pub mod Rule;
