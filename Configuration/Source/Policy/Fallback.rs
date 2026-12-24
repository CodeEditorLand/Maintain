//! # Policy::Fallback: the values Land assumes when the policy is silent
//!
//! ## Contract
//!
//! - Each category (`Cargo`, `General`, `NPM`, `Registry`, `Scope`, `Verify`)
//!   owns the default constants the policy builder reads.
//! - `MUST` be the one site for every default key: `Policy::Defaults::Fn` reads
//!   these values and nothing else supplies a fallback.
//! - `MUST NOT` name a dependency version: a version is a decision, never a
//!   default.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each leaf owns one constant.
//! - A list-valued default is not a policy decision; an empty list in
//!   `Policy::Defaults::Fn` means no entry is declared.
//!
//! Schema index: `Fallback` declares the defaults the policy builder reads.

pub mod Cargo;

pub mod General;

pub mod NPM;

pub mod Registry;

pub mod Scope;

pub mod Verify;
