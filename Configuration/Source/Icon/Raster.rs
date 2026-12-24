//! # Icon::Raster: usvg parse, resvg raster and platform encoders

use std::io::Cursor;

use image::{
	ExtendedColorType, ImageEncoder, RgbaImage,
	codecs::{
		ico::{IcoEncoder, IcoFrame},
		png::{CompressionType, FilterType, PngEncoder},
	},
};
use resvg::{tiny_skia, usvg};

/// Parse and validate the rendered SVG.
pub fn Tree(Svg:&str) -> Result<usvg::Tree, String> {
	let Font = usvg::FontdbResolver::system();

	let Resolvers = usvg::Resolvers {
		font:&Font,
		..Default::default()
	};

	let Tree = usvg::Tree::from_data(
		Svg.as_bytes(),
		&usvg::Options::default(),
		&Resolvers,
	)
	.map_err(|Cause| format!("icon SVG parse: {Cause}"))?;

	let Width = Tree.size().width();

	let Height = Tree.size().height();

	if Width <= 0.0 || Height <= 0.0 {
		return Err(String::from("icon SVG: empty dimensions"));
	}

	if (Width - Height).abs() > 0.01 {
		return Err(format!(
			"icon SVG must be square, got {Width}x{Height}"
		));
	}

	Ok(Tree)
}

/// Rasterise one square SVG at `Size`.
pub fn Image(Tree:&usvg::Tree, Size:u32) -> Result<RgbaImage, String> {
	let Width = Tree.size().width();

	if Width <= 0.0 {
		return Err(String::from("icon SVG: empty width"));
	}

	let mut Pixmap = tiny_skia::Pixmap::new(Size, Size)
		.ok_or_else(|| format!("icon: invalid raster size {Size}"))?;

	let Scale = Size as f32 / Width;

	resvg::render(
		Tree,
		tiny_skia::Transform::from_scale(Scale, Scale),
		&mut Pixmap.as_mut(),
	);

	let mut Rgba = Vec::with_capacity((Size * Size * 4) as usize);

	for Y in 0..Size {
		for X in 0..Size {
			let Pixel = Pixmap
				.pixel(X, Y)
				.ok_or_else(|| format!("icon: missing pixel {X},{Y}"))?
				.demultiply();

			Rgba.extend_from_slice(&[
				Pixel.red(),
				Pixel.green(),
				Pixel.blue(),
				Pixel.alpha(),
			]);
		}
	}

	RgbaImage::from_raw(Size, Size, Rgba)
		.ok_or_else(|| String::from("icon: RGBA buffer size mismatch"))
}

/// Encode one raster image as PNG.
pub fn Png(Image:&RgbaImage) -> Result<Vec<u8>, String> {
	let mut Bytes = Vec::new();

	let Encoder = PngEncoder::new_with_quality(
		&mut Bytes,
		CompressionType::Best,
		FilterType::Adaptive,
	);

	Encoder
		.write_image(
			Image.as_raw(),
			Image.width(),
			Image.height(),
			ExtendedColorType::Rgba8,
		)
		.map_err(|Cause| format!("icon PNG encode: {Cause}"))?;

	Ok(Bytes)
}

/// Encode the common ICO sizes Tauri's Windows path expects.
pub fn Ico(Tree:&usvg::Tree) -> Result<Vec<u8>, String> {
	let mut Frames = Vec::new();

	for Size in [16, 24, 32, 48, 64, 256] {
		let Raster = Image(Tree, Size)?;

		if Size == 256 {
			let Png = Png(&Raster)?;

			Frames.push(
				IcoFrame::with_encoded(
					Png,
					Size,
					Size,
					ExtendedColorType::Rgba8,
				)
				.map_err(|Cause| format!("icon ICO frame: {Cause}"))?,
			);
		} else {
			Frames.push(
				IcoFrame::as_png(
					Raster.as_raw(),
					Size,
					Size,
					ExtendedColorType::Rgba8,
				)
				.map_err(|Cause| format!("icon ICO frame: {Cause}"))?,
			);
		}
	}

	let mut Bytes = Vec::new();

	let Encoder = IcoEncoder::new(Cursor::new(&mut Bytes));

	Encoder
		.encode_images(&Frames)
		.map_err(|Cause| format!("icon ICO encode: {Cause}"))?;

	Ok(Bytes)
}

/// Encode the ICNS entries Tauri's macOS path expects.
pub fn Icns(Tree:&usvg::Tree) -> Result<Vec<u8>, String> {
	const Entries:&[(&str, u32)] = &[
		("is32", 16),
		("ic11", 32),
		("il32", 32),
		("ic12", 64),
		("ic07", 128),
		("ic13", 256),
		("ic08", 256),
		("ic14", 512),
		("ic09", 512),
		("ic10", 1024),
	];

	let mut Family = icns::IconFamily::new();

	for (Ostype, Size) in Entries {
		let Raster = Image(Tree, *Size)?;

		let Png = Png(&Raster)?;

		let Picture = icns::Image::read_png(&Png[..])
			.map_err(|Cause| format!("icon ICNS image: {Cause}"))?;

		let Kind = icns::IconType::from_ostype(
			Ostype
				.parse()
				.map_err(|Cause| format!("icon ICNS type: {Cause}"))?,
		)
		.ok_or_else(|| format!("icon ICNS: unknown type {Ostype}"))?;

		Family
			.add_icon_with_type(&Picture, Kind)
			.map_err(|Cause| format!("icon ICNS add: {Cause}"))?;
	}

	let mut Bytes = Vec::new();

	Family
		.write(&mut Bytes)
		.map_err(|Cause| format!("icon ICNS encode: {Cause}"))?;

	Ok(Bytes)
}
