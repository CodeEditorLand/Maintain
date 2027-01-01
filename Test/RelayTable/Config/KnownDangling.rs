//! # Test::RelayTable::Config::KnownDangling: Generated wires outside the strict route/claim vocabulary.

/// Generated MainThread wires with no exact/prefix/suffix claim, channel or
/// explicit route. The Diagnostics wires `changeMany` and
/// `MainThreadDiagnosticsShape.clear` are now exact `EffectClaims` rows, so the
/// dangling set is empty; the constant stays as the strict assertion's
/// allowlist and must not grow.
pub(crate) const Const: &[&str] = &[];
