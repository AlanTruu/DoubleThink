use crate::{object::NativeFn};
use crate::chunks::Value;
use std::time::{SystemTime, UNIX_EPOCH};

// #[derive(Debug)]
// pub struct Clock;
//
// impl NativeFn for Clock {
//     fn call(&self, _base_ptr : *mut Value) -> Value {
//         let sys_time = SystemTime::now().duration_since(UNIX_EPOCH);
//         match sys_time {
//             Ok(n) => Value::Number(n.as_secs_f64()),
//             Err(_) => Value::Nil
//         }
//     }
//
//     fn get_arity(&self) -> u8 {
//         0
//     }
// }

#[derive(Debug)]
pub enum Native {
    Time,
    Type
}

impl Native {
    pub fn call(&self, base_ptr : *mut Value) -> Value {
        match self {
            Native::Time => {
                let sys_time = SystemTime::now().duration_since(UNIX_EPOCH);
                match sys_time {
                    Ok(n) => Value::Number(n.as_secs_f64()),
                    Err(_) => Value::Nil
                }
            }
            Native::Type => {
                unsafe {
                    let v = &*base_ptr.add(1);

                    match v {
                        Value::Number(_) => Value::String("Number".into()),
                        Value::Bool(true) | Value::Bool(false) => Value::String("Bool".into()),
                        Value::Nil => Value::String("nil".into()),
                        Value::String(_) => Value::String("String".into()),
                        Value::Identifier(_) => Value::String("Identifier".into()),
                        Value::Function(_) => Value::String("Function".into()),
                        Value::NativeFunction(_) => Value::String("Native function".into()),
                        Value::Closure(_) => Value::String("Closure".into()),
                        Value::Class(_) => Value::String("Class".into()),
                        Value::CInstance(_) => Value::String("Ministry Instance".into()),
                        Value::Bound(bound) => Value::String("method".into())
                    }
                }
            }
        }
    }

    pub fn get_arity(&self) -> u8 {
        match self {
            Native::Time => {
                0
            },
            Native::Type => {
                1
            }
        }
    }
}
