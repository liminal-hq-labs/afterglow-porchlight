// Tests for the window arithmetic: scaling, the action grid, bullets, titles, command lines, switches and the startup rule.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

use porchlight_model::Pages;
use porchlight_model::window::*;

#[test]
fn scales_with_the_screen() {
	assert_eq!(scale(640, 96), 640);
	assert_eq!(scale(640, 120), 800);
	assert_eq!(scale(16, 144), 24);
	assert_eq!(font_height(8, 96), -11);
	assert_eq!(font_height(8, 120), -13);
	assert_eq!(font_height(14, 96), -19);
}

#[test]
fn the_window_fits_an_800_by_600_screen_at_96_and_120_dpi() {
	assert!(scale(CLIENT_WIDTH, 96) + 8 <= 800 && scale(CLIENT_HEIGHT, 96) + 40 <= 600);
	// at 120 DPI the 640 x 440 client is 800 x 550: it fits a 1024 x 768 screen, not 800 x 600, and the program notes it
	assert!(scale(CLIENT_WIDTH, 120) <= 1024 && scale(CLIENT_HEIGHT, 120) <= 768);
}

#[test]
fn the_actions_sit_in_two_columns_under_the_body_and_above_the_bar() {
	let grid = action_grid(5, 150);
	assert_eq!(grid.len(), 5);
	assert_eq!(
		(grid[0].x, grid[1].x),
		(
			BAND_WIDTH + MARGIN,
			BAND_WIDTH + MARGIN + ACTION_WIDTH + ACTION_GAP
		)
	);
	assert_eq!(grid[0].y, grid[1].y);
	assert!(grid[2].y > grid[0].y);
	for cell in &grid {
		assert!(cell.x + cell.width <= CLIENT_WIDTH - MARGIN + 1, "{cell:?}");
		assert!(
			cell.y + cell.height <= CLIENT_HEIGHT - BAR_HEIGHT,
			"{cell:?}"
		);
	}
	assert!(action_grid(0, 150).is_empty());
}

#[test]
fn a_long_body_squeezes_the_actions_up_and_never_into_the_bar() {
	for count in 1..=6 {
		for bottom in [100, 250, 330, 400] {
			for cell in action_grid(count, bottom) {
				assert!(
					cell.y + cell.height <= CLIENT_HEIGHT - BAR_HEIGHT,
					"{count} at {bottom}: {cell:?}"
				);
				assert!(cell.y >= BODY_TOP);
			}
		}
	}
}

#[test]
fn the_bar_has_three_buttons_in_order_and_a_checkbox_that_does_not_touch_them() {
	let [back, next, close] = bar_buttons();
	assert!(back.x < next.x && next.x < close.x);
	assert_eq!(close.x + close.width, CLIENT_WIDTH - MARGIN);
	assert!(checkbox().x + checkbox().width <= back.x);
}

#[test]
fn bullets_and_line_ends() {
	assert_eq!(
		body_text("one\n\n- two\n- three\n"),
		"one\r\n\r\n\u{2022}  two\r\n\u{2022}  three"
	);
	assert_eq!(body_text("no bullets - here"), "no bullets - here");
}

#[test]
fn titles_and_steps() {
	let pages = Pages::parse("schema = 1\n[welcome]\ntitle = \"Welcome to Afterglow\"\nproduct = \"P\"\n[[page]]\nid = \"a\"\ntitle = \"Look\"\nbody = \"b\"\n").unwrap();
	assert_eq!(
		window_title(&pages, 0),
		"Welcome to Afterglow \u{2014} Look"
	);
	assert_eq!(step_text("Step {n} of {total}", 2, 8), "Step 3 of 8");
	assert_eq!(
		step_text("\u{c9}tape {n} sur {total}", 0, 8),
		"\u{c9}tape 1 sur 8"
	);
}

#[test]
fn command_lines_and_program_paths() {
	assert_eq!(
		command_line("C:\\ReactOS\\system32\\control.exe", "desk.cpl,,2"),
		"\"C:\\ReactOS\\system32\\control.exe\" desk.cpl,,2"
	);
	assert_eq!(command_line("C:\\x.exe", ""), "\"C:\\x.exe\"");
	assert_eq!(
		program_path("control.exe", "C:\\ReactOS\\system32"),
		"C:\\ReactOS\\system32\\control.exe"
	);
	assert_eq!(
		program_path("control.exe", "C:\\ReactOS\\system32\\"),
		"C:\\ReactOS\\system32\\control.exe"
	);
	assert_eq!(
		program_path("D:\\Quill\\q.exe", "C:\\ReactOS\\system32"),
		"D:\\Quill\\q.exe"
	);
}

