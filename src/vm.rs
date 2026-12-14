use std::cell::RefCell;
use std::ptr::null_mut;
use std::{mem, ptr};
use std::mem::discriminant;
use std::rc::Rc;
use ustr::{Ustr, UstrMap, ustr};
use crate::chunks::{Value};
use crate::class::{BoundMethod, Class, ClassInstance};
use crate::compiler::{Compiler, MAX_UPS};
use crate::debug::disassemble_instruction;
use crate::object::{ClosureObj, NativeFn, ObjFunction};
use crate::vm::InterpretResult::RuntimeError;
use crate::native::Native;

const DEBUG : bool = false;
const FRAMES_MAX : usize = 64;
const STACK_MAX : usize = 256 * FRAMES_MAX;

pub struct VM {
    stack : Vec<Value>, /* Stack of values */
    globals : UstrMap<Value>,
    frames : Vec<CallFrame>,
    open_up_vals : *mut ObjUp
}

pub struct CallFrame {
    function : Rc<ClosureObj>,
    ip : *const u8,
    slots : *mut Value
}

#[derive(Debug, Clone)]
pub struct ObjUp {
    val : *mut Value,
    next : *mut ObjUp,
    closed : Option<Box<Value>>
}

impl ObjUp {
    pub fn new_up(slot : *mut Value) -> Self {
        Self {
            val : slot,
            next : null_mut(),
            closed : None
        }
    }

    pub fn get_val(&self) -> *mut Value {
        self.val
    }

    pub fn set_next(&mut self, next : *mut ObjUp) {
        self.next = next;
    }
}

impl CallFrame {
    pub fn new(function : Rc<ClosureObj>, slots : *mut Value) -> Self{
        let ip = function.get_code().as_ptr();
        Self {
            function,
            ip,
            slots
        }
    }
}

impl VM {
    pub fn new() -> Self {
        let mut globals = UstrMap::default();
        globals.insert("clock".into(), Value::NativeFunction(Rc::new(Native::Time)));
        globals.insert("type".into(), Value::NativeFunction(Rc::new(Native::Type)));

        Self {
            stack : Vec::with_capacity(STACK_MAX),
            globals : globals,
            frames : Vec::with_capacity(FRAMES_MAX),
            open_up_vals : null_mut()
        }
    }

    pub fn stack_trace(&self) {
        for frame in self.frames.iter().rev() {
            unsafe {
                let instruction = frame.ip.offset_from(frame.function.get_code().as_ptr());
                eprintln!("[line {}] in {}", instruction, frame.function.get_lines().get(instruction as usize).unwrap())
            }

            if frame.function.get_name() == "" {
                eprintln!("Func: Script")
            } else {
                eprintln!("Func: {}", frame.function.get_name())
            }
        }
    }

    /// Creates an empty chunk and passes it to the compiler,
    /// executes resulting bytecode.
    pub fn interpret(&mut self,  source : &str) -> InterpretResult {
        let mut compiler = Compiler::new(source, crate::compiler::FunctionType::Function);

        let func = compiler.compile();

        if let None = func {
            return InterpretResult::CompileError
        }

        // Get main function, set up stack and callframe
        let func_rc = func.unwrap();
        let closure = Rc::new(func_rc.to_closure());
        self.stack.push(Value::Closure(Rc::clone(&closure)));
        self.frames.push(CallFrame::new(closure, self.stack.as_mut_ptr()));

        let result = self.run();

        result
    }

