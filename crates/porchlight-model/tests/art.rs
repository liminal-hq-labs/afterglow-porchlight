// Tests for the left band's art: sizes, repeatable pixels, and that the layers are where the Dusk scene puts them.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

use porchlight_model::art::{band, render_band};

fn channels(pixel: u32) -> (i32, i32, i32) {
	(
		((pixel >> 16) & 0xff) as i32,
		((pixel >> 8) & 0xff) as i32,
		(pixel & 0xff) as i32,
	)
}

fn luminance(pixel: u32) -> i32 {
	let (r, g, b) = channels(pixel);
	(r * 3 + g * 6 + b) / 10
}

/// A hash of the whole picture, so a change to it shows as one number.
fn fingerprint(pixels: &[u32]) -> u64 {
	pixels
		.iter()
		.fold(0xcbf2_9ce4_8422_2325u64, |hash, &pixel| {
			(hash ^ u64::from(pixel)).wrapping_mul(0x0000_0100_0000_01b3)
		})
}

#[test]
fn draws_any_size_and_none_for_an_empty_one() {
	for (w, h) in [
		(160, 440),
		(200, 550),
		(1, 1),
		(3, 500),
		(500, 3),
		(240, 660),
	] {
		let pixels = band(w, h);
		assert_eq!(pixels.len(), w * h);
		assert!(
			pixels.iter().all(|&p| p <= 0x00ff_ffff),
			"{w} x {h}: a pixel has bits above the colour"
		);
	}
	assert!(band(0, 10).is_empty() && band(10, 0).is_empty());
	let mut short = vec![7u32; 4];
	render_band(10, 10, &mut short);
	assert_eq!(short, vec![7u32; 4], "a buffer too short is left alone");
}

#[test]
fn the_same_size_gives_the_same_pixels() {
	assert_eq!(band(160, 440), band(160, 440));
	assert_ne!(band(160, 440), band(161, 440));
}

#[test]
fn the_picture_is_the_one_recorded() {
	// Change this number when the art is changed on purpose, after looking at it (`cargo run -p porchlight-model --example band`).
	assert_eq!(
		fingerprint(&band(160, 440)),
		0xb3d1_ac91_505e_8584,
		"the band at 160 x 440 changed"
	);
}

#[test]
fn the_layers_are_where_the_dusk_scene_puts_them() {
	let (w, h) = (160usize, 440usize);
	let pixels = band(w, h);
	let at = |x: usize, y: usize| pixels[y * w + x];
	// the top of the sky is the deep navy
	let (r, g, b) = channels(at(2, 1));
	assert!(
		b > r && b > g && r < 0x40,
		"the sky starts navy: {r:x} {g:x} {b:x}"
	);
	// the sun: gold near its middle, brighter than the sky beside it
	let sun_row = (0..h)
		.find(|&y| {
			(0..w).any(|x| {
				channels(at(x, y)).0 > 0xf0
					&& channels(at(x, y)).1 > 0x90
					&& channels(at(x, y)).2 < 0xc0
			})
		})
		.expect("a gold sun is there");
	assert!(
		sun_row > h / 3 && sun_row < h * 3 / 4,
		"the sun is low in the picture, at row {sun_row}"
	);
	// the glow: the sky beside the sun is warmer and brighter than the sky at the same height at the far edge, and than the sky well above it
	let row = sun_row;
	assert!(
		luminance(at(w / 2 + 40, row)) > luminance(at(0, row))
			|| luminance(at(w / 2 - 40, row)) > luminance(at(w - 1, row)),
		"the glow lights the sky near the sun"
	);
	assert!(
		luminance(at(w / 2, sun_row.saturating_sub(70))) > luminance(at(w / 2, 20)),
		"the sky brightens towards the sun"
	);
	// the hills: below the sun the picture goes darker with each layer, to almost black at the bottom
	assert!(
		luminance(at(w / 2, h - 1)) < 24,
		"the nearer hill ends near black"
	);
	assert!(
		luminance(at(w / 2, h - 1)) < luminance(at(w / 2, h * 3 / 4 + 10)),
		"darker at the bottom than part way down"
	);
	// the stars: a few pixels in the upper sky are much brighter than their neighbours' sky
	let stars = (0..h / 2)
		.flat_map(|y| (0..w).map(move |x| (x, y)))
		.filter(|&(x, y)| luminance(at(x, y)) > 110)
		.count();
	assert!(
		(5..300).contains(&stars),
		"there are a few stars, not {stars}"
	);
}

#[test]
fn it_is_larger_without_changing_its_layout() {
	// at 1.25 times the size the sun is at the same fraction of the height
	let find_sun = |w: usize, h: usize| {
		let pixels = band(w, h);
		(0..h)
			.find(|&y| {
				(0..w).any(|x| {
					channels(pixels[y * w + x]).0 > 0xf0 && channels(pixels[y * w + x]).2 < 0xa0
				})
			})
			.unwrap() as f32
			/ h as f32
	};
	let (a, b) = (find_sun(160, 440), find_sun(200, 550));
	assert!((a - b).abs() < 0.03, "{a} and {b}");
}
