//! # Codegen::Generator::Services::Record::Row: one `Services.d.ts` interface, bag or derived row
//!
//! ## Contract
//!
//! - `Struct`: one `Services.d.ts` interface, bag or derived row: its name,
//!   kind, doc, fact reference, derivation, members and bag keys.

use super::BagKey::Struct as BagKey;
use super::Derived::Struct as Derived;
use super::FactRef::Struct as FactRef;
use super::Member::Struct as Member;

/// One `Services.d.ts` interface, bag or derived row.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Struct {
	/// The TypeScript interface name.
	pub Name:String,

	/// `Interface`, `Bag` or `Derived`.
	pub Kind:String,

	/// The doc comment that precedes the interface, or an empty string.
	pub Doc:String,

	/// The upstream fact row for an `Interface` or `Bag`, or null.
	pub Fact:Option<FactRef>,

	/// The derivation for a `Derived` row, or null.
	pub Derived:Option<Derived>,

	/// The top-level members, in source order.
	pub Members:Vec<Member>,

	/// The `CelServicesProbe` keys, in source order.
	pub BagKeys:Vec<BagKey>,
}
