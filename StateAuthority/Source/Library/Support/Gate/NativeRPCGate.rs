//! # StateAuthority::Support::Gate::NativeRPCGate: whether a gate expression is a generated native-RPC ownership consequence

/// Whether a gate expression is a generated native-RPC ownership consequence.
pub(crate) fn Fn(Expression: Option<&str>) -> bool {
	matches!(Expression, Some("IsNativeExtensionHostRPC()") | Some("true"))
		|| Expression
			.map(|Value| {
				Value.ends_with(".NativeExtensionHostOwns()")
					|| Value.ends_with(".StockOwnsExtHost")
			})
			.unwrap_or(false)
}