    pub fn run(&mut self) -> InterpretResult {
        let length = self.frames.len();
        let mut frame = self.frames.as_ptr() as *mut CallFrame;

        unsafe {
            frame = frame.add(length - 1);
        }

        loop {
            if DEBUG {
                for val in &self.stack {
                    println!("Stack slot [{}]", val)
                }
            }
            // stack trace
            unsafe {
                if DEBUG {
                    disassemble_instruction((*frame).function.get_chunk(), (*frame).ip.offset_from((*frame).function.get_chunk().get_code().as_ptr()) as usize);
                }
            }

            let (byte_or_none, offset_or_none) = read_byte(frame);

            let index_or_none = unsafe {
                if let Some(offset) = offset_or_none {
                    (*frame).function.get_lines().get(offset)
                } else {
                    None
                }
            };

            // search for line number given byte offset
            let index = match index_or_none {
                Some(idx) => *idx,
                _=> 99
            };

            if let None = byte_or_none {
                break;
            }

            let byte = byte_or_none.unwrap();

            match byte {
                // return
                0x00 => {
                    let result = self.stack.pop().unwrap();
                    let call_frame = self.frames.pop().unwrap();

                    close_up_vals(self, call_frame.slots);

                    if self.frames.is_empty() {
                        self.stack.pop();
                        return InterpretResult::Ok
                    }

                    unsafe {
                        let window_size = self.stack.as_mut_ptr().add(self.stack.len() - 1).offset_from(call_frame.slots);
                        for _ in 0..=window_size {
                            self.stack.pop();
                        }
                    }

                    self.stack.push(result);

                    unsafe {
                        frame = self.frames.as_mut_ptr().add(self.frames.len() - 1);
                    }
                }
                // constant
                0x01 => {
                    let value_or_none = read_constant(frame);

                    if let Some(value) = value_or_none {
                        let clone_value = value.clone();
                        self.stack.push(clone_value);
                    }
                }
                // negate
                0x02 => {
                    let value_or_none = self.stack.pop();

                    if let Some(Value::Number(f)) = value_or_none {
                        self.stack.push(Value::Number(-f));
                    } else {
                        return InterpretResult::RuntimeError("No value to pop", index)
                    }
                }
                // Add
                0x03 => {
                    let (b, a) = (self.stack.pop(), self.stack.pop());

                    if let Some(Value::Number(b)) = b && let Some(Value::Number(a)) = a {
                        self.stack.push(Value::Number(a + b));
                    } else if let Some(Value::String(s_2)) = b && let Some(Value::String(s_1)) = a {
                        let mut new_string = s_1.as_str().to_owned();
                        new_string.push_str(&s_2);
                        self.stack.push(Value::String(Ustr::from(&new_string)));
                    } else if let Some(u1) = b && let Some(u2) = a {
                        eprintln!("Type b {} Type a {}", u1, u2);
                        return InterpretResult::RuntimeError("Cannot add values of differing types", index)
                    }
                    else {
                        return InterpretResult::RuntimeError("No values to add", index)
                    }
                }
                // Sub
                0x04 => {
                    let (b, a) = (self.stack.pop(), self.stack.pop());

                    if let Some(Value::Number(b)) = b && let Some(Value::Number(a)) = a {
                        self.stack.push(Value::Number(a - b));
                    } else if let Some(_) = b && let Some(_) = a {
                        return InterpretResult::RuntimeError("Cannot subtract values", index)
                    }
                    else {
                        return InterpretResult::RuntimeError("No values to subtract", index)
                    }
                }
                // Mult
                0x05 => {
                    let (b, a) = (self.stack.pop(), self.stack.pop());

                    if let Some(Value::Number(b)) = b && let Some(Value::Number(a)) = a {
                        self.stack.push(Value::Number(a * b));
                    } else if let Some(_) = b && let Some(_) = a {
                        return InterpretResult::RuntimeError("Cannot multiply values of differing types", index)
                    }
                    else {
                        return InterpretResult::RuntimeError("No values to multiply", index)
                    }
                }
                // Divide
                0x06 => {
                    let (b, a) = (self.stack.pop(), self.stack.pop());

                    if let Some(Value::Number(b)) = b && let Some(Value::Number(a)) = a {
                        if b == 0.0 {
                            return InterpretResult::RuntimeError("Cannot divide by 0", index)
                        }

                        self.stack.push(Value::Number(a / b));
                    } else if let Some(_) = b && let Some(_) = a {
                        return InterpretResult::RuntimeError("Cannot divide values of differing types", index)
                    }
                    else {
                        return InterpretResult::RuntimeError("No values to divide", index);
                    }
                }
                // Nil
                0x07 => {
                    self.stack.push(Value::Nil);
                }
                // Truth
                0x08 => {
                    self.stack.push(Value::Bool(true));
                }
                // TC
                0x09 => {
                    self.stack.push(Value::Bool(false));
                }
                // Bang
                0x0a => {
                    if let Some(val) = self.stack.pop() {
                        self.stack.push(Value::Bool(!is_truthy(&val)));
                    }
                }
                // equal
                0x0b => {
                    if let Some(val_b) = self.stack.pop() && let Some(val_a) = self.stack.pop() {
                        self.stack.push(Value::Bool(vals_equal(&val_a, &val_b)));
                    } else {
                        return InterpretResult::RuntimeError("No values to compare", index)
                    }
                }
                // Greater
                0x0c => {
                    if let Some(Value::Number(b)) = self.stack.pop() && let Some(Value::Number(a)) = self.stack.pop() {
                        self.stack.push(Value::Bool(a > b));
                    } else {
                        return InterpretResult::RuntimeError("No values to compare", index)
                    }
                }
                // Less
                0x0d => {
                    if let Some(Value::Number(b)) = self.stack.pop() && let Some(Value::Number(a)) = self.stack.pop() {
                        self.stack.push(Value::Bool(a < b));
                    } else {
                        return InterpretResult::RuntimeError("No values to compare", index)
                    }
                }
                // redact
                0x0e => {
                    if let Some(val) = self.stack.pop() {
                        println!("{}", val)
                    } else {
                        println!("");
                    }
                }
                // Pop
                0x0f => {
                    self.stack.pop();
                }
                // Define Global
                0x10 => {
                    let Some(Value::Identifier(key)) = read_constant(frame) else {
                        panic!("Expected identifier in constants")
                    };

                    let val = self.stack.pop().unwrap();
                    self.globals.insert(key, val);
                }
                // Get Global
                0x11 => {
                    let Some(Value::Identifier(key)) = read_constant(frame) else {
                        panic!("Expected identifier in constants")
                    };

                    if let Some(val) = self.globals.get(&key) {
                        self.stack.push(val.clone());
                    } else {
                        return RuntimeError("Undefined variable", index)
                    }
                }
                // Set Global
                0x12 => {
                    let Some(Value::Identifier(i)) = read_constant(frame) else {
                        panic!("Expected identifier in constants")
                    };

                    let key = ustr(&i);
                    let Some(val) = self.stack.pop() else {
                        return InterpretResult::RuntimeError("No value to assign", index)
                    };

                    if let Some(_old_value) = self.globals.get(&key) {
                        self.globals.insert(key, val);
                    } else {
                        return InterpretResult::RuntimeError("Undefined variable", index)
                    }
                }
                // Get Local
                0x13 => {
                    let (byte_or_none, _) = read_byte(frame);

                    let Some(byte) = byte_or_none else {
                        return InterpretResult::RuntimeError("No bytes to read", index)
                    };

                    let Some(_) = self.stack.get(byte as usize) else {
                        return InterpretResult::RuntimeError("No local value to read from stack", index)
                    };

                    unsafe {
                        let val = (*(*frame).slots.add(byte as usize)).clone();
                        self.stack.push(val);
                    }
                }
                // Set Local
                0x14 => {
                    let(byte_or_none, _) = read_byte(frame);

                    let Some(byte) = byte_or_none else {
                        return InterpretResult::RuntimeError("No bytes to read", index)
                    };

                    unsafe {
                        (*(*frame).slots.add(byte as usize)) = self.stack.last().unwrap().clone();
                    }

                }
                // Jump if false
                0x15 => {
                    let Some(short) = read_short(frame) else {
                        return InterpretResult::RuntimeError("Could not read short", index)
                    };

                    if !is_truthy(self.stack.last().unwrap()) {
                        unsafe {
                            (*frame).ip = (*frame).ip.add(short as usize);
                        }
                    }
                }
                // Jump
                0x16 => {
                    let Some(short) = read_short(frame) else {
                        return InterpretResult::RuntimeError("Could not read short", index)
                    };

                    unsafe {
                        (*frame).ip = (*frame).ip.add(short as usize);
                    }
                }
                // loop
                0x17 => {
                    let Some(offset) = read_short(frame) else {
                        return InterpretResult::RuntimeError("Could not read short", index)
                    };

                    unsafe {
                        (*frame).ip = (*frame).ip.sub(offset as usize);
                    }
                }
                // Call
                0x18 => {
                    if self.frames.len() == FRAMES_MAX - 1 {
                        return InterpretResult::RuntimeError("Stack overflow", index)
                    }

                    let(arg_count_or_none, _) = read_byte(frame);
                    let arg_count = arg_count_or_none.unwrap();
                    let func = self.stack.iter().nth_back(arg_count as usize).unwrap().clone();

                    match func {
                        Value::Closure(closure) => {
                            call_value(closure, arg_count, &mut self.stack, &mut self.frames);
                            frame = self.frames.as_mut_ptr();

                            unsafe {
                                frame = frame.add(self.frames.len()-1);
                            }
                        }
                        Value::NativeFunction(native) => {
                            let arity = native.get_arity();

                            if arg_count != arity {
                                eprintln!("Expected {} arguments but got {}", arity, arg_count);
                                return InterpretResult::RuntimeError("Arguments to this function are wrong", index)
                            }

                            let val = call_native(native, arg_count as usize, &mut self.stack);

                            for _ in 0..=arg_count {
                                self.stack.pop();
                            }

                            self.stack.push(val);
                        }
                        Value::Class(class) => {
                            let instance = ClassInstance::new(&class);
                            let length = self.stack.len();
                            self.stack[length - arg_count as usize - 1] = Value::CInstance(Rc::new(RefCell::new(instance)));

                            if let Some(Value::Closure(closure)) = class.borrow().get_method(&ustr("init")) {
                                let new_frame = call(Rc::clone(closure), arg_count, &mut self.stack);
                                self.frames.push(new_frame);

                                frame = self.frames.as_mut_ptr();

                                unsafe {
                                    frame = frame.add(self.frames.len()-1);
                                }
                            } else if arg_count != 0 {
                                return InterpretResult::RuntimeError("Expected 0 arguments", index)
                            }
                        }
                        Value::Bound(bound) => {
                            let new_frame = call(bound.get_method().clone(), arg_count, &mut self.stack);
                            let length = self.stack.len();
                            self.stack[length - arg_count as usize - 1] = bound.get_receiver();

                            self.frames.push(new_frame);

                            frame = self.frames.as_mut_ptr();

                            unsafe {
                                frame = frame.add(self.frames.len()-1);
                            }
                        }
                        _ => todo!()
                    }
                }
                // Closure
                0x19 => {
                    let func = read_constant(frame).unwrap();

                    match func {
                        Value::Closure(closure) => {

                            let up_count = closure.get_up();
                            let closure_val = Value::Closure(Rc::clone(&closure));

                            for i in 0..up_count as usize {
                                let (is_local_or_none, _) = read_byte(frame);
                                let (index_or_none, _) = read_byte(frame);
                                let is_local = is_local_or_none.unwrap();

                                unsafe {
                                    let index = index_or_none.unwrap();

                                    if is_local == 1 {
                                        *(closure.get_ups().add(i)) = capture_up(self, (*frame).slots.add(index as usize + 1));
                                    } else {
                                        *(closure.get_ups().add(i)) = *((*frame).function.get_ups().add(index as usize));
                                    }
                                }
                            }

                            self.stack.push(closure_val);
                        },
                        _ => panic!("Expected function")
                    };
                }
                // Get up
                0x1a => {
                    let (slot_or_none, _) = read_byte(frame);

                    let slot = slot_or_none.unwrap() as usize;

                    unsafe {
                        let location = (**((*frame).function.get_ups().add(slot))).get_val();
                        let clone = (*location).clone();
                        self.stack.push(clone);
                    }
                }
                // Set up
                0x1b => {
                    let (slot_or_none, _) = read_byte(frame);
                    let slot = slot_or_none.unwrap();

                    unsafe {
                        (**(*frame).function.get_ups().add(slot as usize)).val = self.stack.last_mut().unwrap() as *mut Value;
                    }
                    let last = self.stack.last_mut().unwrap() as *mut Value;
                    close_up_vals(self, last);
                }
                // Close up value
                0x1c => {
                    let last = self.stack.last_mut().unwrap() as *mut Value;
                    close_up_vals(self, last);
                    self.stack.pop();
                }
                // Class
                0x1d => {
                    let class_name = read_constant(frame).unwrap();

                    if let Value::Identifier(name) = class_name {
                        self.stack.push(Value::Class(Rc::new(RefCell::new(Class::new(name)))));
                    } else {
                        eprintln!("No class name");
                    }
                }
                // Get Property
                0x1e => {
                    let top = self.stack.last().cloned().unwrap();

                    if let Value::CInstance(instance) = top {
                        let Value::Identifier(id) = read_constant(frame).unwrap() else {
                            panic!("Expected instance identifier")
                        };

                        // check for property
                        let val_or_none = instance.borrow().get_property(&id).cloned();

                        if let Some(val) = val_or_none {
                            self.stack.pop();
                            self.stack.push(val);
                        } else if !bind_method(&mut self.stack, instance.borrow().get_class(), &id) {

                            // if it was not a property or method, return a runtime error
                            return InterpretResult::RuntimeError("Could not bind method", index)
                        }
                    } else {
                        return InterpretResult::RuntimeError("Only class instances have properties", index)
                    }
                }
                // Set Property
                0x1f => {
                    let inst = self.stack.iter().nth_back(1).unwrap();

                    let Value::Identifier(property) = read_constant(frame).unwrap() else {
                        return InterpretResult::RuntimeError("Not an class identifier", index);
                    };

                    if let Value::CInstance(instance) = inst {
                        instance.borrow_mut().set_property(property, self.stack.last().unwrap());
                    } else {
                        return InterpretResult::RuntimeError("Not an instance", index);
                    }

                    let val = self.stack.pop().unwrap();
                    self.stack.pop();
                    self.stack.push(val);
                }
                // Method
                0x20 => {
                    let name = read_constant(frame).unwrap();

                    if let Value::Identifier(id) = name {
                        define_method(&mut self.stack, &id);
                        self.stack.pop();
                    } else {
                        eprintln!("Not a valid method identifier")
                    }
                }
                // Invoke
                0x21 => {
                    let method = read_constant(frame).unwrap();
                    let (arg_count_or_none, _) = read_byte(frame);

                    let Value::Identifier(i) = method else {
                        return InterpretResult::RuntimeError("Not an identifier", index)
                    };

                    let Some(new_frame) = invoke(&i, arg_count_or_none.unwrap(), &mut self.stack) else {
                        return InterpretResult::RuntimeError("Could not invoke", index)
                    };

                    self.frames.push(new_frame);

                    frame = self.frames.as_mut_ptr();
                    unsafe {
                        frame = frame.add(self.frames.len()-1);
                    }
                }
                // Inherit
                0x22 => {
                    let super_class = self.stack[self.stack.len() - 2].clone();
                    let sub_class = self.stack[self.stack.len() - 1].clone();

                    if let Value::Class(super_class) = super_class {
                        let Value::Class(sub_class) = sub_class else {
                            return InterpretResult::RuntimeError("Superclass must inherit from class", index)
                        };

                        let mut sub_borrow = sub_class.borrow_mut();
                        for (name, method) in super_class.borrow().get_methods() {
                            sub_borrow.insert_method(name, method);
                        }
                    }
                    self.stack.pop();
                }
                // Get Super
                0x23 => {
                    let Value::Identifier(name) = read_constant(frame).unwrap() else {
                        return InterpretResult::RuntimeError("Expected property name", index)
                    };

                    let Value::Class(super_class) = self.stack.pop().unwrap() else {
                        return InterpretResult::RuntimeError("Value is not a superclass", index)
                    };

                    if !bind_method(&mut self.stack, &super_class, &name) {
                        return InterpretResult::RuntimeError("Could not bind method to superclass", index)
                    }
                }
                _ => todo!()
            }
        }
        InterpretResult::Ok
    }
}

