//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Row: encode the method and raw-contract rows as positional tuples
//!
//! ## Contract
//!
//! - `Method::Fn` and `RawContract::Fn`: encode one method row and one raw
//!   method contract as their ordered bracketed positional tuples.
//! - `Parameters::Fn`, `Payload::Fn`, `Guard::Fn`, `Provider::Fn` and
//!   `Refresh::Fn`: encode the nested row fields as tuples, pool indices or
//!   `null`.
//!
//! ## Limits
//!
//! - Pure encoding only; `Pool::Line` and `TypeScript::Fn` own placing the
//!   tuples in the emitted module.
//!
//! Schema index: `Row` declares its children and owns no definition of its own.

pub mod Guard;

pub mod Method;

pub mod Parameters;

pub mod Payload;

pub mod Provider;

pub mod RawContract;

pub mod Refresh;
