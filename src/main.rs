use clap::Parser;

use crate::{cmd::{App, Commands},defs::{KvFile, Store}};

mod cmd;
mod defs;

fn main() {
	let app = App::parse();

	let mut kvfile = KvFile::load();

	if let Some(n) = &app.n {
		let total_count = &kvfile.total_count;
		println!("All key-value stores ({}/{})", if total_count >= n {&n} else {total_count}, total_count);
		kvfile.store.iter().take(*n as usize).for_each(|s| println!("{}: {}", s.key, s.value));
		println!("---End---");
	}

	if let Some(command) = &app.command {
		match command {
			Commands::Add { key, value } => {
				kvfile.add_store(&Store::new(key, value));
				println!("Successfully added store: '{}: {}'", &key, &value);
			},
			Commands::View { key } => {
				let store = Store::get(key, Some(&kvfile));
				if store == Store::default() {
					println!("Couldn't find key '{}'", &key);
				} else {
					println!("Value of {} = {}", &key, &store.value);
				}
			},
			Commands::Update { key, value } => {
				let store = Store::get(key, Some(&kvfile));
				if store == Store::default() {
					println!("Couldn't find key '{}'", &key);
				} else {
					Store::update(key, value, Some(&mut kvfile));
					println!("Updated value at key '{}' to '{}'", &key, &value);
				}
			},
			Commands::Delete { key } => {
				let store = Store::get(key, Some(&kvfile));
				if store == Store::default() {
					println!("Couldn't find key '{}'", &key);
				} else {
					Store::delete(key, Some(&mut kvfile));
					println!("Deleted key '{}'", &key);
				}
			}
		}
	}
	kvfile.save();
}