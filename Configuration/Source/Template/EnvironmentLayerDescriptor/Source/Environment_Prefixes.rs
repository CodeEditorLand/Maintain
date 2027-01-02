/**
 * # Template::EnvironmentLayerDescriptor::Source::Environment_Prefixes: per-crate environment-variable prefix rows.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Environment_Prefixes
 */

pub fn Fn() -> &'static [(&'static str, &'static str)] {
	&[
		(r#"air"#, r#"AIR_"#),
		(r#"cocoon"#, r#"MOUNTAIN_"#),
		(r#"grove"#, r#"VSCODE_"#),
		(r#"maintain"#, r#"LAND_"#),
	]
}
