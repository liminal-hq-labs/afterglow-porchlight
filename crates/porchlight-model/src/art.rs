// The art of the window's left band, drawn in code: the Dusk scene as layers, with a glowing sun, for any size.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! [`render_band`] fills a buffer of `0x00RRGGBB` pixels with the Dusk landscape of the Afterglow wallpapers in miniature, from the top: the
//! sky ramp, a few stars, a soft radial glow, the sun, a far hill tinted rose and a nearer, darker hill. The glow also warms the hills, so
//! the sun seems to light them. It uses only `+ - * /` on `f32` (no maths library), so it runs in the program, which has no C runtime, and
//! the same code runs in the host tests. The picture is static. Palette and shapes follow `docs/decisions.md` (WLC-31).

use alloc::vec::Vec;

const SKY: [(f32, u32); 5] = [
	(0.0, 0x1f2554),
	(0.28, 0x2a3164),
	(0.52, 0x42396c),
	(0.78, 0x643f68),
	(1.0, 0x7a4562),
];
const GOLD: u32 = 0xffaa40;
const GOLD_LIGHT: u32 = 0xffd08e;
const PALE: u32 = 0xffe7c4;
const ROSE: u32 = 0xc9354e;
const FAR_TOP: u32 = 0x6e4268;
const FAR_BOTTOM: u32 = 0x2a2650;
const NEAR_TOP: u32 = 0x1c1c40;
const NEAR_BOTTOM: u32 = 0x0a0e24;
const STAR: u32 = 0xfff3de;

type Rgb = [f32; 3];

fn rgb(hex: u32) -> Rgb {
	[
		((hex >> 16) & 0xff) as f32,
		((hex >> 8) & 0xff) as f32,
		(hex & 0xff) as f32,
	]
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
	let t = t.clamp(0.0, 1.0);
	[
		a[0] + (b[0] - a[0]) * t,
		a[1] + (b[1] - a[1]) * t,
		a[2] + (b[2] - a[2]) * t,
	]
}

fn pack(c: Rgb) -> u32 {
	let byte = |v: f32| (v + 0.5).clamp(0.0, 255.0) as u32;
	(byte(c[0]) << 16) | (byte(c[1]) << 8) | byte(c[2])
}

/// A sine with no maths library: the Bhaskara approximation on a reduced angle, good to about 0.2%, which a hill's edge cannot show.
fn sine(x: f32) -> f32 {
	const PI: f32 = core::f32::consts::PI;
	let mut turns = x / (2.0 * PI);
	turns -= (turns as i32) as f32;
	if turns < 0.0 {
		turns += 1.0;
	}
	let angle = turns * 2.0 * PI;
	let (half, sign) = if angle > PI {
		(angle - PI, -1.0)
	} else {
		(angle, 1.0)
	};
	let product = half * (PI - half);
	sign * 16.0 * product / (5.0 * PI * PI - 4.0 * product)
}

fn sky_at(t: f32) -> Rgb {
	let t = t.clamp(0.0, 1.0);
	for pair in SKY.windows(2) {
		if t <= pair[1].0 {
			return mix(
				rgb(pair[0].1),
				rgb(pair[1].1),
				(t - pair[0].0) / (pair[1].0 - pair[0].0),
			);
		}
	}
	rgb(SKY[SKY.len() - 1].1)
}

/// A hash of a pixel, for the stars.
fn hash(x: u32, y: u32) -> u32 {
	let mut h = x
		.wrapping_mul(374_761_393)
		.wrapping_add(y.wrapping_mul(668_265_263));
	h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
	h ^ (h >> 16)
}

/// The crest of a hill at column `x` of `width`: a base height with two slow waves, in pixels from the top.
fn crest(x: f32, width: f32, base: f32, wave: [(f32, f32, f32); 2]) -> f32 {
	let t = x / width * 2.0 * core::f32::consts::PI;
	base - wave[0].0 * sine(t * wave[0].1 + wave[0].2) - wave[1].0 * sine(t * wave[1].1 + wave[1].2)
}

/// How far a pixel row is inside a shape that begins at `edge` (0 above it, 1 a pixel below it), for a soft edge.
fn cover(row: f32, edge: f32) -> f32 {
	(row + 1.0 - edge).clamp(0.0, 1.0)
}

