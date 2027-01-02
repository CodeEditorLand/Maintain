//! # StateAuthority::Support::Gate::GateFactOf: build a gate fact from one source constant

/// Build a gate fact from one source constant.
pub(crate) fn Fn(Source: &str, Symbol: &str) -> GateFact {
	let Expression = DeriveConstant(Source, Symbol);

	GateFact {
		Symbol: Symbol.to_string(),

		Present: Expression.is_some(),

		NativeRPC: NativeRPCGate(Expression.as_deref()),

		Expression,
	}
}

use crate::Model::Fact::GateFact::Struct::Struct as GateFact;
use crate::Support::Gate::NativeRPCGate::Fn as NativeRPCGate;
use crate::Support::Source::DeriveConstant::Fn as DeriveConstant;
