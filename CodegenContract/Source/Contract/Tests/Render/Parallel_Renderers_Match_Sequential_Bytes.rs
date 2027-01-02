//! # Contract::Tests::Render::Parallel_Renderers_Match_Sequential_Bytes: parallel renderers match the sequential bytes

/// Parallel renderers match the sequential bytes.
#[test]
fn Parallel_Renderers_Match_Sequential_Bytes() {
	let Output = Sample_Output::Fn();

	let Sequential = (
		Render::TypeScript_Shared::Fn(&Output),
		Render::TypeScript_Family::Fn(&Output, "StatusBar"),
		Render::Rust::Fn(&Output),
	);

	let Concurrent: Vec<(String, String, String)> =
		std::thread::scope(|Scope| {
			let Handles: Vec<_> = (0..4)
				.map(|_| {
					Scope.spawn(|| {
						(
							Render::TypeScript_Shared::Fn(&Output),
							Render::TypeScript_Family::Fn(&Output, "StatusBar"),
							Render::Rust::Fn(&Output),
						)
					})
				})
				.collect();

			Handles
				.into_iter()
				.map(|Handle| Handle.join().expect("render worker"))
				.collect()
		});

	for Each in Concurrent {
		assert_eq!(
			Each, Sequential,
			"parallel render bytes equal the sequential pass"
		);
	}
}

use crate::Contract::{Render, Tests::Support::Sample_Output};
