use std::collections::HashMap;
use std::rc::Rc;
use std::cell::RefCell;
use crate::{chunks::Value, object::ClosureObj};
use ustr::{Ustr, UstrMap};

#[derive(Debug, Clone)]
pub struct Class {
    name : Ustr,
    methods : UstrMap<Value>
}

impl Class {
    pub fn new(name : Ustr) -> Self {
        Self {
            name,
            methods : UstrMap::default()
        }
    }

    pub fn get_name(&self) -> Ustr {
        self.name
    }

    pub fn insert_method(&mut self, name : &Ustr, value : &Value) {
        self.methods.insert(name.clone(), value.clone());
    }

    pub fn get_method(&self, name : &Ustr) -> Option<&Value> {
        self.methods.get(name)
    }

    pub fn get_methods(&self) -> &UstrMap<Value> {
        &self.methods
    }
}

#[derive(Debug, Clone)]
pub struct ClassInstance {
    class : Rc<RefCell<Class>>,
    field : UstrMap<Value>
}

impl ClassInstance {
    pub fn new(class : &Rc<RefCell<Class>>) -> Self {
        Self {
            class : Rc::clone(class),
            field : UstrMap::default()
        }
    }

    pub fn get_name(&self) -> Ustr {
        self.class.borrow().get_name()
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

    pub fn get_class(&self) -> &Rc<RefCell<Class>> {
        &self.class
    }
}

#[derive(Debug)]
pub struct BoundMethod {
    method : Rc<ClosureObj>,
    receiver : Value
}

impl BoundMethod {
    pub fn new(method : &Rc<ClosureObj>, receiver : &Value) -> Self {
        Self {
            method : Rc::clone(&method),
            receiver : receiver.clone()
        }
    }

    pub fn get_method(&self) -> &Rc<ClosureObj> {
        &self.method
    }

    pub fn get_receiver(&self) -> Value {
        self.receiver.clone()
    }
}
