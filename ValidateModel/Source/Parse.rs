//! # ValidateModel::Parse: real parser-backed extractors shared by the validators
//!
//! ## Contract
//!
//! - TOML goes through the `toml` crate, JSON through `serde_json`, Rust source
//!   through `syn::parse_file`, and TypeScript/JavaScript through the shared
//!   `Syntactic::TypeScript::Parse::File` OXC boundary. No validator
//!   pattern-matches raw source text when a parser can answer the question.
//! - `Extract_Descriptor_Entries`, `Extract_Rust_Define_Table`,
//!   `Extract_Generate_Handler`, `Extract_String_Array`,
//!   `Extract_Language_Arms` read Rust AST nodes.
//! - `Extract_Define_Table`, `Extract_Import_Meta_Environment`,
//!   `Extract_Process_Environment`, `Extract_Land_Tiers_Reads`,
//!   `Extract_Runtime_Ts_Hits`, `Extract_Tier_Unions`, `Extract_Tier_Defaults`,
//!   `Extract_Channel_Route_Tier`, `Extract_Resolve_Flags` and
//!   `Extract_Sky_Define_Flags` read OXC AST nodes.
//! - `Strip_Comments` and `Mask_Strings` are lexical helpers that preserve byte
//!   length and line breaks; `Astro_Masked` keeps only Astro frontmatter and
//!   `<script>` bodies in a same-length buffer so OXC can parse them as
//!   TypeScript while offsets still map to original lines.
//! - `MUST` return `Err` when a required source cannot be parsed or a required
//!   declaration is missing (mechanism: `Result` with the file label).
//! - `MUST NOT` use `regex` or hand-rolled text scanning to recover AST data.
//!
//! ## Limits
//!
//! - `Extract_Import_Meta_Environment` classifies the direct forms the
//!   validators forbid: dotted, bracketed literal, computed dynamic and bare; a
//!   base wrapped in extra parentheses beyond one level is not unwrapped.
//! - `Extract_Language_Arms` reads string-literal patterns (`"language:x"`)
//!   from match-arm patterns only.
//! - `Extract_Generate_Handler` reads one `generate_handler![...]` macro
//!   invocation; its token walk covers `#[cfg(...)]` attributes, paths and
//!   commas.
//! - `Strip_Comments` and `Mask_Strings` are byte-oriented; UTF-8 sequences are
//!   copied or blanked byte-for-byte, so the output is valid UTF-8 and keeps
//!   the input's byte length.
//!
//! ## Hierarchy
//!
//! - `TOML`: `TOML`, `Get_Path`, `TOML_Str`, `Feature_Table` and `Split_Csv`.
//! - `Lexical`: `Strip_Comments`, `Mask_Strings` and `Astro_Masked`.
//! - `JSON`: `Is_Js_Literal` and `Is_Number_Literal`.
//! - `Rust`: the syn-backed extractors and their expression, const,
//!   descriptor, handler, language, runtime, Tauri and fact-table leaves.
//! - `TypeScript`: the OXC-backed expression predicates, environment, tier
//!   and runtime extractors.
//! - `Define`: the build-time define-table rows, observers and extractors.
//! - `Sky`: the `astro.config.ts` define-block and baked-route extractors.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod TOML;

pub mod Lexical;

pub mod JSON;

pub mod Rust;

pub mod TypeScript;

pub mod Define;

pub mod Sky;
