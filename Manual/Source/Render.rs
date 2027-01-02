//! # Manual::Render: Topcoat-rendered Markdown for every manual page
//!
//! ## Contract
//!
//! - Public page renderer leaves (`Index::Fn`, `Profiles::Fn`, `Profile::Fn`,
//!   `Flavors::Fn`, `Flavor::Fn`, `Shells::Fn`, `Shell::Fn`, `Presets::Fn`,
//!   `Reactor::Fn`) return the Topcoat-rendered Markdown for each manual page.
//! - Helper leaves (`Common_Page_Values::Fn`, `Table::Fn`, `Join_*::Fn`, ...)
//!   hold the shared rendering helpers; every leaf calls siblings through
//!   `use super::<Name>::Fn as <Name>` aliases.
//!
//! ## Limits
//!
//! - Thin `pub mod` router: one export per leaf, no `pub use`; behavior and
//!   rendered bytes are unchanged from the former single file.

pub mod Index;

pub mod Profiles;

pub mod Profile;

pub mod Flavors;

pub mod Flavor;

pub mod Shells;

pub mod Shell;

pub mod Presets;

pub mod Reactor;

pub mod Common_Page_Values;

pub mod Block;

pub mod Render_Template;

pub mod Nav;

pub mod Related_Docs;

pub mod Dimensions_Table;

pub mod Describe_Profile;

pub mod Describe_Shell;

pub mod Flavor_Behavior;

pub mod Describe_Dimensions;

pub mod Shell_Behavior;

pub mod Workbench_Behavior;

pub mod ExtensionHost_Behavior;

pub mod Transport_Behavior;

pub mod Compile_Behavior;

pub mod Launch_Profile;

pub mod Environment_Table;

pub mod Tier_Keys;

pub mod Build_Switch_Keys;

pub mod Join_Features;

pub mod Join_Flavor_Plain;

pub mod Join_Flavor_Links;

pub mod Join_Shell_Links;

pub mod Join_Profile_Links;

pub mod Profile_Link;

pub mod Flavor_Link;

pub mod Shell_Link;

pub mod Preset_Link;

pub mod Icon_Label;

pub mod Icon_Image;

pub mod Table;

pub mod Code_Block;

pub mod Code_Block_Owned;

pub mod Link;

pub mod Code;

pub mod Code_Or_Dash;

pub mod Env_Value;

pub mod Escape_Cell;

pub mod Escape_Attr;

