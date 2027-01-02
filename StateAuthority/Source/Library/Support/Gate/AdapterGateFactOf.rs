//! # StateAuthority::Support::Gate::AdapterGateFactOf: build a gate fact from a generated adapter ownership call

/// Build a gate fact from a generated adapter ownership call
/// (`Sky<Family>Adapter.NativeExtensionHostOwns()`) used directly in `Source`.
pub(crate) fn Fn(Source: &str, Families: &BBTreeSet<String>) -> GateFact {
	let Expression = Families.iter().find_map(|Family| {
		let Candidate = format!("Sky{Family}Adapter.NativeExtensionHostOwns()");

		Source.contains(&Candidate).then_some(Candidate)
	});

	let Symbol = Expression
		.as_deref()
		.map(|Value| Value.trim_end_matches("()").to_string())
		.unwrap_or_else(|| String::from("NativeExtensionHostOwns"));

	let Present = Expression.is_some();

	GateFact {
		Symbol,

		NativeRPC: NativeRPCGate(Expression.as_deref()),

		Expression,

		Present,
	}
}

use bbtree::unsync::BBTreeSet;

use crate::Model::Fact::GateFact::Struct::Struct as GateFact;
use crate::Support::Gate::NativeRPCGate::Fn as NativeRPCGate;
