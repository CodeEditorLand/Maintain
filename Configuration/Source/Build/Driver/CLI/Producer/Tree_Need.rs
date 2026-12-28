//! # Build::Driver::CLI::Producer::Tree_Need: the one Rest/Tree junction need row

/// The Rest/Tree junction need row every build, export and pages caller
/// resolves. An empty `Variant` means any variant of the shared Rest tree.
pub(crate) fn Fn(Variant:&str) -> Store::Runtime::Poll::Need::Struct<'_> {

	Store::Runtime::Poll::Need::Struct { From:"Rest", Kind:"Tree", Variant }
}
