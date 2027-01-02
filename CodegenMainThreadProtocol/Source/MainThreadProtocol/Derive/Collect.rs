//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Collect: collect every effective upstream MainThread method
//!
//! ## Contract
//!
//! - `Fn(Facts:&Store::Upstream::VSCodeProtocol::Fact)` ->
//!   `(BBTreeMap<String,(String,String,Type)>, BBTreeMap<String,String>)`:
//!   collect every effective upstream MainThread method, declared or inherited
//!   through the heritage closure, with its shape, method and declaring
//!   interface.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Derive`; the
//!   parent module owns the shared contract.

/// Collect every effective upstream MainThread method (declared or inherited)
/// and the interface declaring each method key.
pub fn Fn(
	Facts: &Store::Upstream::VSCodeProtocol::Fact,
) -> (
	BBTreeMap<
		String,
		(String, String, Store::Upstream::VSCodeProtocolMethod::Type),
	>,
	BBTreeMap<String, String>,
) {
	let mut Upstream: BBTreeMap<
		String,
		(String, String, Store::Upstream::VSCodeProtocolMethod::Type),
	> = BBTreeMap::new();

	let mut Declaring: BBTreeMap<String, String> = BBTreeMap::new();

	for Shape in Facts.Shapes.iter() {
		if !Shape.Name.starts_with("MainThread") {
			continue;
		}

		let Channel = Facts
			.Channels
			.iter()
			.find(|Each| Each.Shape == Shape.Name)
			.map(|Each| Each.Name.clone())
			.unwrap_or_else(|| Shape.Name.clone());

		for Method in Facts.Effective_Shape_Methods(&Shape.Name) {
			let Key = format!("{}/{}", Shape.Name, Method.Method);

			let Declaring_Interface = Facts
				.Declaring_Shape(&Shape.Name, &Method.Method)
				.unwrap_or_else(|| Shape.Name.clone());

			let mut Fact = Method.clone();

			if Declaring_Interface != Shape.Name {
				Fact.Channel = Channel.clone();
			}

			Declaring.insert(Key.clone(), Declaring_Interface);

			Upstream
				.insert(Key, (Shape.Name.clone(), Method.Method.clone(), Fact));
		}
	}

	(Upstream, Declaring)
}

use bbtree::unsync::BBTreeMap;
