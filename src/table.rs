use crate::{chunks::Value};
use std::mem;

const RESIZE_FACTOR : usize = 2;

#[derive(Debug, Clone)]
struct Entry {
    pub key : Option<String>,
    pub value : Value
}

impl Default for Entry {
    fn default() -> Self {
        Self {
            key : None,
            value : Value::Nil
        }
    }
}

pub struct Table {
    entries : Vec<Entry>
}

impl Table {
    pub fn new() -> Self {
        Self {
            entries : Vec::new()
        }
    }

    fn grow(&mut self, new_size : usize) {
        let new_entries : Vec<Entry> = vec![Entry::default(); new_size];

        let old = mem::replace(&mut self.entries, new_entries);

        for entry in old {
            if let Some(key) = entry.key {
                self.insert(&key, &entry.value);
            }
        }
    }

    pub fn get(&self, key : &str) -> Value {
        if self.entries.len() == 0 {
            return Value::Nil
        }

        let mut index = hash_string(key) as usize % self.entries.capacity();

        loop {
            let entry_or_none = self.entries.get(index);

            if let Some(entry) = entry_or_none && let Some(entry_key) = &entry.key && entry_key == key {
                return entry.value.clone()
            } else if let Some(entry) = entry_or_none && let Some(_entry_key) = &entry.key {
                index = (index + 1) % self.entries.capacity();
            } else {
                return Value::Nil
            }
        }
    }

    pub fn delete(&mut self, key : &str) {

    }

    pub fn insert(&mut self, key : &str, value : &Value) {
        let mut index = hash_string(key) as usize % self.entries.capacity();

        loop {
            let entry_or_none = self.entries.get_mut(index);

            if let Some(entry) = entry_or_none {
                if let Some(entry_key) = &entry.key && entry_key == key {
                    entry.value = value.clone();
                    return
                } else if let None = &entry.key {
                    entry.key = Some(key.to_string());
                    entry.value = value.clone();
                    return
                }
            } else {
                self.grow(index*RESIZE_FACTOR);
            }

            index = (index + 1) % self.entries.capacity();
        }
    }
}

fn hash_string(key : &str) -> u32 {
    let mut hash : u32 = 216613626;
    let chars = key.chars();

    for char in chars {
        hash ^= char as u32;
        hash *= 16777619;
    }

    hash
}
