//! # CodegenServices::Services::Record::Manifest::Row::CelServicesProbe::BagKeys::All: every authored `CelServicesProbe` bag key in authored order
//!
//! ## Contract
//!
//! - `Fn() -> Vec<BagKey>`: concatenates `Part01`-`Part08` in authored order.
//!
//! ## Limits
//!
//! - Data only; `Bag::Fn` owns the row assembly.

pub(crate) fn Fn() -> Vec<BagKey> {
	let mut Out: Vec<BagKey> = Vec::new();
	Out.extend(super::Part01::Fn());

	Out.extend(super::Part02::Fn());

	Out.extend(super::Part03::Fn());

	Out.extend(super::Part04::Fn());

	Out.extend(super::Part05::Fn());

	Out.extend(super::Part06::Fn());

	Out.extend(super::Part07::Fn());

	Out.extend(super::Part08::Fn());

	Out
}

use crate::Services::Record::BagKey::RecordBagKey as BagKey;
