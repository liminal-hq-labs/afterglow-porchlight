// Tests for the settings backend: one contract run against every backend, layering, migrations, unknown keys, atomic writes and paths.
//
// (c) Copyright 2026 Liminal HQ, Scott Morris
// SPDX-License-Identifier: Apache-2.0 OR MIT

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use porchlight_settings::file::{FileBackend, Os, config_dir};
use porchlight_settings::textfile::SettingsFile;
use porchlight_settings::{
	Backend, Error, FakeRegistry, Key, MemoryBackend, Registry, RegistryBackend, Root, Settings,
	Value,
};

fn scratch(name: &str) -> PathBuf {
	let folder = std::env::temp_dir().join(format!(
		"porchlight-settings-test-{}-{name}",
		std::process::id()
	));
	let _ = std::fs::remove_dir_all(&folder);
	folder
}

/// The contract every backend of user keys keeps.
fn contract(mut backend: Box<dyn Backend>) {
	assert_eq!(backend.read(Key::Language), None, "empty to begin with");
	backend
		.write(Key::Language, Some(Value::Text("fr-CA".into())))
		.unwrap();
	backend
		.write(Key::LastPage, Some(Value::Number(4)))
		.unwrap();
	backend
		.write(Key::ShowAtStartup, Some(Value::Flag(true)))
		.unwrap();
	assert_eq!(
		backend.read(Key::Language),
		Some(Value::Text("fr-CA".into()))
	);
	assert_eq!(backend.read(Key::LastPage), Some(Value::Number(4)));
	assert_eq!(backend.read(Key::ShowAtStartup), Some(Value::Flag(true)));
	backend
		.write(Key::LastPage, Some(Value::Number(0)))
		.unwrap();
	assert_eq!(
		backend.read(Key::LastPage),
		Some(Value::Number(0)),
		"zero is a value, not an absence"
	);
	backend
		.write(Key::ShowAtStartup, Some(Value::Flag(false)))
		.unwrap();
	assert_ne!(
		backend.read(Key::ShowAtStartup),
		Some(Value::Flag(true)),
		"false reads as not true"
	);
	backend.write(Key::Language, None).unwrap();
	assert_eq!(backend.read(Key::Language), None, "removed");
	backend.write(Key::Language, None).unwrap();
	assert_eq!(
		backend.read(Key::AutostartMachine),
		None,
		"a user backend holds no machine key"
	);
	assert!(
		backend
			.write(Key::Language, Some(Value::Number(3)))
			.is_err(),
		"a number is not a language"
	);
}

#[test]
fn every_backend_keeps_the_contract() {
	contract(Box::new(MemoryBackend::new()));
	contract(Box::new(
		FileBackend::open(scratch("contract").join("settings.toml")).unwrap(),
	));
	contract(Box::new(RegistryBackend::user(
		FakeRegistry::new(),
		"\"C:\\ReactOS\\system32\\AGPORCH.EXE\" /startup".into(),
	)));
}

#[test]
fn the_file_backend_survives_a_reopen_and_keeps_one_previous_copy() {
	let path = scratch("reopen").join("settings.toml");
	{
		let mut backend = FileBackend::open(&path).unwrap();
		backend
			.write(Key::Language, Some(Value::Text("fr-CA".into())))
			.unwrap();
		backend
			.write(Key::LastPage, Some(Value::Number(5)))
			.unwrap();
	}
	let again = FileBackend::open(&path).unwrap();
	assert_eq!(again.read(Key::Language), Some(Value::Text("fr-CA".into())));
	assert_eq!(again.read(Key::LastPage), Some(Value::Number(5)));
	let text = std::fs::read_to_string(&path).unwrap();
	assert!(
		text.contains("version = 1\n") && text.contains("language = \"fr-CA\"\n"),
		"{text}"
	);
	assert!(
		path.with_extension("toml.previous").exists(),
		"the file a write replaced is kept once"
	);
	assert!(
		!path.with_extension("toml.tmp").exists(),
		"no temporary file is left behind"
	);
}

#[test]
fn a_failed_write_changes_nothing() {
	let folder = scratch("fails");
	std::fs::create_dir_all(&folder).unwrap();
	// the settings path is a folder, so the rename over it cannot succeed
	let path = folder.join("settings.toml");
	std::fs::create_dir_all(path.join("in")).unwrap();
	assert!(
		FileBackend::open(&path).is_err() || {
			let mut backend = FileBackend::open(&path).unwrap();
			let before = backend.read(Key::LastPage);
			let result = backend.write(Key::LastPage, Some(Value::Number(9)));
			result.is_err() && backend.read(Key::LastPage) == before
		}
	);
}

