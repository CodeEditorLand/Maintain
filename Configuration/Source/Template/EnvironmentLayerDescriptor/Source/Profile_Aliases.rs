/**
 * # Template::EnvironmentLayerDescriptor::Source::Profile_Aliases: route/profile alias rows the CLI alias resolver reads.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Profile_Aliases
 */

pub fn Fn() -> &'static [(&'static str, &'static str)] {
	&[
		(r#"d"#, r#"debug"#),
		(r#"de"#, r#"debug-electron"#),
		(r#"dm"#, r#"debug-mountain"#),
		(r#"p"#, r#"production"#),
		(r#"r"#, r#"release"#),
		(r#"w"#, r#"web-browser"#),
	]
}
