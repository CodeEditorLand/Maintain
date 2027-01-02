//! # CodegenServices::Services::Record::Manifest::Row::CelServicesProbe::Bag: the authored `CelServicesProbe` bag row assembled from its leaves
//!
//! ## Contract
//!
//! - `Fn() -> Row`: assembles the authored `CelServicesProbe` bag row from the
//!   header fields, `Members::Fn()` and `BagKeys::All::Fn()` in authored order.
//!
//! ## Limits
//!
//! - Data only; the row text stays byte-identical to the former single leaf.

pub fn Fn() -> Row {
	Row {
		Name:"CelServicesProbe".to_string(),

		Kind:"Bag".to_string(),

		Doc:"".to_string(),

		Fact:Some(FactRef {
			Table:"services".to_string(),
			ID:"instantiationService".to_string(),
			Symbol:"IInstantiationService".to_string(),
			Module:"vs/platform/instantiation/common/instantiation.ts".to_string(),
			Line:Some(41),
			SourceSHA256:"86f18808c6d08c0c7cdf8b0cf3839ed5f214b1ead50b8b7f160b3b7755434e6b".to_string(),
		}),

		Derived:None,

		Members: super::Members::Fn(),

		BagKeys: super::BagKeys::All::Fn(),
	}
}

use crate::Services::Record::{
	FactRef::RecordFactRef as FactRef,
	Row::RecordRowRow as Row,
};
