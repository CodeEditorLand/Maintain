//! # ValidateModel::Parse::Rust: syn-backed Rust source extractors
//!
//! ## Contract
//!
//! - `Expression`: shared syn expression literal and array readers.
//! - `Const`: string-array constant finders and extractors.
//! - `Descriptor` and `Extract_Descriptor_Entries`: generated profile
//!   descriptor table parse.
//! - `Handler`: `generate_handler![...]` token walk and command list parse.
//! - `Language`: `language:*` match-arm extraction.
//! - `Runtime`, `Tauri` and `Fact`: runtime parser-call hits, Tauri plugin
//!   names and fact-table macro names.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

// ---------------------------------------------------------------------------
// Rust (syn) extractors
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Additional syn extractors: runtime Rust calls, Tauri plugins, fact tables
// ---------------------------------------------------------------------------

pub mod Expression;
pub mod Const;
pub mod Descriptor;
pub mod Extract_Descriptor_Entries;
pub mod Handler;
pub mod Language;
pub mod Runtime;
pub mod Tauri;
pub mod Fact;