#[test]
fn unknown_keys_and_a_newer_version_are_kept() {
	let path = scratch("unknown").join("settings.toml");
	std::fs::create_dir_all(path.parent().unwrap()).unwrap();
	std::fs::write(
		&path,
		"version = 1\nlanguage = \"en\"\nfuture_toggle = true\nfuture_name = \"x\\\"y\"\n",
	)
	.unwrap();
	let mut backend = FileBackend::open(&path).unwrap();
	backend
		.write(Key::LastPage, Some(Value::Number(2)))
		.unwrap();
	let text = std::fs::read_to_string(&path).unwrap();
	assert!(
		text.contains("future_toggle = true\n") && text.contains("future_name = \"x\\\"y\"\n"),
		"{text}"
	);
	assert!(
		text.find("last_page").unwrap() < text.find("future_toggle").unwrap(),
		"known keys first, unknown ones as they were"
	);
	// a file from a newer version is read for the keys it knows and never rewritten
	std::fs::write(&path, "version = 9\nlanguage = \"fr\"\nbrand_new = 1\n").unwrap();
	let mut newer = FileBackend::open(&path).unwrap();
	assert_eq!(newer.read(Key::Language), Some(Value::Text("fr".into())));
	assert_eq!(
		newer.write(Key::LastPage, Some(Value::Number(1))),
		Err(Error::ReadOnly)
	);
	assert_eq!(
		std::fs::read_to_string(&path).unwrap(),
		"version = 9\nlanguage = \"fr\"\nbrand_new = 1\n"
	);
}

#[test]
fn version_zero_files_are_migrated_and_written_as_version_one() {
	let file =
		SettingsFile::parse("lastpage = 3\nlang = \"fr-CA\"\nstartup = true\nother = 1\n").unwrap();
	assert_eq!(file.version, 1);
	assert_eq!(file.known.get(&Key::LastPage), Some(&Value::Number(3)));
	assert_eq!(
		file.known.get(&Key::Language),
		Some(&Value::Text("fr-CA".into()))
	);
	assert_eq!(
		file.known.get(&Key::ShowAtStartup),
		Some(&Value::Flag(true))
	);
	assert_eq!(file.unknown, vec![("other".to_string(), Value::Number(1))]);
	let text = file.render();
	assert!(
		text.contains("version = 1\n")
			&& text.contains("last_page = 3\n")
			&& !text.contains("lastpage"),
		"{text}"
	);
	assert_eq!(
		SettingsFile::parse(&text).unwrap(),
		file,
		"what is written reads back as the same"
	);
}

#[test]
fn a_file_that_is_not_valid_says_which_line() {
	assert!(
		SettingsFile::parse("language = \n")
			.unwrap_err()
			.contains("line 1")
	);
	assert!(
		SettingsFile::parse("version = \"one\"\n")
			.unwrap_err()
			.contains("version")
	);
	assert!(SettingsFile::parse("last_page = -1\n").is_err());
}

#[test]
fn a_value_of_the_wrong_type_in_a_file_is_kept_aside_and_not_used() {
	let file = SettingsFile::parse("version = 1\nlast_page = \"three\"\n").unwrap();
	assert!(!file.known.contains_key(&Key::LastPage));
	assert_eq!(file.unknown.len(), 1);
}

fn layers(user: Box<dyn Backend>) -> Settings {
	let remix = MemoryBackend::from_text(
		"version = 1\nlanguage = \"fr-CA\"\nautostart_machine = true\nlast_page = 2\n",
	);
	let mut machine = RegistryBackend::machine(FakeRegistry::new());
	machine
		.write(Key::AutostartMachine, Some(Value::Flag(false)))
		.unwrap();
	Settings::new(user)
		.with_machine_layer(Box::new(remix))
		.with_machine_layer(Box::new(machine))
}

#[test]
fn a_persons_value_beats_a_machine_default_which_beats_the_built_in_one() {
	let mut settings = layers(Box::new(MemoryBackend::new()));
	assert_eq!(
		settings.text(Key::Language),
		"fr-CA",
		"the remix's default shows when the person has chosen nothing"
	);
	assert_eq!(settings.number(Key::LastPage), 2);
	assert!(
		!settings.flag(Key::ShowAtStartup),
		"no layer has it: the built-in default"
	);
	settings
		.set(Key::Language, Value::Text("en".into()))
		.unwrap();
	assert_eq!(
		settings.text(Key::Language),
		"en",
		"the person's own choice wins"
	);
	settings.reset(Key::Language).unwrap();
	assert_eq!(settings.text(Key::Language), "fr-CA");
}