fn invoke(name : &Ustr, arg_count : u8, stack : &mut [Value]) -> Option<CallFrame> {
    let length = stack.len();


    let receiver = stack[length - arg_count as usize - 1].clone();

    if let Value::CInstance(instance) = receiver {
        let class = instance.borrow().get_class().clone();

        invoke_from_class(&class, name, arg_count, stack)
    } else {
        None
    }
}

fn invoke_from_class(class : &Rc<RefCell<Class>>, name : &Ustr, arg_count : u8, stack : &mut [Value]) -> Option<CallFrame> {
    if let Some(Value::Closure(closure)) = class.borrow().get_method(name) {
        Some(call(Rc::clone(closure), arg_count , stack))
    } else {
        None
    }
}

fn close_up_vals(vm: &mut VM, last : *mut Value) {
    unsafe {
        while !vm.open_up_vals.is_null() && (*vm.open_up_vals).val >= last {
            // println!("Closing up");

            let up_val = vm.open_up_vals;

            let mut closed = Box::from_raw((*up_val).val);
            // println!("Value to be closed: {}", closed);
            (*up_val).val = closed.as_mut();
            (*up_val).closed = Some(closed);

            vm.open_up_vals = (*up_val).next;
            // println!("Checkpoint");
        }
    }
}

fn define_method(stack : &mut [Value], name : &Ustr) {
    let method = stack.last().unwrap();

    let val = stack.iter().nth_back(1).unwrap();

    if let Value::Class(class) = val {
        class.borrow_mut().insert_method(name, method);
    }
}

