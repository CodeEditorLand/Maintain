//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Text: flatten the derived row values to canonical text
//!
//! ## Contract
//!
//! - `Parameter::Fn` and `Async::Fn`: format one parameter-shape entry and
//!   decide whether a return type is async.
//! - `Payload::Fn`: flatten one payload mapping to its canonical text.
//! - `Refresh::Fn`, `Provider::Fn` and `Guard::Fn`: flatten one refresh route,
//!   provider-id owner and ownership guard to canonical pipe-separated text.
//!
//! ## Limits
//!
//! - Pure text formatting only; `Row::Fn` owns collecting the formatted values
//!   into store columns.
//!
//! Schema index: `Text` declares its children and owns no definition of its
//! own.

pub mod Async;

pub mod Guard;

pub mod Parameter;

pub mod Payload;

pub mod Provider;

pub mod Refresh;
