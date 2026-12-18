//! Starts the built page as a browser does, without a browser.
//!
//! No JavaScript runs here, so the calls are taken from the page's own script: those that `load` makes,
//! in its order, following the script's own functions into their bodies, then those of every animation
//! frame (`showFrame`). Functions handed over to be called later (keys, clicks, timers) are left out, as
//! nothing calls them while the page starts. Arguments are what the page has before anybody touches it:
//! numbers written in the script, and the first values of its own inputs and lists. The page keeps nothing
//! in the browser's storage, so an empty one changes nothing.

use super::{decode_base64, Instance, BEFORE_SIMULATION, PAGE};
use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// A call that the script makes of the simulation, with its arguments as written.
#[derive(Clone, Debug)]
pub struct Call {
    pub name: String,
    pub arguments: Vec<String>,
}

pub struct Script {
    /// The bodies of its functions, by name.
    functions: BTreeMap<String, String>,
}

impl Script {
    pub fn of_page(page: &str) -> Script {
        let script =
            page.split_once("\"use strict\"").unwrap().1.split_once("</script>").unwrap().0;
        let is_code =
            |line: &&str| !["//", "/*", "*"].iter().any(|mark| line.trim_start().starts_with(mark));
        let code: String = script.lines().filter(is_code).map(|line| format!("{line}\n")).collect();
        Script { functions: functions_in(&code) }
    }

    /// The simulation's functions that `function` calls, directly or through the script's own, in order.
    pub fn calls_of(&self, function: &str) -> Vec<Call> {
        let body = self.functions.get(function).unwrap_or_else(|| panic!("no function {function}"));
        let mut calls = Vec::new();
        self.collect(&without_callbacks(body), &mut vec![function.to_string()], &mut calls);
        calls
    }

    /// Arguments are worked out before the call that they are for, as JavaScript does.
    fn collect(&self, code: &str, inside: &mut Vec<String>, calls: &mut Vec<Call>) {
        let bytes = code.as_bytes();
        let mut at = 0;
        while at < bytes.len() {
            if !is_name_start(bytes[at]) || (at > 0 && is_name_part(bytes[at - 1])) {
                at += 1;
                continue;
            }
            let end = at + code[at..].bytes().take_while(|&byte| is_name_part(byte)).count();
            let name = &code[at..end];
            if bytes.get(end) != Some(&b'(') {
                at = end;
                continue;
            }
            let close = closing(code, end);
            let arguments = &code[end + 1..close];
            self.collect(arguments, inside, calls);
            let before = &code[..at];
            if before.ends_with("simulation.") {
                let arguments = split_arguments(arguments);
                calls.push(Call { name: name.to_string(), arguments });
            } else if !before.ends_with('.')
                && !before.ends_with("function ")
                && self.functions.contains_key(name)
                && !inside.iter().any(|outer| outer == name)
            {
                inside.push(name.to_string());
                self.collect(&without_callbacks(&self.functions[name]), inside, calls);
                inside.pop();
            }
            at = close + 1;
        }
    }
}

fn is_name_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_' || byte == b'$'
}

fn is_name_part(byte: u8) -> bool {
    is_name_start(byte) || byte.is_ascii_digit()
}

/// Every `function name(...) { ... }` of the script.
fn functions_in(code: &str) -> BTreeMap<String, String> {
    let mut functions = BTreeMap::new();
    for (at, _) in code.match_indices("function ") {
        let rest = &code[at + "function ".len()..];
        let Some(open) = rest.find('(') else { continue };
        let name = rest[..open].trim();
        if name.is_empty() || !name.bytes().all(is_name_part) {
            continue;
        }
        // Parameters may have braces of their own, as in `function drawThing({ kind, size }, place)`.
        let parameters_end = closing(code, at + "function ".len() + open);
        let body_start = parameters_end + code[parameters_end..].find('{').unwrap();
        let body_end = closing(code, body_start);
        functions.insert(name.to_string(), code[body_start + 1..body_end].to_string());
    }
    functions
}

/// Where the bracket that opens at `open` closes. Brackets in quoted text do not count.
fn closing(code: &str, open: usize) -> usize {
    let bytes = code.as_bytes();
    let mut depth = 0;
    let mut at = open;
    while at < bytes.len() {
        match bytes[at] {
            quote @ (b'"' | b'\'') => {
                at += 1;
                while bytes[at] != quote {
                    at += if bytes[at] == b'\\' { 2 } else { 1 };
                }
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    return at;
                }
            }
            _ => {}
        }
        at += 1;
    }
    panic!("a bracket of the script never closes: {}", &code[open..(open + 80).min(code.len())]);
}

