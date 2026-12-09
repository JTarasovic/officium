//! `cargo xtask icons`: the app's icons in `packaging/icons/`, from its two
//! SVGs, with resvg (mise installs it: `mise run icons`).
//!
//! - `officium-16.svg`, drawn on the pixel grid, makes the 16 px PNG;
//!   `officium.svg` makes the rest, 24 to 1024.
//! - `officium.ico`: 16, 24, 32, 48, 64 and 256, as PNGs, which Windows
//!   reads since Vista.
//! - `officium.icns`: from a full `.iconset` (16 to 512, @1x and @2x) under
//!   `target/icons/`, packed as `iconutil` would, so it doesn't need a Mac.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const DIR: &str = "packaging/icons";
const PNGS: [u32; 9] = [16, 24, 32, 48, 64, 128, 256, 512, 1024];
const ICO: [u32; 6] = [16, 24, 32, 48, 64, 256];
/// The iconset's files: the name's size, @2x or not, and the ICNS type.
const ICONSET: [(u32, bool, &[u8; 4]); 10] = [
    (16, false, b"icp4"),
    (16, true, b"ic11"),
    (32, false, b"icp5"),
    (32, true, b"ic12"),
    (128, false, b"ic07"),
    (128, true, b"ic13"),
    (256, false, b"ic08"),
    (256, true, b"ic14"),
    (512, false, b"ic09"),
    (512, true, b"ic10"),
];

pub fn run() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = root.join(DIR);
    for size in PNGS {
        let svg = if size == 16 {
            "officium-16.svg"
        } else {
            "officium.svg"
        };
        render(&dir.join(svg), size, &png(&dir, size))?;
    }

    let ico = ico(&ICO.map(|s| (s, png(&dir, s))))?;
    write(&dir.join("officium.ico"), &ico)?;

    let iconset = root.join("target/icons/officium.iconset");
    fs::create_dir_all(&iconset).map_err(|e| format!("{}: {e}", iconset.display()))?;
    let mut entries = Vec::new();
    for (size, retina, kind) in ICONSET {
        let name = format!("icon_{size}x{size}{}.png", if retina { "@2x" } else { "" });
        let file = iconset.join(name);
        let from = png(&dir, if retina { size * 2 } else { size });
        fs::copy(&from, &file).map_err(|e| format!("{}: {e}", file.display()))?;
        entries.push((*kind, read(&file)?));
    }
    write(&dir.join("officium.icns"), &icns(&entries))?;

    println!(
        "wrote {DIR}: {} PNGs, officium.ico, officium.icns",
        PNGS.len()
    );
    Ok(())
}

fn png(dir: &Path, size: u32) -> PathBuf {
    dir.join(format!("officium-{size}.png"))
}

fn render(svg: &Path, size: u32, out: &Path) -> Result<(), String> {
    let size = size.to_string();
    let status = Command::new("resvg")
        .args(["-w", &size, "-h", &size])
        .arg(svg)
        .arg(out)
        .status()
        .map_err(|e| format!("resvg: {e} (`mise run icons` installs it)"))?;
    if !status.success() {
        return Err(format!("resvg failed on {}", svg.display()));
    }
    Ok(())
}

/// An ICO of PNGs: the header, a directory entry per image, then the images.
fn ico(images: &[(u32, PathBuf)]) -> Result<Vec<u8>, String> {
    let count = u16::try_from(images.len()).map_err(|_| "too many images")?;
    let mut head = Vec::new();
    head.extend(0u16.to_le_bytes());
    head.extend(1u16.to_le_bytes());
    head.extend(count.to_le_bytes());
    let mut body = Vec::new();
    let mut offset = 6 + 16 * images.len();
    for (size, path) in images {
        let data = read(path)?;
        // 256 is written as 0.
        let side = u8::try_from(*size).unwrap_or(0);
        head.extend([side, side, 0, 0]);
        head.extend(1u16.to_le_bytes());
        head.extend(32u16.to_le_bytes());
        head.extend(
            u32::try_from(data.len())
                .map_err(|_| "image too large")?
                .to_le_bytes(),
        );
        head.extend(
            u32::try_from(offset)
                .map_err(|_| "icon too large")?
                .to_le_bytes(),
        );
        offset += data.len();
        body.extend(data);
    }
    head.extend(body);
    Ok(head)
}

/// An ICNS: `icns` and its length, then each image as its type, its length
/// (with these 8 bytes) and its PNG.
fn icns(entries: &[([u8; 4], Vec<u8>)]) -> Vec<u8> {
    let mut body = Vec::new();
    for (kind, data) in entries {
        body.extend(kind);
        body.extend(len(data.len() + 8));
        body.extend(data);
    }
    let mut out = b"icns".to_vec();
    out.extend(len(body.len() + 8));
    out.extend(body);
    out
}

fn len(n: usize) -> [u8; 4] {
    u32::try_from(n).expect("an icon under 4 GB").to_be_bytes()
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn write(path: &Path, data: &[u8]) -> Result<(), String> {
    fs::write(path, data).map_err(|e| format!("{}: {e}", path.display()))
}
