//! # CodegenServices::Services::Record::Manifest::Row::CelServicesProbe::BagKeys: authored `CelServicesProbe` bag-key rows, split into ordered part leaves
//!
//! ## Contract
//!
//! - `All::Fn() -> Vec<BagKey>`: every authored `Services.d.ts` bag key in
//!   authored order, concatenating `Part01`-`Part08` in order.
//!
//! ## Limits
//!
//! - Data only; `Bag::Fn` owns the row assembly and `Check::Validate::Fn`
//!   resolves the fact references.

pub mod All;

pub mod Part01;

pub mod Part02;

pub mod Part03;

pub mod Part04;

pub mod Part05;

pub mod Part06;

pub mod Part07;

pub mod Part08;
