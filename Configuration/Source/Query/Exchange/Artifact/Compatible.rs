//! # Query::Exchange::Artifact::Compatible: whether one recorded observation may be consumed by this build

/// Whether one recorded observation may be consumed by this build.
///
/// A `Materialized` record is generated text, so the machine that produced it
/// is provenance and not a constraint: an inventory extracted on an x86-64 host
/// is the same fact on an ARM64 one, and refusing it would make the observation
/// depend on where it was computed. What must agree is the construction that
/// selected it - the profile and the enabled features.
///
/// A record describing a compiled artifact is a different matter, and the
/// caller that introduces such a stage must compare `Host` and `Target` as
/// well: a Windows binary cannot be consumed as a macOS realization.
pub(in crate::Query::Exchange) fn Fn(
	Producer:&Context,

	Consumer:&Context,
) -> bool {

	Producer.Profile == Consumer.Profile
		&& Producer.Features == Consumer.Features
}

use Intake::Record::Context::Struct as Context;
