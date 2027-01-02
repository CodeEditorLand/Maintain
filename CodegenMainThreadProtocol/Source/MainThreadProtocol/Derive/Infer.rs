//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Infer: read the pinned stock MainThread customers and their `$` methods
//!
//! ## Contract
//!
//! - `StockCustomers::Fn`: scan the pinned upstream `mainThread*.ts` files for
//!   stock classes implementing `MainThread*Shape` and index their `$` methods
//!   by shape.
//! - `Customer::Struct`: one stock customer class file, class name and method
//!   set.
//! - `MatchBrace::Fn` and `ExtractClassMethods::Fn`: the brace matcher and `$`
//!   method extractor used by the scan.
//!
//! ## Limits
//!
//! - Reads only the pinned upstream tree; a customer whose shape method is
//!   missing is refused as a parser-drift error.
//!
//! Schema index: `Infer` declares its children and owns no definition of its
//! own.

pub mod Customer;

pub mod ExtractClassMethods;

pub mod MatchBrace;

pub mod StockCustomers;
