//! The page with the brains of a run in place of its own, as one file that needs nothing else.

use std::fmt::Write;
use std::path::Path;
use std::process::Command;

use isosim_engine::evolution::stock;

use super::Done;

const PAGE: &str = include_str!("../../docs/index.html");
/// What stands in the page before and after the brains it came with.
const BEFORE: &str = "\"data/school.bin\": \"";
const AFTER: char = '"';

/// Writes OUT/page.html, and opens it when asked to.
pub fn run(out: &Path, open: bool) -> Done {
    let mut found: Vec<(f32, Vec<f32>)> = vec![];
    for entry in std::fs::read_dir(out)? {
        let path = entry?.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let steps = name.strip_prefix('m').and_then(|n| n.strip_suffix(".stock"));
        if let Some(steps) = steps.and_then(|n| n.parse().ok()) {
            found.push((steps, stock::load(&path)?[0].brain.to_vec()));
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));

    // How many brains, after how many millions of steps each was saved, then their genes.
    let numbers = [found.len() as f32].into_iter().chain(found.iter().map(|f| f.0));
    let numbers = numbers.chain(found.iter().flat_map(|f| f.1.iter().copied()));
    let bytes: Vec<u8> = numbers.flat_map(f32::to_le_bytes).collect();
    let start = PAGE.find(BEFORE).ok_or("the page holds no brains")? + BEFORE.len();
    let end = start + PAGE[start..].find(AFTER).ok_or("the page is cut short")?;
    let page = out.join("page.html");
    std::fs::write(&page, [&PAGE[..start], &base64(&bytes), &PAGE[end..]].concat())?;
    println!("open {}", page.canonicalize()?.display());
    if open {
        show(&page);
    }
    Ok(())
}

/// Opens a file as a double click would. Where there is no screen nothing happens.
fn show(path: &Path) {
    let command = match std::env::consts::OS {
        "macos" => "open",
        "windows" => "explorer",
        _ => "xdg-open",
    };
    let _ = Command::new(command).arg(path).output();
}

fn base64(bytes: &[u8]) -> String {
    const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + 4);
    for three in bytes.chunks(3) {
        let all = three.iter().fold(0, |n, &b| n << 8 | b as u32) << (8 * (3 - three.len()));
        for k in 0..4 {
            let sign = SIGNS[(all >> (18 - 6 * k) & 63) as usize] as char;
            let _ = out.write_char(if k <= three.len() { sign } else { '=' });
        }
    }
    out
}
