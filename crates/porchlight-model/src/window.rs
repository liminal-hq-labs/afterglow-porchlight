// The parts of the paged window that are plain arithmetic and text: scaling, the action grid, bullets, titles, command lines and switches.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Everything here is pure, so the host tests cover it; the program in `platforms/win32` only calls Windows around it. All sizes are in
//! pixels at 96 DPI and scaled by [`scale`] for the screen the window opens on.

use alloc::string::String;
use alloc::vec::Vec;

use crate::pages::Pages;

/// The client area of the window at 96 DPI: it fits an 800 x 600 screen with a taskbar.
pub const CLIENT_WIDTH: i32 = 640;
pub const CLIENT_HEIGHT: i32 = 440;
/// The left band that carries the art and "Step n of m".
pub const BAND_WIDTH: i32 = 160;
/// Space between the band and the text, and at the right edge.
pub const MARGIN: i32 = 16;
/// The bottom bar with the checkbox and the buttons.
pub const BAR_HEIGHT: i32 = 48;
pub const TITLE_TOP: i32 = 16;
pub const TITLE_HEIGHT: i32 = 36;
pub const BODY_TOP: i32 = TITLE_TOP + TITLE_HEIGHT + 8;
pub const ACTION_WIDTH: i32 = 218;
pub const ACTION_HEIGHT: i32 = 26;
pub const ACTION_GAP: i32 = 8;
pub const BUTTON_WIDTH: i32 = 75;
pub const BUTTON_HEIGHT: i32 = 23;

/// A length at 96 DPI as pixels at `dpi`.
pub fn scale(length: i32, dpi: i32) -> i32 {
	(length * dpi + 48) / 96
}

/// The height of a font of `points` at `dpi`, as `CreateFontW` wants it: negative, so it is the character height.
pub fn font_height(points: i32, dpi: i32) -> i32 {
	-((points * dpi + 36) / 72)
}

/// A rectangle by its position and size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Box2 {
	pub x: i32,
	pub y: i32,
	pub width: i32,
	pub height: i32,
}

/// Where the action buttons go: two columns under the body, which ends at `body_bottom`. Every number is at 96 DPI. Rows that would run
/// into the bottom bar are squeezed up as far as `BAR_HEIGHT` allows, so a long body costs the actions their gap and not their place.
pub fn action_grid(count: usize, body_bottom: i32) -> Vec<Box2> {
	let left = BAND_WIDTH + MARGIN;
	let rows = count.div_ceil(2) as i32;
	let limit = CLIENT_HEIGHT - BAR_HEIGHT - MARGIN;
	let mut top = body_bottom + MARGIN;
	if top + rows * ACTION_HEIGHT + (rows - 1).max(0) * ACTION_GAP > limit {
		top = (limit - rows * ACTION_HEIGHT - (rows - 1).max(0) * ACTION_GAP).max(BODY_TOP);
	}
	(0..count as i32)
		.map(|index| Box2 {
			x: left + (index % 2) * (ACTION_WIDTH + ACTION_GAP),
			y: top + (index / 2) * (ACTION_HEIGHT + ACTION_GAP),
			width: ACTION_WIDTH,
			height: ACTION_HEIGHT,
		})
		.collect()
}

/// The language list: a small label and the list at the left of a strip just above the bottom bar's rule, on page 1 only. The list's height
/// is that of its drop-down; the visible row is about 21 px, like the bar's buttons. Every number is at 96 DPI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LanguageBoxes {
	pub label: Box2,
	pub list: Box2,
}

pub fn language_strip() -> LanguageBoxes {
	let row = CLIENT_HEIGHT - BAR_HEIGHT - 8 - 21;
	LanguageBoxes {
		label: Box2 {
			x: BAND_WIDTH + MARGIN,
			y: row + 4,
			width: 70,
			height: 16,
		},
		list: Box2 {
			x: BAND_WIDTH + MARGIN + 74,
			y: row,
			width: 180,
			height: 130,
		},
	}
}

