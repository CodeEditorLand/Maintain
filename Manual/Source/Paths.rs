//! # Manual::Paths: where the generated build manual lives

/// The generated build manual root, relative to the Land root.
pub const Root: &str = "Documentation/Manual";

/// The generated master index, relative to the Land root.
pub const Readme: &str = "Documentation/Manual/README.md";

/// The generated profile index, relative to the Land root.
pub const Profiles: &str = "Documentation/Manual/Profiles/README.md";

/// The generated flavor index, relative to the Land root.
pub const Flavors: &str = "Documentation/Manual/Flavors/README.md";

/// The generated shell index, relative to the Land root.
pub const Shells: &str = "Documentation/Manual/Shells/README.md";

/// The generated preset reference, relative to the Land root.
pub const Presets: &str = "Documentation/Manual/Presets.md";

/// The generated machine-readable index, relative to the Land root.
pub const JSON: &str = "Documentation/Manual/index.json";

/// The generated Reactor and Proactor core reference, relative to the Land
/// root.
pub const Reactor: &str = "Documentation/Manual/Reactor.md";

/// The generated icon asset root, relative to the Land root.
pub const Icons: &str = "Documentation/Manual/Assets/Icons";

/// One profile page, relative to the Land root.
pub fn Profile_Path(Name: &str) -> String {

	format!("{Root}/Profiles/{Name}.md")
}

/// One flavor page, relative to the Land root.
pub fn Flavor_Path(Name: &str) -> String { format!("{Root}/Flavors/{Name}.md") }

/// The stable file-name slug of a shell variant.
pub fn Shell_Slug(Name: &str) -> String { Name.replace('/', "-") }

/// One shell page, relative to the Land root.
pub fn Shell_Path(Name: &str) -> String {

	format!("{Root}/Shells/{}.md", Shell_Slug(Name))
}

/// One icon variant directory, relative to the Land root.
pub fn Icon_Dir(Key: &str) -> String { format!("{Icons}/{Key}") }

/// One icon image, relative to the Land root.
pub fn Icon_Image(Key: &str) -> String { format!("{Icons}/{Key}/icon.png") }
