//! # CodegenServices::Services::Record::Manifest::Row::CelServicesProbe::Members: the authored index-signature member of the `CelServicesProbe` bag
//!
//! ## Contract
//!
//! - `Fn() -> Vec<Member>`: the one authored `Services.d.ts` index-signature
//!   member verbatim.
//!
//! ## Limits
//!
//! - Data only; `Bag::Fn` owns the row assembly.

pub(crate) fn Fn() -> Vec<Member> {
	vec![
			Member {
				TS:"\t/** Any other exposed service. */\n\t[key: string]: unknown;".to_string(),

				FactMember:None,
			},
	]
}

use crate::Services::Record::Member::RecordMember as Member;