fn call_native(func : Rc<Native>, arg_count : usize, stack : &mut [Value]) -> Value {
    let length = stack.len();
    let slots = length - arg_count as usize - 1;

    unsafe {
        let base_ptr = stack.as_mut_ptr().add(slots);
        func.call(base_ptr)
    }
}

fn call_value(func : Rc<ClosureObj>, arg_count : u8, stack : &mut [Value], frames : &mut Vec<CallFrame>) {
    if func.get_arity() != arg_count {
        eprintln!("Expected {} arguments but got {}", func.get_arity(), arg_count);
    }

    frames.push(call(func.clone(), arg_count, stack));
}

fn bind_method(stack : &mut Vec<Value>, class : &Rc<RefCell<Class>>, name : &Ustr) -> bool {
    let Some(method) = class.borrow().get_method(name).cloned() else {
        eprintln!("Undefined method ============== {name}");
        return false
    };

    let Value::Closure(closure) = method else {
        eprintln!("Value should be closure");
        return false
    };

    let bound_method = BoundMethod::new(&closure, stack.last().unwrap());

    stack.pop();

    stack.push(Value::Bound(Rc::new(bound_method)));
    return true
}

fn capture_up(vm : &mut VM, local : *mut Value) -> *mut ObjUp {
    let mut previous : *mut ObjUp = null_mut();

    let mut up_val = vm.open_up_vals;

    unsafe {
        while !up_val.is_null() && (*up_val).val > local {
            previous = up_val;
            up_val = (*up_val).next;
        }

        if !up_val.is_null() && (*up_val).val == local {
            println!("Found an upval");
            return up_val
        }
    }

    let created_up = ObjUp::new_up(local);

    let created = Box::into_raw(Box::new(created_up));

    unsafe {
        println!("Creating up value");
        (*created).next = up_val;

        if previous.is_null() {
            vm.open_up_vals = created;
        } else {
            (*previous).next = created;
        }
    }

    created
}

