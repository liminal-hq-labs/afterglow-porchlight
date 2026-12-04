// A strict TOML subset parser for Porchlight pages files: tables, arrays of tables, strings, integers and booleans.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The subset is what a pages file needs and nothing else: `[table]` and `[[array.of.tables]]` headers with dotted names, bare keys,
//! basic strings (`"…"` with escapes, `"""…"""` blocks), literal strings (`'…'`, `'''…'''`), integers and booleans, and `#` comments.
//! Anything else that TOML allows (arrays, inline tables, floats, dates, dotted or quoted keys) is refused with the line and the reason,
//! so a remixer who writes valid TOML the program cannot read is told what to change. Every value and table keeps its line number.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// A problem in a document: the 1-based line it is on and what is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
	pub line: usize,
	pub message: String,
}

impl Problem {
	pub fn new(line: usize, message: impl Into<String>) -> Self {
		Self {
			line,
			message: message.into(),
		}
	}
}

/// A value of the subset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
	Str(String),
	Int(i64),
	Bool(bool),
}

impl Value {
	/// The kind of value, as a person would say it.
	pub fn kind(&self) -> &'static str {
		match self {
			Value::Str(_) => "a string",
			Value::Int(_) => "an integer",
			Value::Bool(_) => "a boolean",
		}
	}
}

/// A value and the line its key is on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
	pub line: usize,
	pub value: Value,
}

/// A table: its key and value pairs in file order, its sub-tables and its arrays of tables.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Table {
	/// The line of the table's header (0 for the root).
	pub line: usize,
	pub values: Vec<(String, Item)>,
	pub tables: Vec<(String, Table)>,
	pub arrays: Vec<(String, Vec<Table>)>,
}

impl Table {
	pub fn get(&self, key: &str) -> Option<&Item> {
		self.values
			.iter()
			.find(|(name, _)| name == key)
			.map(|(_, item)| item)
	}

	pub fn table(&self, key: &str) -> Option<&Table> {
		self.tables
			.iter()
			.find(|(name, _)| name == key)
			.map(|(_, table)| table)
	}

	pub fn array(&self, key: &str) -> Option<&[Table]> {
		self.arrays
			.iter()
			.find(|(name, _)| name == key)
			.map(|(_, tables)| tables.as_slice())
	}

	fn has(&self, key: &str) -> bool {
		self.get(key).is_some() || self.table(key).is_some() || self.array(key).is_some()
	}
}

/// Parses a document. Stops at the first problem.
pub fn parse(text: &str) -> Result<Table, Problem> {
	Parser {
		text,
		position: 0,
		line: 1,
	}
	.document()
}

struct Parser<'a> {
	text: &'a str,
	position: usize,
	line: usize,
}

/// Where the lines after a header put their keys: a path of keys from the root, each step into a table or into the last table of an array.
type Path = Vec<String>;

impl<'a> Parser<'a> {
	fn document(mut self) -> Result<Table, Problem> {
		let mut root = Table::default();
		let mut path: Path = Vec::new();
		while self.position < self.text.len() {
			self.skip_blank();
			let Some(first) = self.peek() else { break };
			match first {
				'#' => self.skip_line(),
				'\n' => self.advance_line(),
				'[' => {
					path = self.header(&mut root)?;
					self.end_of_line()?;
				}
				_ => {
					let line = self.line;
					let key = self.key()?;
					self.skip_blank();
					if self.peek() != Some('=') {
						return Err(Problem::new(
							line,
							format!("expected `=` after the key `{key}`"),
						));
					}
					self.position += 1;
					self.skip_blank();
					let value = self.value()?;
					self.end_of_line()?;
					let table = resolve(&mut root, &path, line)?;
					if table.has(&key) {
						return Err(Problem::new(
							line,
							format!("the key `{key}` is already set in this table"),
						));
					}
					table.values.push((key, Item { line, value }));
				}
			}
		}
		Ok(root)
	}

	fn peek(&self) -> Option<char> {
		self.text[self.position..].chars().next()
	}