/// The code without arrow functions, which are handed over to be called later.
fn without_callbacks(code: &str) -> String {
    let mut kept = String::new();
    let mut rest = code;
    while let Some(arrow) = rest.find("=>") {
        kept.push_str(&rest[..arrow]);
        let after = &rest[arrow + 2..];
        let body = after.trim_start();
        let skipped = after.len() - body.len();
        let end =
            if body.starts_with('{') { closing(body, 0) + 1 } else { end_of_expression(body) };
        rest = &after[skipped + end..];
    }
    kept.push_str(rest);
    kept
}

/// Where an expression ends: at a comma, a closing bracket or a semicolon outside its own brackets.
fn end_of_expression(code: &str) -> usize {
    let bytes = code.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'(' | b'[' | b'{' => at = closing(code, at),
            b',' | b')' | b']' | b'}' | b';' => return at,
            _ => {}
        }
        at += 1;
    }
    at
}

fn split_arguments(text: &str) -> Vec<String> {
    let mut arguments = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let end = end_of_expression(rest);
        arguments.push(rest[..end].trim().to_string());
        rest = rest[end..].trim_start_matches(',').trim();
    }
    arguments
}

/// The value an input or list of the page has before anybody changes it, as a browser gives it.
fn first_value(page: &str, id: &str) -> Option<String> {
    let at = page.find(&format!("id=\"{id}\""))?;
    let tag_start = page[..at].rfind('<')?;
    let tag = &page[tag_start..tag_start + page[tag_start..].find('>')?];
    let attribute = |text: &str, name: &str| {
        let start = text.find(&format!("{name}=\""))? + name.len() + 2;
        Some(text[start..start + text[start..].find('"')?].to_string())
    };
    if tag.starts_with("<input") {
        return attribute(tag, "value");
    }
    let options = &page[tag_start..tag_start + page[tag_start..].find("</select>")?];
    let tags: Vec<&str> = options.split("<option").skip(1).collect();
    let chosen = tags.iter().find(|tag| tag[..tag.find('>').unwrap()].contains("selected"));
    chosen.or(tags.first()).and_then(|tag| attribute(tag, "value"))
}

/// A number written in the script, an input's first value read as a number, or an input compared with
/// a word. What depends on the moment (time, the window, the picture) counts as 0.
fn value_of(argument: &str, page: &str) -> i64 {
    if let Ok(number) = argument.parse() {
        return number;
    }
    let read = || {
        let id = argument.split_once("byId(\"")?.1.split_once('"')?.0;
        let word = argument.split_once("=== \"").and_then(|(_, rest)| rest.split('"').next());
        Some((first_value(page, id), word))
    };
    match read() {
        Some((value, Some(word))) => i64::from(value.as_deref() == Some(word)),
        Some((Some(value), None)) => value.parse().unwrap_or(0),
        _ => 0,
    }
}

/// The simulation of the built page, run as the page's script runs it.
pub struct Browser {
    simulation: Instance,
    page: &'static str,
}

impl Browser {
    pub fn open() -> Browser {
        let rest = PAGE.split_once(BEFORE_SIMULATION).expect("the page has a simulation").1;
        let encoded = rest.split_once('<').unwrap().0;
        Browser { simulation: Instance::load(&decode_base64(encoded)), page: PAGE }
    }

    /// Makes the calls in order. `start` gets this map, and the seed the page shows first.
    pub fn run(&mut self, calls: &[Call], map: u64) {
        for call in calls {
            assert!(self.simulation.has_export(&call.name), "the simulation has no {}", call.name);
            let arguments: Vec<u64> = if call.name == "start" {
                vec![map, value_of("Number(byId(\"seed\").value)", self.page) as u64]
            } else {
                call.arguments
                    .iter()
                    .map(|argument| value_of(argument, self.page) as u32 as u64)
                    .collect()
            };
            let simulation = &mut self.simulation;
            let made = catch_unwind(AssertUnwindSafe(|| simulation.call(&call.name, &arguments)));
            assert!(
                made.is_ok(),
                "the page stops at {}({:?}) on map {map}",
                call.name,
                call.arguments
            );
        }
    }

    pub fn call(&mut self, name: &str) -> Option<u64> {
        self.simulation.call(name, &[])
    }
}