/// Where a chooser goes: its label at the left and the Dark and Light pair at the right of one row, then a row of pictures with their
/// words under them, below the body that ends at `body_bottom`. `below` is where the page's action buttons may start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChooserBoxes {
	pub label: Box2,
	pub dark: Box2,
	pub light: Box2,
	pub items: Vec<Box2>,
	/// The picture's own size inside each item box (the words take the rest).
	pub picture: (i32, i32),
	pub below: i32,
}

/// The height of the words under a picture.
pub const CAPTION_HEIGHT: i32 = 16;

pub fn chooser_layout(top: i32, count: usize) -> ChooserBoxes {
	let left = BAND_WIDTH + MARGIN;
	let width = CLIENT_WIDTH - MARGIN - left;
	let label = Box2 {
		x: left,
		y: top + 3,
		width: width - 2 * 64 - 6,
		height: 16,
	};
	let dark = Box2 {
		x: left + width - 2 * 64 - 6,
		y: top,
		width: 64,
		height: 22,
	};
	let light = Box2 {
		x: dark.x + 64 + 6,
		..dark
	};
	let count = count.max(1) as i32;
	let gap = 4;
	let each = ((width - (count - 1) * gap) / count).min(86);
	let picture = (each, each * 163 / 180);
	let y = top + 28;
	let items = (0..count)
		.map(|index| Box2 {
			x: left + index * (each + gap),
			y,
			width: each,
			height: picture.1 + CAPTION_HEIGHT + 2,
		})
		.collect();
	ChooserBoxes {
		label,
		dark,
		light,
		items,
		picture,
		below: y + picture.1 + CAPTION_HEIGHT + 2,
	}
}

/// The three buttons of the bottom bar, right to left from the margin: Close, Next, Back.
pub fn bar_buttons() -> [Box2; 3] {
	let y = CLIENT_HEIGHT - BAR_HEIGHT + (BAR_HEIGHT - BUTTON_HEIGHT) / 2;
	let at = |slot: i32| Box2 {
		x: CLIENT_WIDTH - MARGIN - (slot + 1) * BUTTON_WIDTH - slot * 6,
		y,
		width: BUTTON_WIDTH,
		height: BUTTON_HEIGHT,
	};
	[at(2), at(1), at(0)]
}

/// The "Show this at startup" checkbox, at the left of the bar, beside the band's edge.
pub fn checkbox() -> Box2 {
	let y = CLIENT_HEIGHT - BAR_HEIGHT + (BAR_HEIGHT - 20) / 2;
	Box2 {
		x: BAND_WIDTH + MARGIN,
		y,
		width: 200,
		height: 20,
	}
}

/// A page body as it is drawn: a line that starts with `- ` gets a bullet and a hanging space.
pub fn body_text(body: &str) -> String {
	let mut out = String::new();
	for (index, line) in body.trim_end().split('\n').enumerate() {
		if index > 0 {
			out.push_str("\r\n");
		}
		match line.strip_prefix("- ") {
			Some(rest) => {
				out.push('\u{2022}');
				out.push_str("  ");
				out.push_str(rest);
			}
			None => out.push_str(line),
		}
	}
	out
}

/// The window title for a page: the tour's title, a dash and the page's title.
pub fn window_title(pages: &Pages, index: usize) -> String {
	title_for(&pages.welcome.title, &pages.pages[index].title)
}

/// "Step n of N" for the band, in the tour's own words: `{n}` and `{total}` in the template become the numbers.
pub fn step_text(template: &str, index: usize, total: usize) -> String {
	template
		.replace("{n}", &alloc::format!("{}", index + 1))
		.replace("{total}", &alloc::format!("{total}"))
}

/// The command line of an action: the program quoted, then its arguments as written (already expanded).
pub fn command_line(program: &str, args: &str) -> String {
	let mut line = String::new();
	line.push('"');
	line.push_str(program);
	line.push('"');
	if !args.is_empty() {
		line.push(' ');
		line.push_str(args);
	}
	line
}

