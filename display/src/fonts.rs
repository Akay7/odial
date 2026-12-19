//! Fonts for the texts in the picture. Thousands can be installed, and keeping a list of them
//! takes far more memory than everything else, so this asks fontconfig for one at a time.

use std::collections::HashMap;
use std::fs::File;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Mutex, PoisonError};

use memmap2::Mmap;
use resvg::usvg::fontdb::{Database, Family, Query};
use resvg::usvg::{Font, FontData, FontKey, FontResolver, FontdbResolver};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, MetadataProvider};

/// Good for the system that the display runs on.
pub fn system() -> Box<dyn FontResolver> {
    match find('a') {
        Some(main) => Box::new(OneByOne { known: Mutex::new(Known::new(main)) }),
        // Without fontconfig there is no way around looking at all of them.
        None => Box::new(FontdbResolver::new(all_fonts)),
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Face {
    path: PathBuf,
    /// Its place in a file with several.
    index: u32,
}

/// The font for the letter that is closest to the desktop's `sans-serif`.
fn find(letter: char) -> Option<Face> {
    let pattern = format!("sans-serif:charset={:x}", u32::from(letter));
    let format = "--format=%{index} %{file}\n";
    let output = Command::new("fc-match").args(["--sort", format, &pattern]).output().ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    let mut faces = text.lines().filter_map(|line| {
        let (index, path) = line.split_once(' ')?;
        // The upper half numbers the variants of a variable font.
        Some(Face { path: path.into(), index: index.parse::<u32>().ok()? & 0xffff })
    });
    faces.find(|face| face.draws(letter))
}

impl Face {
    fn data(&self) -> Option<Mmap> {
        let file = File::open(&self.path).ok()?;
        // SAFETY: the file is only read. Package managers replace font files instead of writing
        // into them, so the content does not change while it is mapped. A user could overwrite
        // an own font in place; that can end the display, which systemd then starts again.
        unsafe { Mmap::map(&file) }.ok()
    }

    /// Some fonts claim letters without having shapes for them. One such letter would make the
    /// whole text disappear.
    fn draws(&self, letter: char) -> bool {
        let shape = || {
            let data = self.data()?;
            let font = FontRef::from_index(&data, self.index).ok()?;
            let glyph = font.charmap().map(letter)?;
            let outline = font.outline_glyphs().get(glyph)?;
            let mut pen = Strokes(0);
            let settings = DrawSettings::unhinted(Size::new(16.0), LocationRef::default());
            outline.draw(settings, &mut pen).ok()?;
            Some(pen.0 > 0 || letter.is_whitespace())
        };
        shape().unwrap_or(false)
    }
}

/// Counts what a font draws for a letter.
struct Strokes(usize);

impl OutlinePen for Strokes {
    fn move_to(&mut self, _: f32, _: f32) {}

    fn line_to(&mut self, _: f32, _: f32) {
        self.0 += 1;
    }

    fn quad_to(&mut self, _: f32, _: f32, _: f32, _: f32) {
        self.0 += 1;
    }

    fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {
        self.0 += 1;
    }

    fn close(&mut self) {}
}

struct OneByOne {
    known: Mutex<Known>,
}

struct Known {
    /// The place in this list is the key. The first is for all usual texts.
    faces: Vec<Face>,
    /// Which face to try for a character that the first one does not have.
    fallbacks: HashMap<char, Option<FontKey>>,
}

impl Known {
    fn new(main: Face) -> Self {
        Self { faces: vec![main], fallbacks: HashMap::new() }
    }

    fn key(&mut self, face: Face) -> FontKey {
        let place = self.faces.iter().position(|known| *known == face).unwrap_or_else(|| {
            self.faces.push(face);
            self.faces.len() - 1
        });
        FontKey(place as u64)
    }
}

impl FontResolver for OneByOne {
    fn select_font(&self, _: &Font) -> Option<FontKey> {
        Some(FontKey(0))
    }

    fn select_fallback(&self, letter: char, _: &Font, used: &[FontKey]) -> Option<FontKey> {
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        let key = match known.fallbacks.get(&letter) {
            Some(key) => *key,
            None => {
                // Letters of one script usually come from one font, so try the known ones first.
                let face = known.faces.iter().find(|face| face.draws(letter)).cloned();
                let key = face.or_else(|| find(letter)).map(|face| known.key(face));
                known.fallbacks.insert(letter, key);
                key
            }
        };
        key.filter(|key| !used.contains(key))
    }

    fn load(&self, key: FontKey) -> Option<FontData> {
        let known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        let face = known.faces.get(usize::try_from(key.0).ok()?)?;
        let data = face.data()?;
        Some(FontData::new(data, face.index))
    }
}

fn all_fonts() -> Database {
    const COMMON: [&str; 5] = ["Noto Sans", "DejaVu Sans", "Liberation Sans", "Cantarell", "Arial"];

    let mut fonts = Database::new();
    fonts.load_system_fonts();
    let is_installed = |name: &&str| {
        let query = Query { families: &[Family::Name(name)], ..Default::default() };
        fonts.query(&query).is_some()
    };
    let name = COMMON.into_iter().find(is_installed);
    let first = || fonts.faces().find_map(|face| Some(face.families.first()?.0.as_str()));
    if let Some(name) = name.or_else(first).map(ToOwned::to_owned) {
        fonts.set_sans_serif_family(name);
    }
    fonts
}
