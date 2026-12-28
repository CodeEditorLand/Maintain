//! # Test::RelayTable::Config::KnownDangling: Generated wires outside the strict route/claim vocabulary.

/// Generated MainThread wires with no exact/prefix/suffix claim, channel or
/// explicit route. Mountain routes both through the `Diagnostics` Gate domain
/// (`Track::Effect::CreateEffectForRequest::Diagnostics::CreateEffect`), whose
/// `EffectClaims` row is `("Diagnostics", "*", "Gate")` rather than an
/// exact/prefix/suffix wire pattern.
pub(crate) const Const:&[&str] = &[
	"MainThreadDiagnosticsShape/$changeMany",
	"MainThreadDiagnosticsShape/$clear",
];