/// A program that is a bare name lives in `system32`; anything else is a path already.
pub fn program_path(run: &str, system_directory: &str) -> String {
	if run.contains(['\\', '/', ':']) {
		return String::from(run);
	}
	let mut path = String::from(system_directory.trim_end_matches('\\'));
	path.push('\\');
	path.push_str(run);
	path
}

/// The switches of the command line. Compared without regard to case.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Switches {
	/// `/startup`: started automatically at logon, so it may exit at once.
	pub startup: bool,
	/// `/selftest`: open, wait a moment, exit 0.
	pub selftest: bool,
	/// `/autoplay MS`: step through the pages on a timer and exit after the last, for frames.
	pub autoplay_ms: Option<u32>,
	/// `/noanim`: reserved for the first page's glow.
	pub no_animation: bool,
	/// `/play STEPS`: press the buttons named in the steps, one every half second, for tests (see [`parse_play`]).
	pub play: Option<String>,
	/// `/playms MS`: the time between `/play` steps, 700 ms when absent. A slow machine needs seconds for a settings window to open.
	pub play_ms: Option<u32>,
	/// `/remember`: a `/play` run saves the page it ends on, as a person's own close does, for tests of the saved settings.
	pub remember: bool,
	/// `/contrast`: draw as in high contrast whatever the system says, for frames and tests.
	pub contrast: bool,
	/// `/countpages`: exit with the number of pages read, for tests of a remix's pages file.
	pub count_pages: bool,
	/// `/countlanguages`: exit with the number of language files read.
	pub count_languages: bool,
}

impl Switches {
	/// Reads a command line given as UTF-16 units, as Windows hands it over.
	pub fn parse(line: &[u16]) -> Switches {
		let text: String = char::decode_utf16(line.iter().copied())
			.map(|unit| unit.unwrap_or('?'))
			.collect();
		Switches::parse_text(&text)
	}

	pub fn parse_text(text: &str) -> Switches {
		let mut switches = Switches::default();
		let mut words = text.split_whitespace().peekable();
		while let Some(word) = words.next() {
			match word.to_ascii_lowercase().as_str() {
				"/startup" => switches.startup = true,
				"/selftest" => switches.selftest = true,
				"/noanim" => switches.no_animation = true,
				"/remember" => switches.remember = true,
				"/contrast" => switches.contrast = true,
				"/countpages" => switches.count_pages = true,
				"/countlanguages" => switches.count_languages = true,
				"/playms" => {
					switches.play_ms = words
						.peek()
						.and_then(|next| next.parse::<u32>().ok())
						.map(|ms| ms.clamp(200, 60_000))
				}
				"/play" => switches.play = words.peek().map(|next| String::from(*next)),
				"/autoplay" => {
					switches.autoplay_ms = words
						.peek()
						.and_then(|next| next.parse::<u32>().ok())
						.map(|ms| ms.clamp(100, 60_000))
				}
				_ => {}
			}
		}
		switches
	}
}

/// Whether an automatic start should be skipped: the machine switch says so, this is the live disc, or the system is in safe mode.
pub fn skip_startup(autostart_off: bool, live_disc: bool, safe_mode: bool) -> bool {
	autostart_off || live_disc || safe_mode
}

/// The next page, or the same one at the end.
pub fn next_page(index: usize, total: usize) -> usize {
	if index + 1 < total { index + 1 } else { index }
}

/// Lets one choice apply at a time without losing a click. A choice runs a command that finishes on its own a moment later, so a second
/// one started at once would race it; a click that arrives meanwhile is kept (the latest one wins) and applies when the first settles.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ChoiceGate {
	busy: bool,
	waiting: Option<usize>,
}

impl ChoiceGate {
	pub const fn new() -> Self {
		Self {
			busy: false,
			waiting: None,
		}
	}

