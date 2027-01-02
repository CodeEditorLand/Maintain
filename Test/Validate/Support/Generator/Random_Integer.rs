//! # Test::Validate::Support::Generator::Random_Integer: Uniform integer in the inclusive range from one deterministic generator sample.

/// Uniform integer in the inclusive range from one deterministic generator
/// sample.
pub(crate) fn Fn(
	Random: &mut dyn FnMut() -> f64,
	Min: usize,
	Max: usize,
) -> usize {
	Min + ((Random() * (Max - Min + 1) as f64) as usize).min(Max - Min)
}