	fn rest(&self) -> &'a str {
		&self.text[self.position..]
	}

	fn advance_line(&mut self) {
		self.position += 1;
		self.line += 1;
	}

	/// Skips spaces, tabs and a carriage return before a line ending.
	fn skip_blank(&mut self) {
		while let Some(c) = self.peek() {
			if c == ' ' || c == '\t' || (c == '\r' && self.rest()[1..].starts_with('\n')) {
				self.position += c.len_utf8();
			} else {
				break;
			}
		}
	}

	fn skip_line(&mut self) {
		while let Some(c) = self.peek() {
			if c == '\n' {
				break;
			}
			self.position += c.len_utf8();
		}
	}

	/// After a header or a value only blanks and a comment may follow on the line.
	fn end_of_line(&mut self) -> Result<(), Problem> {
		self.skip_blank();
		match self.peek() {
			None => Ok(()),
			Some('\n') => {
				self.advance_line();
				Ok(())
			}
			Some('#') => {
				self.skip_line();
				Ok(())
			}
			Some(other) => Err(Problem::new(
				self.line,
				format!("unexpected `{other}` after the value"),
			)),
		}
	}

	/// A key before `=`: a single bare key, never dotted or quoted.
	fn key(&mut self) -> Result<String, Problem> {
		let key = self.name()?;
		match self.peek() {
			Some('.') => Err(Problem::new(
				self.line,
				"dotted keys are not supported: use a table header such as `[page.action]`",
			)),
			Some('"') | Some('\'') => Err(Problem::new(
				self.line,
				"quoted keys are not supported: use a bare key of letters, digits, `_` and `-`",
			)),
			_ => Ok(key),
		}
	}

	/// One bare name: letters, digits, `_` and `-`.
	fn name(&mut self) -> Result<String, Problem> {
		let start = self.position;
		while let Some(c) = self.peek() {
			if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
				self.position += 1;
			} else {
				break;
			}
		}
		if self.position == start {
			let found = self
				.peek()
				.map_or("the end of the file".to_owned(), |c| format!("`{c}`"));
			return Err(Problem::new(
				self.line,
				format!("expected a key, found {found}"),
			));
		}
		Ok(self.text[start..self.position].to_owned())
	}

	/// Reads `[a.b]` or `[[a.b]]`, creates what it names and returns the path the next lines belong to.
	fn header(&mut self, root: &mut Table) -> Result<Path, Problem> {
		let line = self.line;
		let array = self.rest().starts_with("[[");
		self.position += if array { 2 } else { 1 };
		let mut names: Path = Vec::new();
		loop {
			self.skip_blank();
			names.push(
				self.name()
					.map_err(|problem| Problem::new(line, problem.message))?,
			);
			self.skip_blank();
			match self.peek() {
				Some('.') => self.position += 1,
				Some(']') => break,
				_ => return Err(Problem::new(line, "a table header is not closed with `]`")),
			}
		}
		self.position += 1;
		if array {
			if self.peek() != Some(']') {
				return Err(Problem::new(
					line,
					"an array-of-tables header is not closed with `]]`",
				));
			}
			self.position += 1;
		}
		let (last, parents) = names.split_last().expect("a header names at least one key");
		let parent = resolve(root, &parents.to_vec(), line)?;
		if array {
			if parent.table(last).is_some() || parent.get(last).is_some() {
				return Err(Problem::new(
					line,
					format!(
						"`{last}` is already a table or a value, so it cannot be an array of tables"
					),
				));
			}
			let table = Table {
				line,
				..Table::default()
			};
			match parent.arrays.iter_mut().find(|(name, _)| name == last) {
				Some((_, tables)) => tables.push(table),
				None => parent.arrays.push((last.clone(), alloc::vec![table])),
			}
		} else {
			if parent.has(last) {
				return Err(Problem::new(
					line,
					format!("the table `{last}` is defined twice"),
				));
			}
			parent.tables.push((
				last.clone(),
				Table {
					line,
					..Table::default()
				},
			));
		}
		Ok(names)
	}

	fn value(&mut self) -> Result<Value, Problem> {
		let line = self.line;
		let rest = self.rest();
		if rest.starts_with("\"\"\"") {
			self.position += 3;
			return self.multiline_basic().map(Value::Str);
		}
		if rest.starts_with("'''") {
			self.position += 3;
			return self.multiline_literal().map(Value::Str);
		}
		match self.peek() {
			Some('"') => {
				self.position += 1;
				self.basic().map(Value::Str)
			}
			Some('\'') => {
				self.position += 1;
				self.literal().map(Value::Str)
			}
			Some('[') => Err(Problem::new(
				line,
				"arrays are not supported: use `[[name]]` tables for lists",
			)),
			Some('{') => Err(Problem::new(
				line,
				"inline tables are not supported: use a `[table]` header",
			)),
			Some(_) => self.bare(line),
			None => Err(Problem::new(line, "expected a value after `=`")),
		}
	}

	/// A boolean or an integer.
	fn bare(&mut self, line: usize) -> Result<Value, Problem> {
		let start = self.position;
		while let Some(c) = self.peek() {
			if c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '_' | '.' | ':') {
				self.position += 1;
			} else {
				break;
			}
		}
		let word = &self.text[start..self.position];
		match word {
			"" => Err(Problem::new(line, "expected a value after `=`")),
			"true" => Ok(Value::Bool(true)),
			"false" => Ok(Value::Bool(false)),
			_ => {
				let unsigned = word.strip_prefix(['+', '-']).unwrap_or(word);
				if word.contains(['.', ':'])
					|| unsigned.contains('-')
					|| (word.contains(['e', 'E']) && !word.starts_with("0x"))
				{
					return Err(Problem::new(
						line,
						format!(
							"`{word}` is a float, date or time, which are not supported: write an integer, a boolean or a quoted string"
						),
					));
				}
				let digits = word.strip_prefix(['+', '-']).unwrap_or(word);
				if digits.is_empty()
					|| digits.starts_with('_')
					|| digits.ends_with('_')
					|| digits.contains("__")
					|| !digits.chars().all(|c| c.is_ascii_digit() || c == '_')
				{
					return Err(Problem::new(
						line,
						format!(
							"`{word}` is not a supported value: write an integer, a boolean or a quoted string"
						),
					));
				}
				if digits.len() > 1 && digits.starts_with('0') {
					return Err(Problem::new(line, format!("`{word}` has a leading zero")));
				}
				let cleaned: String = word.chars().filter(|&c| c != '_').collect();
				cleaned
					.parse::<i64>()
					.map(Value::Int)
					.map_err(|_| Problem::new(line, format!("`{word}` does not fit in 64 bits")))
			}
		}
	}

	fn basic(&mut self) -> Result<String, Problem> {
		let line = self.line;
		let mut out = String::new();
		loop {
			match self.peek() {
				None | Some('\n') => {
					return Err(Problem::new(
						line,
						"a string is not closed before the end of the line",
					));
				}
				Some('"') => {
					self.position += 1;
					return Ok(out);
				}
				Some('\\') => {
					self.position += 1;
					out.push(self.escape(line)?);
				}
				Some(c) => {
					self.control(c, line)?;
					out.push(c);
					self.position += c.len_utf8();
				}
			}
		}
	}

	fn literal(&mut self) -> Result<String, Problem> {
		let line = self.line;
		let start = self.position;
		loop {
			match self.peek() {
				None | Some('\n') => {
					return Err(Problem::new(
						line,
						"a string is not closed before the end of the line",
					));
				}
				Some('\'') => {
					let text = self.text[start..self.position].to_owned();
					self.position += 1;
					return Ok(text);
				}
				Some(c) => {
					self.control(c, line)?;
					self.position += c.len_utf8();
				}
			}
		}
	}

	/// TOML does not allow raw control characters in a string, except a tab (and a line ending in a block).
	fn control(&self, c: char, line: usize) -> Result<(), Problem> {
		if (c < ' ' && c != '\t') || c == '\u{7f}' {
			return Err(Problem::new(
				line,
				"a string holds a control character: write it as an escape such as `\\t`",
			));
		}
		Ok(())
	}

	fn escape(&mut self, line: usize) -> Result<char, Problem> {
		let Some(c) = self.peek() else {
			return Err(Problem::new(line, "a string ends in a backslash"));
		};
		self.position += c.len_utf8();
		Ok(match c {
			'b' => '\u{8}',
			't' => '\t',
			'n' => '\n',
			'f' => '\u{c}',
			'r' => '\r',
			'"' => '"',
			'\\' => '\\',
			'u' | 'U' => {
				let digits = if c == 'u' { 4 } else { 8 };
				let hex = self
					.rest()
					.get(..digits)
					.filter(|h| h.chars().all(|d| d.is_ascii_hexdigit()));
				let Some(hex) = hex else {
					return Err(Problem::new(
						line,
						format!("`\\{c}` needs {digits} hexadecimal digits"),
					));
				};
				let code = u32::from_str_radix(hex, 16).unwrap_or(0xFFFF_FFFF);
				self.position += digits;
				char::from_u32(code).ok_or_else(|| {
					Problem::new(line, format!("`\\{c}{hex}` is not a Unicode scalar value"))
				})?
			}
			other => {
				return Err(Problem::new(
					line,
					format!("`\\{other}` is not a valid escape"),
				));
			}
		})
	}

	fn multiline_basic(&mut self) -> Result<String, Problem> {
		let start_line = self.line;
		self.trim_first_newline();
		let mut out = String::new();
		loop {
			let rest = self.rest();
			if let Some(after) = rest.strip_prefix("\"\"\"") {
				// up to two quotes may sit just before the closing three
				let extra = after.chars().take_while(|&c| c == '"').count().min(2);
				out.extend(core::iter::repeat_n('"', extra));
				self.position += 3 + extra;
				return Ok(out);
			}
			match self.peek() {
				None => return Err(Problem::new(start_line, "a `\"\"\"` string is not closed")),
				Some('\n') => {
					out.push('\n');
					self.advance_line();
				}
				Some('\r') if rest[1..].starts_with('\n') => {
					out.push('\r');
					self.position += 1;
				}
				Some('\\') => {
					self.position += 1;
					// a backslash at the end of a line trims the line ending and all the blank space after it
					let after: &str = self.rest();
					let trimmed = after.trim_start_matches([' ', '\t', '\r']);
					if trimmed.starts_with('\n') {
						let skipped = &after[..after.len() - trimmed.len()];
						self.position += skipped.len();
						while let Some(c) = self.peek() {
							match c {
								'\n' => self.advance_line(),
								' ' | '\t' | '\r' => self.position += 1,
								_ => break,
							}
						}
					} else {
						out.push(self.escape(self.line)?);
					}
				}
				Some(c) => {
					if (c < ' ' && c != '\t') || c == '\u{7f}' {
						return Err(Problem::new(
							self.line,
							"a string holds a control character: write it as an escape such as `\\t`",
						));
					}
					out.push(c);
					self.position += c.len_utf8();
				}
			}
		}
	}

	fn multiline_literal(&mut self) -> Result<String, Problem> {
		let start_line = self.line;
		self.trim_first_newline();
		let mut out = String::new();
		loop {
			let rest = self.rest();
			if let Some(after) = rest.strip_prefix("'''") {
				let extra = after.chars().take_while(|&c| c == '\'').count().min(2);
				out.extend(core::iter::repeat_n('\'', extra));
				self.position += 3 + extra;
				return Ok(out);
			}
			match self.peek() {
				None => return Err(Problem::new(start_line, "a `'''` string is not closed")),
				Some('\n') => {
					out.push('\n');
					self.advance_line();
				}
				Some('\r') if rest[1..].starts_with('\n') => {
					out.push('\r');
					self.position += 1;
				}
				Some(c) => {
					out.push(c);
					self.position += c.len_utf8();
				}
			}
		}
	}

	/// A newline right after the opening delimiter of a block string is not part of it.
	fn trim_first_newline(&mut self) {
		if self.rest().starts_with("\r\n") {
			self.position += 1;
		}
		if self.peek() == Some('\n') {
			self.advance_line();
		}
	}
}

/// Follows a path from the root: each step is a sub-table, or the last table of an array of tables.
fn resolve<'t>(root: &'t mut Table, path: &Path, line: usize) -> Result<&'t mut Table, Problem> {
	let mut table = root;
	for name in path {
		if table.tables.iter().any(|(key, _)| key == name) {
			table = &mut table
				.tables
				.iter_mut()
				.find(|(key, _)| key == name)
				.expect("checked")
				.1;
		} else if let Some((_, tables)) = table.arrays.iter_mut().find(|(key, _)| key == name) {
			table = tables
				.last_mut()
				.expect("an array of tables is never empty");
		} else {
			return Err(Problem::new(
				line,
				format!("the table `{name}` has not been defined before this line"),
			));
		}
	}
	Ok(table)
}