	/// A click on choice `n`: `Some(n)` when it applies now, `None` when it waits for the one in progress.
	pub fn click(&mut self, n: usize) -> Option<usize> {
		if self.busy {
			self.waiting = Some(n);
			None
		} else {
			self.busy = true;
			Some(n)
		}
	}

	/// Whether a choice is applying.
	pub fn busy(&self) -> bool {
		self.busy
	}

	/// The one in progress has settled: the choice that was clicked meanwhile, which applies now, if there was one.
	pub fn settle(&mut self) -> Option<usize> {
		let next = self.waiting.take();
		self.busy = next.is_some();
		next
	}

	/// The choices on show were replaced, so a click that waits no longer names anything.
	pub fn forget(&mut self) {
		self.waiting = None;
	}
}

/// The previous page, or the same one at the start.
pub fn previous_page(index: usize) -> usize {
	index.saturating_sub(1)
}

/// A page index read from the registry, kept inside the tour.
pub fn clamp_page(saved: u32, total: usize) -> usize {
	(saved as usize).min(total.saturating_sub(1))
}

/// One step of a `/play` script.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayStep {
	/// Press Next.
	Next,
	/// Press Back.
	Back,
	/// Press the n-th action button of the page, counting from 0 among the ones shown.
	Action(usize),
	/// Click the "Show this at startup" box.
	Check,
	/// Click the n-th choice of the page, counting from 0 over all its choosers.
	Choose(usize),
	/// Click the Dark or the Light choice of a chooser's pair.
	Mode(bool),
	/// Press Esc where it goes back (out of a shown file), else it does nothing.
	Escape,
	/// Press Close.
	Close,
}

/// Reads a `/play` script: steps separated by commas, from `next`, `back`, `check`, `close`, `dark`, `light`, `escape`, `action:N` and `choose:N`.
pub fn parse_play(script: &str) -> Result<Vec<PlayStep>, String> {
	script
		.split(',')
		.map(|step| match step.trim().to_ascii_lowercase().as_str() {
			"next" => Ok(PlayStep::Next),
			"back" => Ok(PlayStep::Back),
			"check" => Ok(PlayStep::Check),
			"close" => Ok(PlayStep::Close),
			"dark" => Ok(PlayStep::Mode(false)),
			"light" => Ok(PlayStep::Mode(true)),
			"escape" => Ok(PlayStep::Escape),
			other => match other
				.strip_prefix("action:")
				.and_then(|n| n.parse::<usize>().ok())
			{
				Some(n) => Ok(PlayStep::Action(n)),
				None => match other.strip_prefix("choose:").and_then(|n| n.parse::<usize>().ok()) {
					Some(n) => Ok(PlayStep::Choose(n)),
					None => Err(alloc::format!(
						"`{other}` is not a step: use next, back, check, close, dark, light, escape, action:N or choose:N"
					)),
				},
			},
		})
		.collect()
}

/// The window title for a page: when the page's title is the tour's own (the first page), just that.
pub fn title_for(welcome_title: &str, page_title: &str) -> String {
	if welcome_title == page_title {
		return String::from(welcome_title);
	}
	let mut title = String::from(welcome_title);
	title.push_str(" \u{2014} ");
	title.push_str(page_title);
	title
}

/// `HCF_HIGHCONTRASTON` in the flags `SPI_GETHIGHCONTRAST` returns.
pub const HCF_HIGHCONTRASTON: u32 = 1;

/// Whether the system is in a high contrast scheme, from the flags of `HIGHCONTRASTW`. The window then draws no art in the band and no fixed
/// colours anywhere: the band, the dots and every word use the system's colours, so the scheme's own contrast holds.
pub fn is_high_contrast(flags: u32) -> bool {
	flags & HCF_HIGHCONTRASTON != 0
}

/// The text of a message with its `{token}` placeholders filled in, such as `{label}` and `{program}`.
pub fn fill(template: &str, values: &[(&str, &str)]) -> String {
	let mut out = String::from(template);
	for (token, value) in values {
		out = out.replace(&alloc::format!("{{{token}}}"), value);
	}
	out
}
