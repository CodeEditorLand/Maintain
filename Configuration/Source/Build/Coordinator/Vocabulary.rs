//! # Build::Coordinator::Vocabulary: closed stage, run and outcome vocabularies
//!
//! ## Contract
//!
//! - `Stage_Kind::Enum` with its `As_Str`, `From_Hook`, `From_Legacy_Stage` and
//!   `Is_Read_Only` method leaves: the opt-in coordinator's lifecycle stage
//!   vocabulary, not a `Build::Order` procedure stage row and not a
//!   `Build::Pipeline::Stage::Enum`; labels overlap those owners only in spelling (see
//!   the coordinator contract).
//! - `Stage_State::Enum` with its `Is_Terminal` method leaf: the lifecycle state
//!   of one stage inside a run.
//! - `Run_Mode::Enum`: whether a run may write (`Build`) or must stay read-only
//!   (`Check`).
//! - `Run_Outcome::Enum`: the outcome of one run as a whole.
//! - `Record_Scope::Enum` and `Record_Kind::Enum`: what one ledger row describes
//!   and the closed outcome vocabulary of one ledger record.
//! - `Reject_Reason::Enum`: why an admission was refused.
//! - `Error_Kind::Enum`: closed error vocabulary returned by `Handle::Run`,
//!   `Handle::Run_Checked` and `Handle::Run_In_Mode`.
//!
//! ## Limits
//!
//! - Pure vocabulary; no behavior beyond the classification and spelling method
//!   leaves.

pub mod Stage_Kind;

pub mod Stage_State;

pub mod Run_Mode;

pub mod Run_Outcome;

pub mod Record_Scope;

pub mod Record_Kind;

pub mod Reject_Reason;

pub mod Error_Kind;
