//! # Viewer::Publish::Assets::Collector: the collector configuration source

/// The collector's configuration: the OTLP receiver that forwards to the
/// viewer over the compose network.
pub(in crate::Viewer::Publish) const Const:&str =
	include_str!("../../ConsoleCollector.yaml");
