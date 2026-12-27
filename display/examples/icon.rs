//! Turns `dist/odial.svg` and `dist/odial-small.svg` into `dist/odial.ico`, the icon of the programs
//! on Windows:
//!
//! cargo run -p odial-display --example icon
//!
//! With a folder behind `--`, it puts each size there as a PNG file, on a light and on a dark
//! background, to look at them.

use std::path::Path;
use std::{env, fs};

use anyhow::Context;
use resvg::tiny_skia::{Color, Pixmap, PixmapPaint, Transform};
use resvg::usvg::{Options, Resolvers, Tree};

/// What Windows uses at 100 to 250 percent, in the title bar, the taskbar and Explorer.
const SIZES: [u32; 8] = [16, 20, 24, 32, 40, 48, 64, 256];
/// Up to here only the dial. On a touchpad, it would be too small to be recognised.
const SMALL: u32 = 64;
/// Every program that shows icons can read a bitmap. Only the largest is worth packing.
const PACKED: u32 = 256;
/// Of windows in Windows 11.
const BACKGROUNDS: [(&str, [u8; 3]); 2] = [("light", [243; 3]), ("dark", [32; 3])];

fn main() -> anyhow::Result<()> {
    let dist = Path::new(env!("CARGO_MANIFEST_DIR")).join("../dist");
    let small = read(&dist.join("odial-small.svg"))?;
    let large = read(&dist.join("odial.svg"))?;
    let drawing = |size| if size <= SMALL { &small } else { &large };
    let pictures: Vec<_> = SIZES.into_iter().map(|size| draw(drawing(size), size)).collect();
    fs::write(dist.join("odial.ico"), icon(&pictures)?)?;
    if let Some(folder) = env::args_os().nth(1) {
        show(&pictures, Path::new(&folder))?;
    }
    Ok(())
}

fn read(drawing: &Path) -> anyhow::Result<Tree> {
    let data = fs::read(drawing).with_context(|| format!("cannot read {}", drawing.display()))?;
    Ok(Tree::from_data(&data, &Options::default(), &Resolvers::default())?)
}

fn draw(drawing: &Tree, size: u32) -> Pixmap {
    let mut picture = Pixmap::new(size, size).expect("no size is zero");
    let scale = size as f32 / drawing.size().width();
    resvg::render(drawing, Transform::from_scale(scale, scale), &mut picture.as_mut());
    picture
}

/// The file: a header, an entry for each picture, then the pictures.
fn icon(pictures: &[Pixmap]) -> anyhow::Result<Vec<u8>> {
    let mut entries = Vec::new();
    let mut content = Vec::new();
    let start = 6 + 16 * pictures.len();
    for picture in pictures {
        let size = picture.width();
        let data = if size < PACKED { bitmap(picture) } else { picture.encode_png()? };
        // 0 stands for 256.
        let size = (size % 256) as u8;
        entries.extend([size, size, 0, 0, 1, 0, 32, 0]);
        entries.extend((data.len() as u32).to_le_bytes());
        entries.extend(((start + content.len()) as u32).to_le_bytes());
        content.extend(data);
    }
    let count = u8::try_from(pictures.len()).context("too many sizes")?;
    Ok([vec![0, 0, 1, 0, count, 0], entries, content].concat())
}

/// A bitmap as icons have it: from the bottom up, and with a mask behind it.
fn bitmap(picture: &Pixmap) -> Vec<u8> {
    let size = picture.width();
    let mut data = Vec::new();
    // The height counts the mask, too.
    for number in [40, size, 2 * size] {
        data.extend(number.to_le_bytes());
    }
    // One plane with 32 bits for each point, not compressed. Nobody needs the rest.
    data.extend([1, 0, 32, 0]);
    data.extend([0; 24]);
    let rows: Vec<_> = picture.pixels().chunks(size as usize).collect();
    for point in rows.into_iter().rev().flatten() {
        let colour = point.demultiply();
        data.extend([colour.blue(), colour.green(), colour.red(), colour.alpha()]);
    }
    // The transparency above decides, so the mask is empty. Its rows have a multiple of 32 bits.
    data.resize(data.len() + (size.div_ceil(32) * 4 * size) as usize, 0);
    data
}

fn show(pictures: &[Pixmap], folder: &Path) -> anyhow::Result<()> {
    fs::create_dir_all(folder)?;
    for picture in pictures {
        let size = picture.width();
        for (name, [red, green, blue]) in BACKGROUNDS {
            let mut shown = Pixmap::new(size, size).expect("no size is zero");
            shown.fill(Color::from_rgba8(red, green, blue, 255));
            let paint = PixmapPaint::default();
            shown.draw_pixmap(0, 0, picture.as_ref(), &paint, Transform::identity(), None);
            shown.save_png(folder.join(format!("odial-{size}-{name}.png")))?;
        }
    }
    Ok(())
}
