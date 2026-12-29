//! # Update::Inventory::Tool::Inventory::Inspect: Probe every entry of one requirement, in inventory order.

/// Probe every entry of one requirement, in inventory order.
pub(crate) fn Fn(Require:&Struct) -> Type<Vec<Status::Struct>> {
	let mut Probes:Vec<(
		String,
		Vec<String>,
		String,
		BBTreeMap<String, String>,
	)> = Vec::new();

	for Each in &Require.Binaries {
		Probes.push((
			Each.Name.clone(),
			Each.Probe.clone(),
			Each.Why.clone(),
			Each.Installers.clone(),
		));
	}

	for Each in &Require.Packages {
		Probes.push((
			format!("{}@{}", Each.Name, Each.Version),
			Each.Probe.clone(),
			Each.Why.clone(),
			Each.Installers.clone(),
		));
	}

	Pool::Ordered::Fn::Fn(&Probes, |(Name, Args, Why, Installers)| {
		Ok(crate::Update::Inventory::Tool::Check::Probe::Fn(
			Name, Args, Why, Installers,
		))
	})
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Update::Inventory::Require::{Kind, Package, Status, Struct},
};
use ::Runtime::{
		Command,
		Pool,
	};
