/**
 * # Template::EnvironmentLayerDescriptor::Source::Inventory: land-config inventory layer order and JSDoc comment blocks.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Inventory
 */

pub fn Fn() -> &'static [Inventory_Layer] {
	static ROWS: &[Inventory_Layer] = &[
		Inventory_Layer {
			Name: r#"android"#,

			Comment: r#"		/**
		 * Android Configuration
		 * Android SDK and NDK settings.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"api"#,

			Comment: r#"		/**
		 * API Configuration
		 * External API settings.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"apple"#,

			Comment: r#"		/**
		 * Apple Signing Configuration
		 * Apple developer account and signing settings.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"build_config"#,

			Comment: r#"		/**
		 * Build Configuration
		 * String values for build configuration.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"build_flags"#,

			Comment: r#"		/**
		 * Build Flags
		 * Boolean flags that control build behavior.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"ci"#,

			Comment: r#"		/**
		 * CI/CD Configuration
		 * Continuous integration settings.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"mountain"#,

			Comment: r#"		/**
		 * Mountain/Cocoon Configuration
		 * Mountain binary and service settings.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"node"#,

			Comment: r#"		/**
		 * Node.js Configuration
		 * Node.js runtime settings.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"other"#,

			Comment: r#"		/**
		 * Other Configuration
		 * Miscellaneous environment variables.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"rust"#,

			Comment: r#"		/**
		 * Rust Configuration
		 * Rust runtime settings.
		 */"#,
		},
		Inventory_Layer {
			Name: r#"tauri"#,

			Comment: r#"		/**
		 * Tauri Configuration
		 * Tauri-specific environment variables.
		 */"#,
		},
	];

	ROWS
}

use super::super::Model::Inventory_Layer;
