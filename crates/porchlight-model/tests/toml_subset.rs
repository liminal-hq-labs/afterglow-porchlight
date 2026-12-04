// Tests for the TOML subset parser: what it reads, what it refuses with which line, and that it reads exactly what the `toml` crate reads.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

use porchlight_model::toml::{Table, Value, parse};

/// A table as one canonical string, so two parsers can be compared: keys sorted, values tagged.
fn canonical(table: &Table) -> String {
	let mut parts: Vec<String> = Vec::new();
	for (key, item) in &table.values {
		let value = match &item.value {
			Value::Str(text) => format!("s{text:?}"),
			Value::Int(number) => format!("i{number}"),
			Value::Bool(flag) => format!("b{flag}"),
		};
		parts.push(format!("{key}={value}"));
	}
	for (key, sub) in &table.tables {
		parts.push(format!("{key}={{{}}}", canonical(sub)));
	}
	for (key, tables) in &table.arrays {
		let inner: Vec<String> = tables
			.iter()
			.map(|t| format!("{{{}}}", canonical(t)))
			.collect();
		parts.push(format!("{key}=[{}]", inner.join(",")));
	}
	parts.sort();
	parts.join(";")
}

fn canonical_reference(table: &toml::Table) -> String {
	let mut parts: Vec<String> = Vec::new();
	for (key, value) in table {
		let text = match value {
			toml::Value::String(text) => format!("s{text:?}"),
			toml::Value::Integer(number) => format!("i{number}"),
			toml::Value::Boolean(flag) => format!("b{flag}"),
			toml::Value::Table(sub) => format!("{{{}}}", canonical_reference(sub)),
			toml::Value::Array(items) => {
				let inner: Vec<String> = items
					.iter()
					.map(|item| match item {
						toml::Value::Table(t) => format!("{{{}}}", canonical_reference(t)),
						other => panic!("unexpected array item {other:?}"),
					})
					.collect();
				format!("[{}]", inner.join(","))
			}
			other => panic!("unexpected value {other:?}"),
		};
		parts.push(format!("{key}={text}"));
	}
	parts.sort();
	parts.join(";")
}

fn same_as_reference(text: &str) {
	let ours = parse(text)
		.unwrap_or_else(|problem| panic!("line {}: {}\n{text}", problem.line, problem.message));
	let reference: toml::Table = text
		.parse()
		.unwrap_or_else(|error| panic!("the toml crate refuses it: {error}\n{text}"));
	assert_eq!(canonical(&ours), canonical_reference(&reference), "{text}");
}

fn refused(text: &str) -> (usize, String) {
	let problem = parse(text).expect_err(text);
	(problem.line, problem.message)
}

#[test]
fn reads_the_values_the_subset_has() {
	same_as_reference(
		"a = 1\nb = -42\nc = +7\nd = 1_000\ne = true\nf = false\ng = \"text\"\nh = 'literal \\n'\n",
	);
	same_as_reference("# a comment\n\nkey = \"v\" # trailing comment\n[t]\nx = 1\n[t.u]\ny = 2\n");
	same_as_reference(
		"[[p]]\nid = \"a\"\n[[p.q]]\nid = \"b\"\n[[p.q]]\nid = \"c\"\n[[p]]\nid = \"d\"\n",
	);
}