#[test]
fn switches() {
	assert_eq!(
		Switches::parse_text("\"C:\\AGPORCH.EXE\""),
		Switches::default()
	);
	let s = Switches::parse_text("AGPORCH.EXE /STARTUP /Selftest /noanim");
	assert!(s.startup && s.selftest && s.no_animation && s.autoplay_ms.is_none());
	assert_eq!(
		Switches::parse_text("x /autoplay 1500").autoplay_ms,
		Some(1500)
	);
	assert_eq!(
		Switches::parse_text("x /autoplay 5").autoplay_ms,
		Some(100),
		"clamped"
	);
	assert_eq!(Switches::parse_text("x /autoplay soon").autoplay_ms, None);
	let units: Vec<u16> = "x /startup".encode_utf16().collect();
	assert!(Switches::parse(&units).startup);
}

#[test]
fn an_automatic_start_is_skipped_for_the_machine_switch_the_live_disc_and_safe_mode() {
	assert!(!skip_startup(false, false, false));
	assert!(skip_startup(true, false, false));
	assert!(skip_startup(false, true, false));
	assert!(skip_startup(false, false, true));
}

#[test]
fn paging_stays_inside_the_tour() {
	assert_eq!(next_page(0, 8), 1);
	assert_eq!(next_page(7, 8), 7);
	assert_eq!(previous_page(0), 0);
	assert_eq!(previous_page(3), 2);
	assert_eq!(clamp_page(99, 8), 7);
	assert_eq!(clamp_page(2, 8), 2);
	assert_eq!(clamp_page(5, 0), 0);
}

#[test]
fn play_scripts() {
	assert_eq!(
		Switches::parse_text("x /play next,action:1,check,back,close")
			.play
			.as_deref(),
		Some("next,action:1,check,back,close")
	);
	assert_eq!(
		parse_play("next, ACTION:2 ,check,close").unwrap(),
		vec![
			PlayStep::Next,
			PlayStep::Action(2),
			PlayStep::Check,
			PlayStep::Close
		]
	);
	assert!(
		parse_play("next,jump")
			.unwrap_err()
			.contains("`jump` is not a step")
	);
	assert!(parse_play("action:x").is_err());
	assert_eq!(Switches::parse_text("x").play, None);
	assert_eq!(
		Switches::parse_text("x /play next /playms 9000").play_ms,
		Some(9000)
	);
	assert_eq!(Switches::parse_text("x /playms 1").play_ms, Some(200));
}

#[test]
fn the_language_list_sits_in_a_strip_just_above_the_bars_rule() {
	let boxes = language_strip();
	let rule = CLIENT_HEIGHT - BAR_HEIGHT;
	assert!(
		boxes.list.y + 21 < rule,
		"the visible row ends above the rule"
	);
	assert!(boxes.list.y + 21 >= rule - 12, "and is close to it");
	assert_eq!(boxes.list.x, boxes.label.x + boxes.label.width + 4);
	assert_eq!(
		boxes.label.x,
		BAND_WIDTH + MARGIN,
		"at the left of the content"
	);
	assert!(
		boxes.label.y >= boxes.list.y && boxes.label.y + boxes.label.height <= boxes.list.y + 21
	);
}

#[test]
fn a_chooser_is_a_label_row_and_a_row_of_pictures_in_the_pictures_aspect() {
	for count in [1, 3, 5, 6] {
		let boxes = chooser_layout(100, count);
		assert_eq!(boxes.items.len(), count);
		assert!(
			boxes.dark.y == boxes.light.y && boxes.light.x > boxes.dark.x + boxes.dark.width - 1
		);
		assert!(boxes.light.x + boxes.light.width <= CLIENT_WIDTH - MARGIN);
		assert!(
			boxes.label.x + boxes.label.width <= boxes.dark.x,
			"the label does not run into the pair"
		);
		let last = boxes.items.last().unwrap();
		assert!(
			last.x + last.width <= CLIENT_WIDTH - MARGIN,
			"{count} pictures fit"
		);
		assert!(
			boxes
				.items
				.windows(2)
				.all(|pair| pair[1].x >= pair[0].x + pair[0].width),
			"no overlap"
		);
		assert_eq!(
			boxes.picture.1,
			boxes.picture.0 * 163 / 180,
			"the previews are 180 x 163"
		);
		assert_eq!(boxes.below, last.y + last.height);
		assert!(boxes.items[0].y > boxes.label.y + boxes.label.height);
	}
	assert_eq!(chooser_layout(100, 5).picture, (86, 77));
}

