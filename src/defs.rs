use std::{fs::File, io::{BufReader, BufWriter}};

use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Store {
  pub key: String,
  pub value: String
}

#[derive(Serialize, Deserialize, Clone)]
pub struct KvFile {
  pub total_count: u16,
  pub store: Vec<Store>
}

impl Default for Store {
  fn default() -> Self {
      Store::new(&"".into(), &"".into())
  }
}

impl Store {
  pub fn new(key: &String, value: &String) -> Self {
    Store {key: key.clone(), value: value.clone()}
  }
  pub fn get(key: &String, kvfile: Option<&KvFile>) -> Self {
    if let Some(file) = kvfile {
      if let Some(store) = file.store.iter().find(|s| s.key == *key) {
        store.clone()
      } else {
        Store::default()
      }
    } else {
      Store::default()
    }
  }
  pub fn delete(key: &String, kvfile: Option<&mut KvFile>) -> () {
    if let Some(file) = kvfile {
      file.store.retain(|s| s.key != *key);
    }
  }
  pub fn update(key: &String, value: &String, kvfile: Option<&mut KvFile>) -> () {
    if let Some(file) = kvfile {
      if let Some(store) = file.store.iter_mut().find(|s| s.key == *key) {
        store.value = value.clone();
      }
    }
  }
}

impl KvFile {
  pub fn load() -> Self {
    let file = File::open("data.json").expect("Failed to load data.json");
    let reader = BufReader::new(file);
    serde_json::from_reader(reader).expect("Failed to deserialize data.json")
  }
  pub fn save(&mut self) {
    self.total_count = self.store.len() as u16;
    let data_file = File::create("data.json").expect("Failed to create data.json");
    let writer = BufWriter::new(data_file);
    serde_json::to_writer_pretty(writer, &self).expect("Failed to serialize to json")
  }
  pub fn add_store(&mut self, store: &Store) -> () {
    self.store.push(store.clone());
  }
}