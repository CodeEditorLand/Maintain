//! # Derive::IPC::Extract: one upstream module into one operation record
//!
//! ## Contract
//!
//! - `Fn(Request) -> Result<Operation, Vec<String>>`: parses one module, finds
//!   the string constant named `Request.Constant`, the class named
//!   `Request.Class`, and the method named `Request.Method`, and returns one
//!   `Operation` record.
//! - `MUST` carry each parameter and result type as the annotation's own source
//!   text (mechanism: `Slice` over the annotation span).
//! - `MUST` build identity as `VSCode.<Channel>.<Method>` and mark a
//!   `Promise`-returning method `RequestResponse`, otherwise `Unspecified`
//!   (mechanism: `format!`/`starts_with`).
//! - `MUST` set `Cancellation::ExplicitToken` when any parameter type text
//!   contains `CancellationToken`.
//! - Refuses a missing constant, class or method, a non-string-literal
//!   constant, a parameter without a binding identifier or type annotation, and
//!   a method without a return type annotation with `Err(Vec<String>)`
//!   (mechanism: `Result` and `match`).
//!
//! ## Limits
//!
//! - Does not resolve types; `URI`, `Promise<IStat>` and unknown constructs
//!   stay verbatim.
//! - Does not read `Effect`; it is always `None`.
//! - Does not inspect inherited methods or class members other than direct
//!   `MethodDefinition` entries.
//! - Reads only top-level declarations and `export` wrappers; does not require
//!   the constant or class to be exported.
//!
//! Cohesive mechanism: `Request` and `Fn` are one extraction entry; the
//! private `Extractor`, `Constant`, `Named` and `Slice` helpers serve that
//! entry alone.

#[path = "Extract/Constant.rs"]
pub mod Constant;

#[path = "Extract/Extractor.rs"]
pub mod Extractor;

#[path = "Extract/Fn.rs"]
pub mod Fn;

#[path = "Extract/Named.rs"]
pub mod Named;

#[path = "Extract/Request.rs"]
pub mod Request;

#[path = "Extract/Slice.rs"]
pub mod Slice;
