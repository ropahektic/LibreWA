//! Building the playable page: the simulation as WebAssembly, the script and the layout, all in one
//! file that needs nothing else.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const TEMPLATE: &str = "play/page.html";
const SCRIPT: &str = "play/page.js";
const PAGE: &str = "play/index.html";
const SIMULATION: &str = "target/wasm32-unknown-unknown/page/loam_page.wasm";
const BUILD: [&str; 7] =
    ["build", "--package", "loam-page", "--profile", "page", "--target", "wasm32-unknown-unknown"];

/// Builds the page from the project folder.
pub fn build() -> Result<(), String> {
    let built = Command::new("cargo").args(BUILD).status();
    if !built.map_err(|error| format!("cargo: {error}"))?.success() {
        return Err("the simulation could not be built for the page".into());
    }
    let simulation = fs::read(SIMULATION).map_err(|error| format!("{SIMULATION}: {error}"))?;
    let page = read(TEMPLATE)?
        .replace("{{sources}}", &fingerprint_of_sources()?)
        .replace("{{simulation}}", &base64(&simulation))
        .replace("{{script}}", &read(SCRIPT)?);
    fs::write(PAGE, &page).map_err(|error| format!("{PAGE}: {error}"))?;
    println!("{PAGE}: {} KB, {} KB of it simulation", page.len() / 1024, simulation.len() / 1024);
    Ok(())
}

/// Reads a text with the line ends that git may have changed put right.
fn read(path: impl AsRef<Path>) -> Result<String, String> {
    let path = path.as_ref();
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(text.replace("\r\n", "\n"))
}

/// A number for everything the page is made from. The page carries it, so that a page that is
/// older than the code gives itself away.
fn fingerprint_of_sources() -> Result<String, String> {
    let mut paths =
        vec![PathBuf::from(TEMPLATE), PathBuf::from(SCRIPT), PathBuf::from("Cargo.toml")];
    for folder in ["src", "play/src"] {
        add_code_files(Path::new(folder), &mut paths)?;
    }
    paths.sort();
    let mut print: u64 = 0xCBF2_9CE4_8422_2325;
    for path in paths {
        for byte in read(path)?.bytes() {
            print = (print ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01B3);
        }
    }
    Ok(format!("{print:016x}"))
}

/// Adds the Rust files of a folder and of the folders in it.
fn add_code_files(folder: &Path, paths: &mut Vec<PathBuf>) -> Result<(), String> {
    let in_folder = |error| format!("{}: {error}", folder.display());
    for entry in fs::read_dir(folder).map_err(in_folder)? {
        let path = entry.map_err(in_folder)?.path();
        if path.is_dir() {
            add_code_files(&path, paths)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            paths.push(path);
        }
    }
    Ok(())
}

fn base64(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len() * 4 / 3 + 4);
    for group in bytes.chunks(3) {
        let byte = |index: usize| u32::from(group.get(index).copied().unwrap_or(0));
        let bits = byte(0) << 16 | byte(1) << 8 | byte(2);
        for digit in 0..4 {
            // A group of n bytes fills n + 1 digits.
            let value = (bits >> (18 - 6 * digit)) as usize & 63;
            text.push(if digit <= group.len() { DIGITS[value] as char } else { '=' });
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_fills_up_the_last_group() {
        let encoded = ["", "f", "fo", "foo", "foob"].map(|text| base64(text.as_bytes()));
        assert_eq!(encoded, ["", "Zg==", "Zm8=", "Zm9v", "Zm9vYg=="]);
    }

    #[test]
    fn the_page_is_as_new_as_the_code() {
        let sources = fingerprint_of_sources().unwrap();
        assert!(read(PAGE).unwrap().contains(&sources), "rebuild it: cargo run --release -- page");
    }
}
