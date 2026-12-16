//! A small WebAssembly interpreter, so that the tests can run the very bytes inside the page without
//! a browser. It knows the instructions the page needs and panics at all others: there are no
//! floating-point numbers, no imports and no threads.

use std::collections::HashMap;
use std::rc::Rc;

const PAGE_SIZE: usize = 65536;

/// A loaded module with its memory.
pub struct Instance {
    types: Vec<Signature>,
    functions: Vec<Rc<Function>>,
    globals: Vec<u64>,
    table: Vec<Option<usize>>,
    /// The exported functions.
    exports: HashMap<String, usize>,
    other_exports: Vec<String>,
    pub memory: Vec<u8>,
    stack: Vec<u64>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Signature {
    parameters: usize,
    results: usize,
}

struct Function {
    kind: usize,
    locals: usize,
    code: Vec<Op>,
}

enum Op {
    Unreachable,
    Nop,
    Block {
        end: usize,
        signature: Signature,
    },
    Loop {
        signature: Signature,
    },
    If {
        otherwise: Option<usize>,
        end: usize,
        signature: Signature,
    },
    Else {
        end: usize,
    },
    End,
    Branch(usize),
    BranchIf(usize),
    BranchTable(Vec<usize>),
    Return,
    Call(usize),
    CallIndirect(usize),
    Drop,
    Select,
    LocalGet(usize),
    LocalSet(usize),
    LocalTee(usize),
    GlobalGet(usize),
    GlobalSet(usize),
    /// Reads `bytes` bytes, and extends their sign to `signed_to` bits unless that is 0.
    Load {
        offset: usize,
        bytes: usize,
        signed_to: u32,
    },
    Store {
        offset: usize,
        bytes: usize,
    },
    MemorySize,
    MemoryGrow,
    MemoryCopy,
    MemoryFill,
    Constant(u64),
    Arithmetic(u8),
}

/// Where a branch to a block goes.
struct Label {
    target: usize,
    height: usize,
    /// How many values a branch takes along.
    carries: usize,
    is_loop: bool,
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Reader<'a> {
        Reader { bytes, at: 0 }
    }

    fn is_done(&self) -> bool {
        self.at >= self.bytes.len()
    }

    fn byte(&mut self) -> u8 {
        self.at += 1;
        self.bytes[self.at - 1]
    }

    fn take(&mut self, count: usize) -> &'a [u8] {
        self.at += count;
        &self.bytes[self.at - count..self.at]
    }

    fn unsigned(&mut self) -> usize {
        let (mut value, mut shift) = (0, 0);
        loop {
            let byte = self.byte();
            value |= u64::from(byte & 0x7F) << shift;
            shift += 7;
            if byte & 0x80 == 0 {
                return value as usize;
            }
        }
    }

    fn signed(&mut self) -> i64 {
        let (mut value, mut shift) = (0, 0);
        loop {
            let byte = self.byte();
            value |= i64::from(byte & 0x7F) << shift;
            shift += 7;
            if byte & 0x80 == 0 {
                let unused = 64_u32.saturating_sub(shift);
                return value << unused >> unused;
            }
        }
    }

    fn name(&mut self) -> String {
        let length = self.unsigned();
        String::from_utf8(self.take(length).to_vec()).unwrap()
    }

    /// The constant that a global, or the place of some data, starts with.
    fn constant(&mut self) -> u64 {
        let value = match self.byte() {
            0x41 => u64::from(self.signed() as u32),
            0x42 => self.signed() as u64,
            other => panic!("constant expression {other:#x}"),
        };
        assert_eq!(self.byte(), 0x0B);
        value
    }
}

