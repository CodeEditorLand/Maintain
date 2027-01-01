//! # DeriveReverse::Reverse::Project::Protocol::Fn: select the ExtHost protocol projection from the Rest fact rows
//!
//! ## Contract
//!
//! - `Fn`: Select the ExtHost protocol projection from the Rest fact rows.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Project::Protocol`; the parent module
//!   owns the shared contract.

/// Select the ExtHost protocol projection from the Rest fact rows.
pub fn Fn(
	Proxies: &[Store::Contract::Proxy::Type],

	Schemas: &[Store::Contract::Schema::Type],
) -> ProjectProtocol {
	let mut Selected_Proxies: Vec<Proxy::ProtocolProxy> = Vec::new();

	for Each in Proxies {
		if !Each.ID.starts_with("ExtHost") {
			continue;
		}

		Selected_Proxies.push(Proxy::ProtocolProxy {
			ID: Each.ID.clone(),

			Interface: Each.Interface.clone(),
		});
	}

	Selected_Proxies.sort_by(|Left, Right| {
		Left.ID.cmp(&Right.ID).then(Left.Interface.cmp(&Right.Interface))
	});

	let mut Selected_Shapes: Vec<Shape::ProtocolShapeRow> = Vec::new();

	for Each in Schemas {
		if Each.Kind != "interface"
			|| Each.Module != ProtocolModule
			|| !Each.Name.starts_with("ExtHost")
		{
			continue;
		}

		let mut Methods: BBTreeSet<String> = BBTreeSet::new();

		for Member in &Each.Members {
			if Member.Name.starts_with('$') {
				Methods.insert(Member.Name.clone());
			}
		}

		Selected_Shapes.push(Shape::ProtocolShapeRow {
			Name: Each.Name.clone(),

			Methods: Methods.into_iter().collect(),
		});
	}

	Selected_Shapes.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

	ProjectProtocol { Proxies: Selected_Proxies, Shapes: Selected_Shapes }
}

use bbtree::unsync::BBTreeSet;

use crate::Reverse::{
	Path::ProtocolModule::Const as ProtocolModule,
	Project::Protocol::{Proxy, Shape, Struct::ProjectProtocol},
};
