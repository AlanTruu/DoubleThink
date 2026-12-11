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
    Time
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
        }
    }

    pub fn get_arity(&self) -> u8 {
        match self {
            Native::Time => {
                0
            }
        }
    }
}