impl Instance {
    pub fn load(bytes: &[u8]) -> Instance {
        assert_eq!(&bytes[..8], b"\0asm\x01\0\0\0");
        let mut instance = Instance {
            types: Vec::new(),
            functions: Vec::new(),
            globals: Vec::new(),
            table: Vec::new(),
            exports: HashMap::new(),
            other_exports: Vec::new(),
            memory: Vec::new(),
            stack: Vec::new(),
        };
        let mut kinds = Vec::new();
        let mut module = Reader::new(&bytes[8..]);
        while !module.is_done() {
            let section = module.byte();
            let length = module.unsigned();
            let mut reader = Reader::new(module.take(length));
            // Custom sections (0) and the number of data segments (12) can be skipped.
            if section == 0 || section == 12 {
                continue;
            }
            for _ in 0..reader.unsigned() {
                match section {
                    1 => instance.read_type(&mut reader),
                    3 => kinds.push(reader.unsigned()),
                    4 => {
                        assert_eq!((reader.byte(), reader.byte() & !1), (0x70, 0));
                        instance.table = vec![None; reader.unsigned()];
                        // A largest size may follow; the table never grows here.
                        break;
                    }
                    5 => {
                        reader.byte();
                        instance.memory = vec![0; reader.unsigned() * PAGE_SIZE];
                        break;
                    }
                    6 => {
                        reader.take(2);
                        let value = reader.constant();
                        instance.globals.push(value);
                    }
                    7 => {
                        let (name, what) = (reader.name(), reader.byte());
                        let index = reader.unsigned();
                        match what {
                            0 => drop(instance.exports.insert(name, index)),
                            _ => instance.other_exports.push(name),
                        }
                    }
                    9 => instance.read_table_part(&mut reader),
                    10 => {
                        let length = reader.unsigned();
                        let body = reader.take(length);
                        let kind = kinds[instance.functions.len()];
                        let function = instance.read_function(kind, &mut Reader::new(body));
                        instance.functions.push(Rc::new(function));
                    }
                    11 => instance.read_data(&mut reader),
                    // Number 2 is the imports: the page must not need anything from outside.
                    other => panic!("section {other}"),
                }
            }
        }
        instance
    }

    fn read_type(&mut self, reader: &mut Reader) {
        assert_eq!(reader.byte(), 0x60);
        let mut count = || {
            let count = reader.unsigned();
            reader.take(count);
            count
        };
        self.types.push(Signature { parameters: count(), results: count() });
    }

    fn read_table_part(&mut self, reader: &mut Reader) {
        assert_eq!(reader.unsigned(), 0, "kind of table part");
        let start = reader.constant() as usize;
        for index in 0..reader.unsigned() {
            self.table[start + index] = Some(reader.unsigned());
        }
    }

    fn read_data(&mut self, reader: &mut Reader) {
        assert_eq!(reader.unsigned(), 0, "kind of data");
        let start = reader.constant() as usize;
        let length = reader.unsigned();
        self.memory[start..start + length].copy_from_slice(reader.take(length));
    }

    fn read_function(&self, kind: usize, reader: &mut Reader) -> Function {
        let mut locals = 0;
        for _ in 0..reader.unsigned() {
            locals += reader.unsigned();
            reader.byte();
        }
        let mut code = Vec::new();
        let mut open = Vec::new();
        while !reader.is_done() {
            let op = self.read_op(reader);
            let here = code.len();
            match op {
                Op::Block { .. } | Op::Loop { .. } | Op::If { .. } => open.push((here, None)),
                Op::Else { .. } => open.last_mut().unwrap().1 = Some(here),
                Op::End => {
                    // The last end closes the function itself.
                    if let Some((start, middle)) = open.pop() {
                        close(&mut code, start, middle, here);
                    }
                }
                _ => {}
            }
            code.push(op);
        }
        Function { kind, locals, code }
    }