#[test]
fn remember_is_a_switch() {
	assert!(Switches::parse_text("x /play next,close /remember").remember);
	assert!(!Switches::parse_text("x /play next,close").remember);
}

#[test]
fn high_contrast_is_the_flag_in_the_systems_answer() {
	use porchlight_model::window::is_high_contrast;
	assert!(is_high_contrast(1));
	assert!(is_high_contrast(0x81)); // with HCF_AVAILABLE and others set
	assert!(!is_high_contrast(0));
	assert!(!is_high_contrast(0x80)); // available but off
}

#[test]
fn contrast_is_a_switch() {
	assert!(Switches::parse_text("x /contrast").contrast);
	assert!(!Switches::parse_text("x /selftest").contrast);
}

#[test]
fn play_knows_choices_modes_and_escape() {
	use porchlight_model::window::fill;
	assert_eq!(
		parse_play("choose:3,light,dark,escape").unwrap(),
		vec![
			PlayStep::Choose(3),
			PlayStep::Mode(true),
			PlayStep::Mode(false),
			PlayStep::Escape
		]
	);
	assert!(parse_play("choose:x").is_err());
	assert_eq!(
		fill(
			"\u{201c}{label}\u{201d}: {program} {error} {label}",
			&[("label", "Q"), ("program", "p.exe"), ("error", "5")]
		),
		"\u{201c}Q\u{201d}: p.exe 5 Q"
	);
}

#[test]
fn a_click_while_a_choice_applies_waits_and_is_not_lost() {
	// the owner's report: clicking back along the row of swatches within two seconds of the last click did nothing
	let mut gate = ChoiceGate::new();
	assert_eq!(gate.click(1), Some(1), "the first click applies at once");
	assert_eq!(gate.click(0), None, "a click on the swatch behind it waits");
	assert_eq!(gate.settle(), Some(0), "and applies when the first settles");
	assert_eq!(
		gate.click(4),
		None,
		"the second is still applying, so the next waits too"
	);
	assert_eq!(gate.settle(), Some(4));
	assert_eq!(gate.settle(), None, "nothing is left over");
	assert_eq!(gate.click(2), Some(2), "and then the gate is free again");
}

#[test]
fn only_the_latest_click_that_waits_applies() {
	let mut gate = ChoiceGate::new();
	assert_eq!(gate.click(0), Some(0));
	for n in [1, 2, 3, 2] {
		assert_eq!(gate.click(n), None);
	}
	assert_eq!(
		gate.settle(),
		Some(2),
		"the last click wins and the ones between are dropped"
	);
	assert_eq!(gate.settle(), None);
}

#[test]
fn a_click_that_waits_is_forgotten_when_the_page_changes() {
	let mut gate = ChoiceGate::new();
	assert_eq!(gate.click(3), Some(3));
	assert_eq!(gate.click(4), None);
	gate.forget();
	assert_eq!(gate.settle(), None);
	assert_eq!(gate.click(1), Some(1));
}

#[test]
fn clicks_at_any_pace_in_any_direction_end_on_the_last_swatch() {
	// the guest run: forward and back along five swatches, 0.3 s to 2.5 s apart, each apply taking 1.8 s to settle
	let row = [1usize, 2, 1, 0, 4, 3, 0, 2];
	for gap_ms in [300u32, 600, 1200, 2500] {
		let mut gate = ChoiceGate::new();
		let (mut settles_at, mut applied) = (None::<u32>, None);
		for (i, &n) in row.iter().enumerate() {
			let now = i as u32 * gap_ms;
			while let Some(at) = settles_at.filter(|&at| at <= now) {
				settles_at = gate.settle().map(|next| {
					applied = Some(next);
					at + 1800
				});
			}
			if let Some(n) = gate.click(n) {
				applied = Some(n);
				settles_at = Some(now + 1800);
			}
		}
		while let Some(at) = settles_at {
			settles_at = gate.settle().map(|next| {
				applied = Some(next);
				at + 1800
			});
		}
		assert_eq!(applied, Some(2), "gap {gap_ms} ms");
	}
}
