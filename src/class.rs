use std::collections::HashMap;
use crate::chunks::Value;
use ustr::{Ustr, UstrMap};

#[derive(Debug, Clone)]
pub struct Class {
    name : Ustr
}

impl Class {
    pub fn new(name : Ustr) -> Self {
        Self {
            name
        }
    }

    pub fn get_name(&self) -> Ustr {
        self.name
    }
}

#[derive(Debug, Clone)]
pub struct ClassInstance {
    class : Class,
    field : UstrMap<Value>
}

impl ClassInstance {
    pub fn new(class : &Class) -> Self {
        Self {
            class : class.clone(),
            field : UstrMap::default()
        }
    }

    pub fn get_name(&self) -> Ustr {
        self.class.get_name()
    }

    pub fn get_property(&self, name : Ustr) -> Option<&Value> {
        self.field.get(&name)
    }

    pub fn set_property(&mut self, key : Ustr, val : &Value) {
        if let Value::Nil = val {
            self.field.remove(&key);
        } else {
            self.field.insert(key, val.clone());
        }
    }
}
