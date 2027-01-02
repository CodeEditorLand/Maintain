//! # Scenario::Runner::Execute::Log: extension host log locate and analyze actions
//!
//! ## Contract
//!
//! - `LogLocate::Fn`: locates the extension host log and stores the located log
//!   and summary artifacts.
//! - `LogAnalyze::Fn`: compares the located log summary with the expected
//!   presence and error/activation/Git error counts, records the summary
//!   observation and applies the optional typed assertions.
//!
//! ## Limits
//!
//! - Reads the log directory through `Scenario::Log`; mutates nothing.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod LogAnalyze;

pub mod LogLocate;
