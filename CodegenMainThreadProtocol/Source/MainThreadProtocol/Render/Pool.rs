//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool: the deduplicated pools and positional row encoders of the emitted module
//!
//! ## Contract
//!
//! - `Build::Fn` and `Count`: count the repeated strings, payloads and guards
//!   and build the pool state.
//! - `State::Struct`: the deduplicated pools and their index maps.
//! - `Line::Fn`: render the pool arrays and decoder helpers.
//! - `String`, `Row` and `Field`: encode strings, rows and fields as compact
//!   positional values.
//!
//! ## Limits
//!
//! - Pure encoding only; `TypeScript::Fn` owns assembling the emitted module.
//!
//! Schema index: `Pool` declares its children and owns no definition of its
//! own.

pub mod Build;

pub mod Count;

pub mod Field;

pub mod Line;

pub mod Row;

pub mod State;

pub mod String;