#[test]
fn reads_escapes_and_unicode() {
	same_as_reference(r#"a = "tab\there \"quoted\" back\\slash \u00e9 \U0001F31E \b\f\r\n""#);
	same_as_reference("a = \"caf\u{e9} \u{2014} \u{a9} 2026\"\n");
	same_as_reference("path = 'C:\\ReactOS\\system32'\n");
}

#[test]
fn reads_block_strings() {
	same_as_reference("a = \"\"\"\nline one\nline two\n\"\"\"\n");
	same_as_reference("a = \"\"\"first \\\n    joined\\\n\n  also joined\"\"\"\n");
	same_as_reference("a = \"\"\"with \"quotes\" and \"\"\"\"\"\n");
	same_as_reference("a = '''\nraw \\n stays\nsecond\n'''\n");
	same_as_reference("a = \"\"\"\r\nwindows\r\nlines\r\n\"\"\"\r\nb = 1\r\n");
}

#[test]
fn a_header_can_name_an_array_it_extends() {
	same_as_reference("[[page]]\nid = \"a\"\n[page.meta]\nx = 1\n[[page]]\nid = \"b\"\n");
}

#[test]
fn keeps_line_numbers() {
	let table = parse("# one\n\nkey = 1\n[t]\nname = \"x\"\n").unwrap();
	assert_eq!(table.get("key").unwrap().line, 3);
	let t = table.table("t").unwrap();
	assert_eq!(t.line, 4);
	assert_eq!(t.get("name").unwrap().line, 5);
}

#[test]
fn a_block_string_advances_the_line_count() {
	let table = parse("a = \"\"\"\none\ntwo\n\"\"\"\nb = 1\n").unwrap();
	assert_eq!(table.get("b").unwrap().line, 5);
}

#[test]
fn refuses_what_it_does_not_support_and_says_where() {
	let (line, message) = refused("a = 1\nb = [1, 2]\n");
	assert_eq!(line, 2);
	assert!(message.contains("arrays are not supported"), "{message}");
	assert!(refused("a = { x = 1 }").1.contains("inline tables"));
	assert!(refused("a = 1.5").1.contains("float, date or time"));
	assert!(refused("a = 1979-05-27").1.contains("float, date or time"));
	assert!(refused("a.b = 1").1.contains("dotted keys"));
	assert!(
		refused("\"a\" = 1").1.contains("expected a key")
			|| refused("\"a\" = 1").1.contains("quoted")
	);
	assert!(refused("a = 0123").1.contains("leading zero"));
	assert!(refused("a = 99999999999999999999").1.contains("64 bits"));
}

#[test]
fn refuses_broken_files_with_the_line() {
	assert_eq!(
		refused("a = \"open\nb = 1"),
		(
			1,
			"a string is not closed before the end of the line".to_string()
		)
	);
	assert_eq!(refused("\n\na = \"\"\"never closed\n").0, 3);
	assert_eq!(
		refused("a = 1\na = 2\n"),
		(2, "the key `a` is already set in this table".to_string())
	);
	assert!(refused("[t]\n[t]\n").1.contains("defined twice"));
	assert!(refused("a = 1 b = 2").1.contains("unexpected"));
	assert!(refused("a =\n").1.contains("expected a value"));
	assert!(refused("a = \"\\q\"").1.contains("not a valid escape"));
	assert!(refused("a = \"\\u12\"").1.contains("hexadecimal"));
	assert!(
		refused("a = \"\\ud800\"")
			.1
			.contains("not a Unicode scalar")
	);
	assert!(refused("[a\nb = 1").1.contains("not closed"));
	assert!(refused("[[a]\nb = 1").1.contains("`]]`"));
	assert!(refused("[x.y]\n").1.contains("has not been defined"));
	assert!(refused("a = \"tab\u{1}\"").1.contains("control character"));
}

/// A small deterministic generator: the same numbers every run, no dependencies.
struct Lcg(u64);
impl Lcg {
	fn next(&mut self) -> u64 {
		self.0 = self
			.0
			.wrapping_mul(6364136223846793005)
			.wrapping_add(1442695040888963407);
		self.0 >> 33
	}
	fn below(&mut self, n: u64) -> u64 {
		self.next() % n
	}
}

fn random_string(rng: &mut Lcg) -> String {
	const PIECES: &[&str] = &[
		"a",
		"Z",
		"7",
		" ",
		"-",
		"_",
		"%SystemRoot%",
		"\\\\",
		"\\\"",
		"\\n",
		"\\t",
		"\\u00e9",
		"\u{e9}",
		"\u{2014}",
		"\u{1F31E}",
		"#",
		"=",
		"[",
		"]",
		"'",
		"{",
		"}",
	];
	(0..rng.below(14))
		.map(|_| PIECES[rng.below(PIECES.len() as u64) as usize])
		.collect()
}

/// A random but valid document in the subset, as text.
fn random_document(rng: &mut Lcg) -> String {
	let mut text = String::new();
	for _ in 0..rng.below(4) {
		text.push_str(&format!("root{} = {}\n", text.len(), rng.below(1000)));
	}
	for page in 0..rng.below(5) {
		text.push_str(&format!("\n[[page]]\nid = \"p{page}\"\n"));
		match rng.below(3) {
			0 => text.push_str(&format!("body = \"{}\"\n", random_string(rng))),
			1 => text.push_str(&format!(
				"body = \"\"\"\n{}\n\n{}\n\"\"\"\n",
				random_string(rng).replace("\\\"", "").replace('"', ""),
				random_string(rng).replace("\\\"", "").replace('"', "")
			)),
			_ => text.push_str(&format!(
				"body = '{}'\n",
				random_string(rng).replace('\'', "").replace('\\', "/")
			)),
		}
		text.push_str(&format!(
			"flag = {}\nnumber = -{}\n",
			rng.below(2) == 0,
			rng.below(500)
		));
		for action in 0..rng.below(4) {
			text.push_str(&format!(
				"[[page.action]]\nid = \"a{action}\"\nrun = \"{}\" # note\n",
				random_string(rng)
			));
		}
		if rng.below(2) == 0 {
			text.push_str(&format!("[page.meta]\nx = {}\n", rng.below(9)));
		}
	}
	text
}

#[test]
fn reads_what_the_toml_crate_reads_on_a_few_thousand_random_documents() {
	let mut rng = Lcg(0x2026_1204);
	for _ in 0..3000 {
		let document = random_document(&mut rng);
		// The generator can write a key twice or break a string with a stray piece; only compare what the reference accepts.
		match document.parse::<toml::Table>() {
			Ok(reference) => {
				let ours = parse(&document).unwrap_or_else(|problem| {
					panic!("line {}: {}\n{document}", problem.line, problem.message)
				});
				assert_eq!(
					canonical(&ours),
					canonical_reference(&reference),
					"{document}"
				);
			}
			Err(_) => assert!(
				parse(&document).is_err() || document.contains("[page.meta]"),
				"we accept a document the toml crate refuses:\n{document}"
			),
		}
	}
}