/// Draws the band into `out`, `width * height` pixels as `0x00RRGGBB`, row by row from the top. Does nothing for an empty size or a short buffer.
pub fn render_band(width: usize, height: usize, out: &mut [u32]) {
	if width == 0 || height == 0 || out.len() < width * height {
		return;
	}
	let (w, h) = (width as f32, height as f32);
	let horizon = h * 0.70;
	let sun_x = w * 0.5;
	let sun_r = w * 0.17;
	let far_base = h * 0.70;
	let near_base = h * 0.81;
	let far_wave = [(h * 0.028, 1.0, 0.6), (h * 0.010, 2.3, 1.2)];
	let near_wave = [(h * 0.036, 0.8, 2.4), (h * 0.012, 1.9, 0.3)];
	let sun_y = crest(sun_x, w, far_base, far_wave) - sun_r * 0.35;
	let glow_radius = w * 1.05;
	let glow_radius2 = glow_radius * glow_radius;
	let gold = rgb(GOLD);
	let rose = rgb(ROSE);
	let star = rgb(STAR);
	for y in 0..height {
		let row = y as f32;
		let sky = sky_at(row / horizon);
		let far_bottom_t = ((row - far_base) / (h * 0.3)).clamp(0.0, 1.0);
		let near_bottom_t = ((row - near_base) / (h * 0.2)).clamp(0.0, 1.0);
		for x in 0..width {
			let col = x as f32 + 0.5;
			// the glow, as a falloff of the squared distance, taller than wide so it spreads along the horizon
			let (dx, dy) = (col - sun_x, (row - sun_y) * 1.35);
			let near = 1.0 - (dx * dx + dy * dy) / glow_radius2;
			let glow = if near > 0.0 { near * near } else { 0.0 };
			let glow_colour = mix(rose, gold, glow * glow * 1.6);
			// the sky, its stars and the glow over them
			let mut colour = sky;
			if row < h * 0.5 {
				let value = hash(x as u32, y as u32);
				if value % 997 < 3 {
					let fade = 1.0 - row / (h * 0.5);
					let strength =
						(0.45 + (value >> 12 & 0xff) as f32 / 255.0 * 0.5) * fade * (1.0 - glow);
					colour = mix(colour, star, strength);
				}
			}
			colour = mix(colour, glow_colour, glow * 0.62);
			// the sun, three flat tones with a soft edge
			let (sx, sy) = (col - sun_x, row + 0.5 - sun_y);
			let distance2 = sx * sx + sy * sy;
			if distance2 < (sun_r + 1.0) * (sun_r + 1.0) {
				let edge = ((sun_r * sun_r - distance2) / (2.0 * sun_r) + 0.5).clamp(0.0, 1.0);
				let inside = (distance2 / (sun_r * sun_r)).min(1.0);
				let tone = if inside < 0.11 {
					rgb(PALE)
				} else if inside < 0.44 {
					rgb(GOLD_LIGHT)
				} else {
					gold
				};
				colour = mix(colour, tone, edge);
			}
			// the far hill: rose-tinted, lit from the sun, with a light rim on its crest
			let far_edge = crest(col, w, far_base, far_wave);
			let far = cover(row, far_edge);
			if far > 0.0 {
				let mut hill = mix(rgb(FAR_TOP), rgb(FAR_BOTTOM), far_bottom_t);
				hill = mix(hill, glow_colour, glow * 0.34);
				if row - far_edge < 1.5 {
					hill = mix(hill, rgb(0xb0607a), 0.45 * (1.0 - glow * 0.3));
				}
				colour = mix(colour, hill, far);
			}
			// the nearer hill, darker, with a faint rim
			let near_edge = crest(col, w, near_base, near_wave);
			let nearer = cover(row, near_edge);
			if nearer > 0.0 {
				let mut hill = mix(rgb(NEAR_TOP), rgb(NEAR_BOTTOM), near_bottom_t);
				hill = mix(hill, glow_colour, glow * 0.10);
				if row - near_edge < 1.2 {
					hill = mix(hill, rgb(0x4a4580), 0.35);
				}
				colour = mix(colour, hill, nearer);
			}
			out[y * width + x] = pack(colour);
		}
	}
}

/// A new buffer with the band drawn in it.
pub fn band(width: usize, height: usize) -> Vec<u32> {
	let mut out = alloc::vec![0u32; width * height];
	render_band(width, height, &mut out);
	out
}
