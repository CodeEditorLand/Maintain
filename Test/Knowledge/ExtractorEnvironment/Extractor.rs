//! # Test::Knowledge::ExtractorEnvironment::Extractor: Extractor cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Channel_Pinned_OpenDocument_Calls`,
//!   `Channel_Table_Pinned_ChannelRs`,
//!   `Channel_Tuple_And_Test_Module_Calls_Are_Not_Read`,
//!   `Define_Pinned_DefineRs`, `Diff_Pinned_LinesDiffComputers`,
//!   `Discard_Pinned_ProgressReport`, `Handler_Pinned_TextfileRead`,
//!   `Stub_Pinned_ChannelStub`, `Track_Pinned_Dispatcher`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Extractor/Channel_Pinned_OpenDocument_Calls.rs"]
pub mod Channel_Pinned_OpenDocument_Calls;

#[path = "Extractor/Channel_Table_Pinned_ChannelRs.rs"]
pub mod Channel_Table_Pinned_ChannelRs;

#[path = "Extractor/Channel_Tuple_And_Test_Module_Calls_Are_Not_Read.rs"]
pub mod Channel_Tuple_And_Test_Module_Calls_Are_Not_Read;

#[path = "Extractor/Define_Pinned_DefineRs.rs"]
pub mod Define_Pinned_DefineRs;

#[path = "Extractor/Diff_Pinned_LinesDiffComputers.rs"]
pub mod Diff_Pinned_LinesDiffComputers;

#[path = "Extractor/Discard_Pinned_ProgressReport.rs"]
pub mod Discard_Pinned_ProgressReport;

#[path = "Extractor/Handler_Pinned_TextfileRead.rs"]
pub mod Handler_Pinned_TextfileRead;

#[path = "Extractor/Stub_Pinned_ChannelStub.rs"]
pub mod Stub_Pinned_ChannelStub;

#[path = "Extractor/Track_Pinned_Dispatcher.rs"]
pub mod Track_Pinned_Dispatcher;
