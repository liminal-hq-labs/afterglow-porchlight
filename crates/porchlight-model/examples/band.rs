// Write the left band as a PPM image, for looking at: `cargo run -p porchlight-model --example band -- WIDTH HEIGHT OUT.ppm`.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

use std::io::Write;

fn main() {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let (width, height) = (
		args[0].parse::<usize>().unwrap(),
		args[1].parse::<usize>().unwrap(),
	);
	let pixels = porchlight_model::art::band(width, height);
	let mut file = std::fs::File::create(&args[2]).unwrap();
	write!(file, "P6\n{width} {height}\n255\n").unwrap();
	for pixel in pixels {
		file.write_all(&[(pixel >> 16) as u8, (pixel >> 8) as u8, pixel as u8])
			.unwrap();
	}
}