    fn read_op(&self, reader: &mut Reader) -> Op {
        let code = reader.byte();
        let mut load = |bytes, signed_to| {
            reader.unsigned();
            Op::Load { offset: reader.unsigned(), bytes, signed_to }
        };
        match code {
            0x28 | 0x35 => return load(4, 0),
            0x29 => return load(8, 0),
            0x2C => return load(1, 32),
            0x2D | 0x31 => return load(1, 0),
            0x2E => return load(2, 32),
            0x2F | 0x33 => return load(2, 0),
            0x30 => return load(1, 64),
            0x32 => return load(2, 64),
            0x34 => return load(4, 64),
            _ => {}
        }
        let mut store = |bytes| {
            reader.unsigned();
            Op::Store { offset: reader.unsigned(), bytes }
        };
        match code {
            0x36 | 0x3E => return store(4),
            0x37 => return store(8),
            0x3A | 0x3C => return store(1),
            0x3B | 0x3D => return store(2),
            _ => {}
        }
        match code {
            0x00 => Op::Unreachable,
            0x01 => Op::Nop,
            0x02 => Op::Block { end: 0, signature: self.read_block_type(reader) },
            0x03 => Op::Loop { signature: self.read_block_type(reader) },
            0x04 => Op::If { otherwise: None, end: 0, signature: self.read_block_type(reader) },
            0x05 => Op::Else { end: 0 },
            0x0B => Op::End,
            0x0C => Op::Branch(reader.unsigned()),
            0x0D => Op::BranchIf(reader.unsigned()),
            // The default comes after the numbered targets.
            0x0E => Op::BranchTable((0..=reader.unsigned()).map(|_| reader.unsigned()).collect()),
            0x0F => Op::Return,
            0x10 => Op::Call(reader.unsigned()),
            0x11 => {
                let kind = reader.unsigned();
                reader.unsigned();
                Op::CallIndirect(kind)
            }
            0x1A => Op::Drop,
            0x1B => Op::Select,
            0x1C => {
                let count = reader.unsigned();
                reader.take(count);
                Op::Select
            }
            0x20 => Op::LocalGet(reader.unsigned()),
            0x21 => Op::LocalSet(reader.unsigned()),
            0x22 => Op::LocalTee(reader.unsigned()),
            0x23 => Op::GlobalGet(reader.unsigned()),
            0x24 => Op::GlobalSet(reader.unsigned()),
            0x3F => {
                reader.byte();
                Op::MemorySize
            }
            0x40 => {
                reader.byte();
                Op::MemoryGrow
            }
            0x41 => Op::Constant(u64::from(reader.signed() as u32)),
            0x42 => Op::Constant(reader.signed() as u64),
            0x45..=0x5A | 0x67..=0x8A | 0xA7 | 0xAC | 0xAD | 0xC0..=0xC4 => Op::Arithmetic(code),
            0xFC => match reader.unsigned() {
                10 => {
                    reader.take(2);
                    Op::MemoryCopy
                }
                11 => {
                    reader.take(1);
                    Op::MemoryFill
                }
                other => panic!("instruction 0xfc {other}"),
            },
            other => panic!("instruction {other:#x}"),
        }
    }

    fn read_block_type(&self, reader: &mut Reader) -> Signature {
        match reader.signed() {
            -64 => Signature::default(),
            kind if kind < 0 => Signature { parameters: 0, results: 1 },
            kind => self.types[kind as usize],
        }
    }

    pub fn has_export(&self, name: &str) -> bool {
        self.exports.contains_key(name) || self.other_exports.iter().any(|other| other == name)
    }

    /// Calls an exported function. Results come back as 64 bits, whatever their type.
    pub fn call(&mut self, name: &str, arguments: &[u64]) -> Option<u64> {
        let function = *self.exports.get(name).unwrap_or_else(|| panic!("no function {name}"));
        self.stack.extend(arguments);
        self.run(function);
        let result = self.stack.pop();
        assert!(self.stack.is_empty());
        result
    }

    fn pop(&mut self) -> u64 {
        self.stack.pop().unwrap()
    }

    fn pop_address(&mut self) -> usize {
        self.pop() as u32 as usize
    }