#[test]
fn a_machine_key_is_policy_and_the_later_machine_layer_wins() {
	let mut settings = layers(Box::new(MemoryBackend::new()));
	assert!(
		!settings.flag(Key::AutostartMachine),
		"the registry layer, added last, says no and the remix's file said yes"
	);
	assert_eq!(
		settings.set(Key::AutostartMachine, Value::Flag(true)),
		Err(Error::MachineOnly)
	);
	assert_eq!(
		settings.reset(Key::AutostartMachine),
		Err(Error::MachineOnly)
	);
	let plain = Settings::new(Box::new(MemoryBackend::new()));
	assert!(plain.flag(Key::AutostartMachine), "on by default");
}

#[test]
fn a_user_backend_cannot_hold_a_machine_key_and_a_read_only_layer_refuses_writes() {
	let mut backend = RegistryBackend::user(FakeRegistry::new(), String::new());
	assert_eq!(
		backend.write(Key::AutostartMachine, Some(Value::Flag(true))),
		Err(Error::ReadOnly)
	);
	let mut remix = MemoryBackend::from_text("language = \"fr\"\n");
	assert_eq!(
		remix.write(Key::Language, Some(Value::Text("en".into()))),
		Err(Error::ReadOnly)
	);
}

#[test]
fn types_are_checked_and_changes_are_announced() {
	let mut settings = Settings::new(Box::new(MemoryBackend::new()));
	let seen: Rc<RefCell<Vec<(Key, Value)>>> = Rc::default();
	let sink = Rc::clone(&seen);
	settings.on_change(Box::new(move |key, value| {
		sink.borrow_mut().push((key, value.clone()))
	}));
	assert_eq!(
		settings.set(Key::LastPage, Value::Text("x".into())),
		Err(Error::Type)
	);
	assert!(
		seen.borrow().is_empty(),
		"a refused change is not announced"
	);
	settings.set(Key::LastPage, Value::Number(3)).unwrap();
	settings.reset(Key::LastPage).unwrap();
	assert_eq!(
		*seen.borrow(),
		vec![
			(Key::LastPage, Value::Number(3)),
			(Key::LastPage, Value::Number(0))
		]
	);
}

#[test]
fn the_registry_backend_keeps_the_names_the_program_has_always_used() {
	let mut backend = RegistryBackend::user(
		FakeRegistry::new(),
		"\"C:\\x\\AGPORCH.EXE\" /startup".into(),
	);
	backend
		.write(Key::Language, Some(Value::Text("fr-CA".into())))
		.unwrap();
	backend
		.write(Key::LastPage, Some(Value::Number(4)))
		.unwrap();
	backend
		.write(Key::ShowAtStartup, Some(Value::Flag(true)))
		.unwrap();
	let registry = backend.registry();
	let app = "Software\\Liminal HQ\\Afterglow Porchlight";
	assert_eq!(
		registry.text(Root::CurrentUser, app, "Language").as_deref(),
		Some("fr-CA")
	);
	assert_eq!(registry.number(Root::CurrentUser, app, "LastPage"), Some(4));
	assert_eq!(
		registry
			.text(
				Root::CurrentUser,
				"Software\\Microsoft\\Windows\\CurrentVersion\\Run",
				"AfterglowPorchlight"
			)
			.as_deref(),
		Some("\"C:\\x\\AGPORCH.EXE\" /startup")
	);
	let mut machine = RegistryBackend::machine(FakeRegistry::new());
	assert_eq!(machine.read(Key::AutostartMachine), None);
	machine
		.write(Key::AutostartMachine, Some(Value::Flag(false)))
		.unwrap();
	assert_eq!(
		machine
			.registry()
			.number(Root::LocalMachine, app, "Autostart"),
		Some(0)
	);
	assert_eq!(
		machine.read(Key::AutostartMachine),
		Some(Value::Flag(false))
	);
	let mut text_zero = FakeRegistry::new();
	text_zero.set_text(Root::LocalMachine, app, "Autostart", "0");
	assert_eq!(
		RegistryBackend::machine(text_zero).read(Key::AutostartMachine),
		Some(Value::Flag(false)),
		"a string that reads as 0 counts"
	);
	let mut one = FakeRegistry::new();
	one.set_number(Root::LocalMachine, app, "Autostart", 1);
	assert_eq!(
		RegistryBackend::machine(one).read(Key::AutostartMachine),
		Some(Value::Flag(true))
	);
}