fn call(func : Rc<ClosureObj>, arg_count : u8, stack : &mut [Value]) -> CallFrame {

    let length = stack.len();
    let slots = length - arg_count as usize - 1;

    unsafe {
        let base_pointer = stack.as_mut_ptr().add(slots);
        let new_frame = CallFrame::new(func, base_pointer);
        new_frame
    }
}

/// Returns a byte and its line number
pub fn read_byte(ptr : *mut CallFrame) -> (Option<u8>, Option<usize>) {
    unsafe {
        if ptr.is_null() || (*ptr).ip.is_null(){
            return (None, None)
        }

         let index = (*ptr).ip.offset_from((*ptr).function.get_code().as_ptr()) as usize;

        let byte = *(*ptr).ip;
        (*ptr).ip = (*ptr).ip.add(1);

        (Some(byte), Some(index))
    }
}

pub fn read_short(ptr : *mut CallFrame) -> Option<u16> {
    unsafe {
        if ptr.is_null() || (*ptr).ip.is_null(){
            return None
        }

        (*ptr).ip = (*ptr).ip.add(2);

        let short = u16::from((*((*ptr).ip.sub(2)) as u16) << 8u8 | *((*ptr).ip.sub(1)) as u16);

        Some(short)
    }
}

pub fn read_constant(ptr : *mut CallFrame) -> Option<Value> {
    unsafe {
        let (index_or_none, _offset_or_none) = read_byte(ptr);

        if let Some(index) = index_or_none {
            (*ptr).function.get_constants().get(index as usize).cloned()
        } else {
            None
        }
    }
}

#[derive(Debug)]
pub enum InterpretResult {
    Ok,
    CompileError,
    RuntimeError(&'static str, usize)
}

fn is_truthy(val : &Value) -> bool {
    match val {
        Value::Nil | Value::Bool(false) => false,
        _=> true
    }
}

fn vals_equal(val_a : &Value, val_b : &Value) -> bool {
    if discriminant(val_a) != discriminant(val_b) {
        return false
    }

    match (val_a, val_b) {
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::Nil, _) => true,
        (Value::Number(a), Value::Number(b)) => a == b,
        (Value::String(s_1), Value::String(s_2)) => s_1 == s_2,
        _ => false
    }
}

pub fn report_runtime_err(err : &InterpretResult) {
    if let InterpretResult::RuntimeError(msg, line) = err {
        eprintln!("[line {}] Runtime error : {}", line, msg);
    }
}
