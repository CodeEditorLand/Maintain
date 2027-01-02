//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive: derive the pure MainThread protocol rows from facts and the typed policy
//!
//! ## Contract
//!
//! - `Rows::Fn`: validate the facts and authored policy, infer the stock
//!   customers and derive the method, raw-contract, shape and store rows and
//!   the protocol digest.
//! - `Output::Struct`: the pure derived rows and render inputs carried to the
//!   renderer and publisher.
//! - `Collect::Fn`: collect every effective upstream MainThread method and its
//!   declaring interface.
//! - `Row::Fn`: build one typed `Store::Derived::Kind::MainThreadProtocol` row
//!   for a derived method.
//! - `Infer`: read the pinned stock MainThread customers and their `$` methods.
//! - `Shape`, `Field` and `Text`: the shape, field and text helper derivations
//!   used by the row derivation.
//!
//! ## Limits
//!
//! - Pure derivation only; `Fn::Fn` owns the store read, pre-render probe,
//!   render and publish.
//!
//! Schema index: `Derive` declares its children and owns no definition of its
//! own.

pub mod Collect;

pub mod Field;

pub mod Infer;

pub mod Output;

pub mod Row;

pub mod Rows;

pub mod Shape;

pub mod Text;