#[test]
fn the_config_folder_follows_each_operating_systems_convention() {
	let env = |pairs: &'static [(&'static str, &'static str)]| {
		move |name: &str| {
			pairs
				.iter()
				.find(|(key, _)| *key == name)
				.map(|(_, value)| value.to_string())
		}
	};
	let linux = |pairs| config_dir(Os::Linux, &env(pairs));
	assert_eq!(
		linux(&[("XDG_CONFIG_HOME", "/x/cfg"), ("HOME", "/home/p")]),
		Some(PathBuf::from("/x/cfg/porchlight"))
	);
	assert_eq!(
		linux(&[("HOME", "/home/p")]),
		Some(PathBuf::from("/home/p/.config/porchlight"))
	);
	assert_eq!(
		linux(&[("XDG_CONFIG_HOME", "relative"), ("HOME", "/home/p")]),
		Some(PathBuf::from("/home/p/.config/porchlight")),
		"XDG says a relative path is ignored"
	);
	assert_eq!(linux(&[]), None);
	assert_eq!(
		config_dir(Os::MacOs, &env(&[("HOME", "/Users/p")])),
		Some(PathBuf::from(
			"/Users/p/Library/Application Support/Liminal HQ/Afterglow Porchlight"
		))
	);
	if cfg!(windows) {
		assert_eq!(
			config_dir(
				Os::Windows,
				&env(&[("APPDATA", "C:\\Users\\p\\AppData\\Roaming")])
			),
			Some(
				PathBuf::from("C:\\Users\\p\\AppData\\Roaming")
					.join("Liminal HQ")
					.join("Afterglow Porchlight")
			)
		);
	} else {
		assert_eq!(config_dir(Os::Windows, &env(&[])), None);
	}
}

/// A file system in memory that can be made read-only, for the store and the routed backend.
#[derive(Clone, Default)]
struct FakeFiles {
	files: Rc<RefCell<std::collections::BTreeMap<String, String>>>,
	read_only: bool,
}

impl porchlight_settings::TextFiles for FakeFiles {
	fn read(&self, path: &str) -> Result<Option<String>, String> {
		Ok(self.files.borrow().get(path).cloned())
	}

	fn write_atomic(&mut self, path: &str, text: &str) -> Result<(), String> {
		if self.read_only {
			return Err("read-only".into());
		}
		let mut files = self.files.borrow_mut();
		if let Some(old) = files.get(path).cloned() {
			files.insert(format!("{path}.previous"), old);
		}
		files.insert(path.into(), text.into());
		Ok(())
	}
}

#[test]
fn the_store_backend_keeps_the_contract_over_any_file_system() {
	let files = FakeFiles::default();
	contract(Box::new(
		porchlight_settings::StoreBackend::open(files.clone(), "s.toml").unwrap(),
	));
	assert!(files.files.borrow().contains_key("s.toml.previous"));
}

#[test]
fn the_routed_backend_falls_back_to_the_registry_when_the_file_cannot_be_written() {
	let registry_for = || RegistryBackend::user(FakeRegistry::new(), "cmd".into());
	let files = FakeFiles {
		read_only: true,
		..FakeFiles::default()
	};
	let mut routed = porchlight_settings::RoutedBackend::new(
		Box::new(registry_for()),
		Box::new(porchlight_settings::StoreBackend::open(files.clone(), "s.toml").unwrap()),
		Box::new(registry_for()),
	);
	routed
		.write(Key::Language, Some(Value::Text("fr".into())))
		.unwrap();
	assert_eq!(
		routed.read(Key::Language),
		Some(Value::Text("fr".into())),
		"kept in the registry for the session"
	);
	assert!(
		files.files.borrow().is_empty(),
		"nothing reached the read-only file system"
	);
}

#[test]
fn a_value_in_the_old_registry_place_is_read_and_moves_to_the_file_on_the_next_write() {
	let mut old = RegistryBackend::user(FakeRegistry::new(), "cmd".into());
	old.write(Key::Language, Some(Value::Text("fr".into())))
		.unwrap();
	old.write(Key::LastPage, Some(Value::Number(3))).unwrap();
	let files = FakeFiles::default();
	let mut routed = porchlight_settings::RoutedBackend::new(
		Box::new(RegistryBackend::user(FakeRegistry::new(), "cmd".into())),
		Box::new(porchlight_settings::StoreBackend::open(files.clone(), "s.toml").unwrap()),
		Box::new(old),
	);
	assert_eq!(routed.read(Key::Language), Some(Value::Text("fr".into())));
	assert_eq!(routed.read(Key::LastPage), Some(Value::Number(3)));
	routed.write(Key::LastPage, Some(Value::Number(5))).unwrap();
	assert!(files.files.borrow()["s.toml"].contains("last_page = 5"));
	assert_eq!(
		routed.read(Key::LastPage),
		Some(Value::Number(5)),
		"the file wins over the old registry value"
	);
	routed
		.write(Key::ShowAtStartup, Some(Value::Flag(true)))
		.unwrap();
	assert!(
		!files.files.borrow()["s.toml"].contains("show_at_startup"),
		"the autostart is the Run value, never the file"
	);
}
