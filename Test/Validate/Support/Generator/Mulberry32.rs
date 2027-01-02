//! # Test::Validate::Support::Generator::Mulberry32: Deterministic seeded Mulberry32 pseudo-random generator.

/// Deterministic seeded Mulberry32 pseudo-random generator.
pub(crate) fn Fn(Seed: u32) -> impl FnMut() -> f64 {
	let mut State = Seed;

	move || {
		State = State.wrapping_add(0x6D2B79F5);

		let mut Value = State;

		Value = (Value ^ (Value >> 15)).wrapping_mul(Value | 1);

		Value ^=
			Value.wrapping_add((Value ^ (Value >> 7)).wrapping_mul(Value | 61));

		((Value ^ (Value >> 14)) as f64) / 4294967296.0
	}
}
