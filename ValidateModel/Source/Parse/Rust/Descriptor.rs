//! # ValidateModel::Parse::Rust::Descriptor: leaf

/// One generated profile descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Generated profile name.
	pub Name: String,

	/// Base pair name.
	pub Base: Option<String>,

	/// Whether this is the `-reactor` variation.
	pub Reactor: Option<bool>,

	/// Cargo profile (`dev`, `release`, ...).
	pub Cargo_Profile: Option<String>,

	/// Route preset name.
	pub Preset: Option<String>,

	/// Shell dimension.
	pub Shell: Option<String>,

	/// Workbench dimension.
	pub Workbench: Option<String>,

	/// Extension-host dimension.
	pub Extension_Host: Option<String>,

	/// Transport dimension.
	pub Transport: Option<String>,

	/// Preset compile set.
	pub Preset_Compile: Option<String>,

	/// Land route id.
	pub LandRoute: Option<String>,

	/// Variant dimension.
	pub Variant: Option<String>,

	/// Pack dimension.
	pub Pack: Option<String>,

	/// Boot flag.
	pub Boot: Option<bool>,

	/// Product dimension.
	pub Product: Option<String>,

	/// Product flavor.
	pub Flavor: Option<String>,

	/// Icon variant key.
	pub Icon: Option<String>,

	/// Route features.
	pub Route_Features: Vec<String>,

	/// DevLog flag.
	pub DevLog: Option<bool>,

	/// Full feature list.
	pub Features: Vec<String>,
}