    fn run(&mut self, index: usize) {
        let function = Rc::clone(&self.functions[index]);
        let signature = self.types[function.kind];
        let base = self.stack.len() - signature.parameters;
        let mut locals = self.stack.split_off(base);
        locals.resize(signature.parameters + function.locals, 0);
        let mut labels: Vec<Label> = Vec::new();
        let mut next = 0;

        while let Some(op) = function.code.get(next) {
            next += 1;
            let mut branch_to = None;
            match op {
                Op::Unreachable => panic!("the simulation gave up"),
                Op::Nop => {}
                Op::Block { end, signature } => labels.push(Label {
                    target: end + 1,
                    height: self.stack.len() - signature.parameters,
                    carries: signature.results,
                    is_loop: false,
                }),
                Op::Loop { signature } => labels.push(Label {
                    target: next,
                    height: self.stack.len() - signature.parameters,
                    carries: signature.parameters,
                    is_loop: true,
                }),
                Op::If { otherwise, end, signature } => {
                    let holds = self.pop() as u32 != 0;
                    if holds || otherwise.is_some() {
                        labels.push(Label {
                            target: end + 1,
                            height: self.stack.len() - signature.parameters,
                            carries: signature.results,
                            is_loop: false,
                        });
                    }
                    if !holds {
                        next = otherwise.unwrap_or(*end) + 1;
                    }
                }
                Op::Else { end } => next = *end,
                Op::End => drop(labels.pop()),
                Op::Branch(depth) => branch_to = Some(*depth),
                Op::BranchIf(depth) => {
                    if self.pop() as u32 != 0 {
                        branch_to = Some(*depth);
                    }
                }
                Op::BranchTable(depths) => {
                    let choice = self.pop_address().min(depths.len() - 1);
                    branch_to = Some(depths[choice]);
                }
                Op::Return => branch_to = Some(labels.len()),
                Op::Call(index) => self.run(*index),
                Op::CallIndirect(kind) => {
                    let index = self.pop_address();
                    let index = self.table[index].expect("a function in the table");
                    assert!(self.types[self.functions[index].kind] == self.types[*kind]);
                    self.run(index);
                }
                Op::Drop => drop(self.pop()),
                Op::Select => {
                    let (choice, second) = (self.pop(), self.pop());
                    if choice as u32 == 0 {
                        *self.stack.last_mut().unwrap() = second;
                    }
                }
                Op::LocalGet(local) => self.stack.push(locals[*local]),
                Op::LocalSet(local) => locals[*local] = self.pop(),
                Op::LocalTee(local) => locals[*local] = *self.stack.last().unwrap(),
                Op::GlobalGet(global) => self.stack.push(self.globals[*global]),
                Op::GlobalSet(global) => self.globals[*global] = self.pop(),
                Op::Load { offset, bytes, signed_to } => {
                    let start = self.pop_address() + offset;
                    let mut value = [0; 8];
                    value[..*bytes].copy_from_slice(&self.memory[start..start + bytes]);
                    let value = u64::from_le_bytes(value);
                    self.stack.push(match signed_to {
                        0 => value,
                        _ => extend_sign(value, 8 * *bytes as u32, *signed_to),
                    });
                }
                Op::Store { offset, bytes } => {
                    let value = self.pop().to_le_bytes();
                    let start = self.pop_address() + offset;
                    self.memory[start..start + bytes].copy_from_slice(&value[..*bytes]);
                }
                Op::MemorySize => self.stack.push((self.memory.len() / PAGE_SIZE) as u64),
                Op::MemoryGrow => {
                    let before = self.memory.len();
                    let more = self.pop_address() * PAGE_SIZE;
                    self.memory.resize(before + more, 0);
                    self.stack.push((before / PAGE_SIZE) as u64);
                }
                Op::MemoryCopy => {
                    let (count, from) = (self.pop_address(), self.pop_address());
                    let to = self.pop_address();
                    self.memory.copy_within(from..from + count, to);
                }
                Op::MemoryFill => {
                    let (count, value) = (self.pop_address(), self.pop() as u8);
                    let start = self.pop_address();
                    self.memory[start..start + count].fill(value);
                }
                Op::Constant(value) => self.stack.push(*value),
                Op::Arithmetic(code) => self.calculate(*code),
            }
            if let Some(depth) = branch_to {
                // One more than there are blocks means the function itself.
                if depth == labels.len() {
                    break;
                }
                let index = labels.len() - 1 - depth;
                let Label { target, height, carries, is_loop } = labels[index];
                self.keep_top(height, carries);
                labels.truncate(index + usize::from(is_loop));
                next = target;
            }
        }
        self.keep_top(base, signature.results);
    }

    /// Takes everything above `height` off the stack, except the top `count` values.
    fn keep_top(&mut self, height: usize, count: usize) {
        let first_kept = self.stack.len() - count;
        self.stack.drain(height..first_kept);
    }

    fn calculate(&mut self, code: u8) {
        let is_unary = matches!(code, 0x45 | 0x50 | 0x67..=0x69 | 0x79..=0x7B | 0xA7..);
        let b = self.pop();
        let result = if is_unary {
            unary(code, b)
        } else {
            let a = self.pop();
            match code {
                0x46..=0x4F | 0x6A..=0x78 => binary_32(code, a as u32, b as u32),
                _ => binary_64(code, a, b),
            }
        };
        self.stack.push(result);
    }
}

