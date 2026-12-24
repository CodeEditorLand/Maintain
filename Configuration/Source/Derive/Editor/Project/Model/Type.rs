//! # Derive::Editor::Project::Model::Type: One type the consumer will emit.
//!
//! ## Contract
//!
//! - `Struct`: One type the consumer will emit.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Project::Model`; the parent module owns the shared contract.

/// One type the consumer will emit.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Struct {
	/// The type name.
	pub Name:String,

	/// Where the declaration sits in its source.
	pub Span:Span,

	/// The upstream superclass, when the class declares one.
	///
	/// A subclass's state is flattened into `Field` and inherited instance
	/// operations are emitted as `Delegate` forwarders; this field records
	/// the base name.
	#[serde(default)]
	pub Extends:Option<String>,

	/// The owned fields, in source order.
	pub Field:Vec<Field>,

	/// Every member of the upstream class, lowered or refused.
	pub Operation:Vec<Operation>,

	/// Four digests over this projection, so a consumer can tell which kind
	/// of change invalidated it.
	#[serde(default)]
	pub Fingerprint:Fingerprint,

	/// The variants, when the declaration is an enum rather than a class.
	///
	/// A type with variants has no fields, and a type with fields has no
	/// variants: the two lists are the discriminator, so there is no separate
	/// kind to keep in step with the declaration it came from.
	#[serde(default)]
	pub Variant:Vec<Variant>,

	/// The service, when the declaration is a `createDecorator` binding rather
	/// than a type.
	///
	/// A service is an identity, not a shape:
	/// `createDecorator<ICommandService>` names the contract, and the string
	/// is the key the dependency graph looks up. Emitting it as a struct would
	/// lose the identity; emitting it as nothing would lose the contract.
	#[serde(default)]
	pub Service:Option<Service>,
}

use serde::{Deserialize, Serialize};

use crate::Derive::Editor::Project::Contract::Span::Struct as Span;

use crate::Derive::Editor::Project::Model::Service::Struct as Service;

use crate::Derive::Editor::Project::Contract::Fingerprint::Struct as Fingerprint;

use crate::Derive::Editor::Project::Model::Variant::Struct as Variant;

use crate::Derive::Editor::Project::Model::Field::Struct as Field;

use crate::Derive::Editor::Project::Model::Operation::Struct as Operation;