/// Tells the instructions that begin and divide a block where its other parts are.
fn close(code: &mut [Op], start: usize, middle: Option<usize>, here: usize) {
    if let Some(middle) = middle {
        code[middle] = Op::Else { end: here };
    }
    match &mut code[start] {
        Op::Block { end, .. } => *end = here,
        Op::If { end, otherwise, .. } => (*end, *otherwise) = (here, middle),
        _ => {}
    }
}

/// Extends the sign of a number of `from` bits. The result has `to` bits.
fn extend_sign(value: u64, from: u32, to: u32) -> u64 {
    let extended = (value << (64 - from)) as i64 >> (64 - from);
    extended as u64 & (u64::MAX >> (64 - to))
}

fn unary(code: u8, value: u64) -> u64 {
    let short = value as u32;
    match code {
        0x45 => (short == 0).into(),
        0x50 => (value == 0).into(),
        0x67 => short.leading_zeros().into(),
        0x68 => short.trailing_zeros().into(),
        0x69 => short.count_ones().into(),
        0x79 => value.leading_zeros().into(),
        0x7A => value.trailing_zeros().into(),
        0x7B => value.count_ones().into(),
        0xA7 | 0xAD => short.into(),
        0xAC => extend_sign(value, 32, 64),
        0xC0 => extend_sign(value, 8, 32),
        0xC1 => extend_sign(value, 16, 32),
        0xC2 => extend_sign(value, 8, 64),
        0xC3 => extend_sign(value, 16, 64),
        0xC4 => extend_sign(value, 32, 64),
        _ => panic!("instruction {code:#x}"),
    }
}

fn binary_32(code: u8, a: u32, b: u32) -> u64 {
    let (signed_a, signed_b) = (a as i32, b as i32);
    let result = match code {
        0x46 => (a == b).into(),
        0x47 => (a != b).into(),
        0x48 => (signed_a < signed_b).into(),
        0x49 => (a < b).into(),
        0x4A => (signed_a > signed_b).into(),
        0x4B => (a > b).into(),
        0x4C => (signed_a <= signed_b).into(),
        0x4D => (a <= b).into(),
        0x4E => (signed_a >= signed_b).into(),
        0x4F => (a >= b).into(),
        0x6A => a.wrapping_add(b),
        0x6B => a.wrapping_sub(b),
        0x6C => a.wrapping_mul(b),
        0x6D => (signed_a / signed_b) as u32,
        0x6E => a / b,
        0x6F => signed_a.wrapping_rem(signed_b) as u32,
        0x70 => a % b,
        0x71 => a & b,
        0x72 => a | b,
        0x73 => a ^ b,
        0x74 => a.wrapping_shl(b),
        0x75 => signed_a.wrapping_shr(b) as u32,
        0x76 => a.wrapping_shr(b),
        0x77 => a.rotate_left(b % 32),
        0x78 => a.rotate_right(b % 32),
        _ => panic!("instruction {code:#x}"),
    };
    result.into()
}

fn binary_64(code: u8, a: u64, b: u64) -> u64 {
    let (signed_a, signed_b) = (a as i64, b as i64);
    let places = b as u32;
    match code {
        0x51 => (a == b).into(),
        0x52 => (a != b).into(),
        0x53 => (signed_a < signed_b).into(),
        0x54 => (a < b).into(),
        0x55 => (signed_a > signed_b).into(),
        0x56 => (a > b).into(),
        0x57 => (signed_a <= signed_b).into(),
        0x58 => (a <= b).into(),
        0x59 => (signed_a >= signed_b).into(),
        0x5A => (a >= b).into(),
        0x7C => a.wrapping_add(b),
        0x7D => a.wrapping_sub(b),
        0x7E => a.wrapping_mul(b),
        0x7F => (signed_a / signed_b) as u64,
        0x80 => a / b,
        0x81 => signed_a.wrapping_rem(signed_b) as u64,
        0x82 => a % b,
        0x83 => a & b,
        0x84 => a | b,
        0x85 => a ^ b,
        0x86 => a.wrapping_shl(places),
        0x87 => signed_a.wrapping_shr(places) as u64,
        0x88 => a.wrapping_shr(places),
        0x89 => a.rotate_left(places % 64),
        0x8A => a.rotate_right(places % 64),
        _ => panic!("instruction {code:#x}"),
    }
}
