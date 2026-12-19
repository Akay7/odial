//! Draws a view of the dial.

use std::f64::consts::TAU;
use std::fmt::Write;
use std::fs::{self, File};
use std::io::Read;
use std::process::Command;

use resvg::tiny_skia::{Pixmap, PixmapPaint, PremultipliedColorU8, Transform};
use resvg::usvg::fontdb::{Database, Family, Query};
use resvg::usvg::{FontdbResolver, ImageHrefResolver, Options, Resolvers, Tree};

use crate::message::{Slice, View};

/// Width and height of the picture, in points.
pub const SIZE: u32 = 236;

const MIDDLE: f64 = SIZE as f64 / 2.0;
const RADIUS: f64 = 110.0;
const CENTRE_RADIUS: f64 = 70.0;
const RING_MIDDLE: f64 = (RADIUS + CENTRE_RADIUS) / 2.0;

// The colours of `dialpad_ui.py`.
const DARK: &str = "#0e131b";
const CENTRE: &str = "#212535";
const HIGHLIGHT: &str = "#a5988a";
const TEXT: &str = "#b9bab9";
const TEXT_COLOUR: [u8; 3] = [0xb9, 0xba, 0xb9];
const CENTRE_COLOUR: [u8; 3] = [0x21, 0x25, 0x35];

/// Many times the size of a usual icon. Drawing much larger ones can take very long.
const LARGEST_ICON: u64 = 64 * 1024;

pub struct Painter {
    fonts: FontdbResolver,
}

impl Default for Painter {
    fn default() -> Self {
        Self::new()
    }
}

impl Painter {
    /// The fonts are only looked for when a text is drawn for the first time.
    pub fn new() -> Self {
        Self { fonts: FontdbResolver::new(system_fonts) }
    }

    /// `scale` is the number of pixels per point.
    pub fn paint(&self, view: &View, scale: u32) -> Pixmap {
        let mut picture = new_pixmap(SIZE * scale);
        let scale = f64::from(scale);
        let (slices, selected) = match view {
            View::Off => return picture,
            View::Menu { slices, selected } => (slices.as_slice(), *selected),
            _ => (&[][..], None),
        };
        let size = icon_size(slices.len());
        let icon = |(index, slice): (usize, &Slice)| {
            let colour = if selected == Some(index) { CENTRE_COLOUR } else { TEXT_COLOUR };
            silhouette(&self.icon(slice)?, (size * scale).round() as u32, colour)
        };
        let icons: Vec<_> = slices.iter().enumerate().map(icon).collect();
        let has_icon: Vec<_> = icons.iter().map(Option::is_some).collect();

        let dial = self.parse(svg(view, &has_icon).as_bytes());
        let dial = dial.expect("our own SVG is valid");
        let larger = Transform::from_scale(scale as f32, scale as f32);
        resvg::render(&dial, larger, &mut picture.as_mut());
        for (index, icon) in icons.iter().enumerate() {
            let Some(icon) = icon else { continue };
            let (x, y) = on_ring(index, icons.len());
            let corner = |middle: f64| ((middle - size / 2.0) * scale).round() as i32;
            let (x, y, paint) = (corner(x), corner(y), PixmapPaint::default());
            picture.draw_pixmap(x, y, icon.as_ref(), &paint, Transform::identity(), None);
        }
        picture
    }

    fn icon(&self, slice: &Slice) -> Option<Tree> {
        let path = slice.icon.as_ref()?;
        // Reading a device or a pipe could block or never end.
        if !fs::metadata(path).ok()?.is_file() {
            return None;
        }
        self.parse(&read_icon(File::open(path).ok()?)?)
    }

    fn parse(&self, svg: &[u8]) -> Option<Tree> {
        // An icon must not make us read other files, which could be anything.
        let image_href = ImageHrefResolver {
            resolve_data: Box::new(|_, _, _, _| None),
            resolve_string: Box::new(|_, _, _| None),
        };
        let resolvers = Resolvers { font: &self.fonts, image_href };
        Tree::from_data(svg, &Options::default(), &resolvers).ok()
    }
}

/// The fonts of the system, with the preferred one as `sans-serif`.
fn system_fonts() -> Database {
    const COMMON: [&str; 5] = ["Noto Sans", "DejaVu Sans", "Liberation Sans", "Cantarell", "Arial"];

    let mut fonts = Database::new();
    fonts.load_system_fonts();
    let preferred = Command::new("fc-match").args(["--format=%{family[0]}", "sans-serif"]).output();
    let preferred = preferred.ok().and_then(|output| String::from_utf8(output.stdout).ok());
    let is_installed = |name: &&str| {
        let query = Query { families: &[Family::Name(name)], ..Default::default() };
        fonts.query(&query).is_some()
    };
    let name = preferred.as_deref().into_iter().chain(COMMON).find(is_installed);
    let first = || fonts.faces().find_map(|face| Some(face.families.first()?.0.as_str()));
    if let Some(name) = name.or_else(first).map(ToOwned::to_owned) {
        fonts.set_sans_serif_family(name);
    }
    fonts
}

/// Not by the size that the file claims, because that can be wrong.
fn read_icon(file: impl Read) -> Option<Vec<u8>> {
    let mut svg = Vec::new();
    file.take(LARGEST_ICON + 1).read_to_end(&mut svg).ok()?;
    (svg.len() as u64 <= LARGEST_ICON).then_some(svg)
}

fn new_pixmap(size: u32) -> Pixmap {
    Pixmap::new(size.max(1), size.max(1)).expect("the size is small and not zero")
}

/// The shape of the icon in one colour. `None` if there is nothing to see.
fn silhouette(icon: &Tree, size: u32, [red, green, blue]: [u8; 3]) -> Option<Pixmap> {
    let mut pixmap = new_pixmap(size);
    let (width, height) = (icon.size().width(), icon.size().height());
    let side = pixmap.width() as f32;
    let scale = side / width.max(height);
    let centred = Transform::from_scale(scale, scale)
        .post_translate((side - width * scale) / 2.0, (side - height * scale) / 2.0);
    resvg::render(icon, centred, &mut pixmap.as_mut());
    for pixel in pixmap.pixels_mut() {
        let alpha = pixel.alpha();
        let dim = |colour: u8| (u16::from(colour) * u16::from(alpha) / 255) as u8;
        *pixel = PremultipliedColorU8::from_rgba(dim(red), dim(green), dim(blue), alpha)
            .expect("no colour is stronger than its alpha");
    }
    let visible = pixmap.pixels().iter().any(|pixel| pixel.alpha() > 0);
    visible.then_some(pixmap)
}

fn svg(view: &View, has_icon: &[bool]) -> String {
    let mut ring = String::new();
    let mut centre = CENTRE;
    let mut text = String::new();
    match view {
        View::Off => {}
        View::Menu { slices, selected } => {
            for (index, slice) in slices.iter().enumerate() {
                let (from, to) = (part(index, slices.len()), part(index + 1, slices.len()));
                let is_selected = *selected == Some(index);
                let fill = if is_selected { HIGHLIGHT } else { "none" };
                let path = segment(from, to);
                add(
                    &mut ring,
                    format_args!(
                        r#"<path d="{path}" fill="{fill}" stroke="{TEXT}" stroke-opacity="0.35"/>"#
                    ),
                );
                if let (false, Some(title)) = (has_icon[index], &slice.title) {
                    let (x, y) = on_ring(index, slices.len());
                    let colour = if is_selected { CENTRE } else { TEXT };
                    label(&mut ring, title, x, y, colour, 11.0, icon_size(slices.len()) * 1.5);
                }
            }
            let title = selected.and_then(|index| slices.get(index)?.title.as_deref());
            label(&mut text, title.unwrap_or_default(), MIDDLE, MIDDLE, TEXT, 16.0, 118.0);
        }
        View::Pressed { title } => {
            centre = HIGHLIGHT;
            let title = title.as_deref().unwrap_or_default();
            label(&mut text, title, MIDDLE, MIDDLE, CENTRE, 16.0, 118.0);
        }
        View::Function { title, value, unit } => {
            let number = value.as_deref().and_then(|value| value.trim().parse::<f64>().ok());
            let number = number.filter(|number| number.is_finite());
            let filled = number.map_or(0.0, |number| (number / 100.0).clamp(0.0, 1.0));
            if filled > 0.0 {
                // In two parts, because an arc cannot end where it starts.
                let path = if filled > 0.9999 {
                    segment(0.0, 0.5) + &segment(0.5, 1.0)
                } else {
                    segment(0.0, filled)
                };
                add(&mut ring, format_args!(r#"<path d="{path}" fill="{HIGHLIGHT}"/>"#));
            }
            let title_y = if value.is_some() { MIDDLE - 14.0 } else { MIDDLE };
            label(&mut text, title, MIDDLE, title_y, TEXT, 16.0, 112.0);
            if let Some(value) = value {
                let unit = unit.as_deref().filter(|_| number.is_some()).unwrap_or_default();
                let value = format!("{value}{unit}");
                label(&mut text, &value, MIDDLE, MIDDLE + 16.0, TEXT, 24.0, 108.0);
            }
        }
    }
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{SIZE}" height="{SIZE}">
<clipPath id="inside"><circle cx="{MIDDLE}" cy="{MIDDLE}" r="{CENTRE_RADIUS}"/></clipPath>
<clipPath id="dial"><circle cx="{MIDDLE}" cy="{MIDDLE}" r="{RADIUS}"/></clipPath>
<circle cx="{MIDDLE}" cy="{MIDDLE}" r="{RADIUS}" fill="{DARK}" fill-opacity="0.88"/>
<g clip-path="url(#dial)">{ring}</g>
<circle cx="{MIDDLE}" cy="{MIDDLE}" r="{CENTRE_RADIUS}" fill="{centre}" stroke="{TEXT}" stroke-opacity="0.35"/>
<g clip-path="url(#inside)">{text}</g>
</svg>"#
    )
}

fn add(svg: &mut String, element: std::fmt::Arguments) {
    svg.write_fmt(element).expect("writing to a string cannot fail");
}

/// Centred text that gets smaller, and is then cut off, to fit into `width`.
fn label(svg: &mut String, text: &str, x: f64, y: f64, colour: &str, size: f64, width: f64) {
    const SMALLEST: f64 = 9.0;
    /// Width of an average letter compared with the font size.
    const LETTER: f64 = 0.58;

    let most = ((width / (SMALLEST * LETTER)) as usize).max(1);
    let lines = text.trim().chars().map(|letter| if letter.is_whitespace() { ' ' } else { letter });
    let mut letters: Vec<char> = lines.filter(|letter| is_allowed(*letter)).collect();
    if letters.len() > most {
        letters.truncate(most.saturating_sub(1));
        letters.push('…');
    }
    if letters.is_empty() {
        return;
    }
    let size = size.min(width / (letters.len() as f64 * LETTER)).max(SMALLEST);
    // `dominant-baseline` is not supported everywhere, so move the baseline instead.
    let y = y + size * 0.35;
    let text: String = letters.into_iter().map(escape).collect();
    add(
        svg,
        format_args!(
            r#"<text x="{x:.2}" y="{y:.2}" font-family="sans-serif" font-size="{size:.2}" text-anchor="middle" fill="{colour}">{text}</text>"#
        ),
    );
}

/// Whether XML can contain the character at all.
fn is_allowed(letter: char) -> bool {
    !letter.is_control() && !matches!(letter, '\u{fffe}' | '\u{ffff}')
}

fn escape(letter: char) -> String {
    match letter {
        '<' => "&lt;".into(),
        '>' => "&gt;".into(),
        '&' => "&amp;".into(),
        _ => letter.into(),
    }
}

/// Where slice `index` of `count` starts, as a part of the whole circle.
fn part(index: usize, count: usize) -> f64 {
    index as f64 / count as f64
}

/// The middle of a slice on the ring.
fn on_ring(index: usize, count: usize) -> (f64, f64) {
    point((index as f64 + 0.5) / count as f64, RING_MIDDLE)
}

fn icon_size(slices: usize) -> f64 {
    (TAU * RING_MIDDLE / slices as f64 * 0.7).min(24.0)
}

/// A point on the circle, with the part of the circle counted clockwise from the top.
fn point(part: f64, radius: f64) -> (f64, f64) {
    let (sin, cos) = (part * TAU).sin_cos();
    (MIDDLE + radius * sin, MIDDLE - radius * cos)
}

/// The outline of a piece of the ring.
fn segment(from: f64, to: f64) -> String {
    let large = u8::from(to - from > 0.5);
    let [(ax, ay), (bx, by)] = [point(from, RADIUS), point(to, RADIUS)];
    let [(cx, cy), (dx, dy)] = [point(to, CENTRE_RADIUS), point(from, CENTRE_RADIUS)];
    format!(
        "M{ax:.3} {ay:.3}A{RADIUS} {RADIUS} 0 {large} 1 {bx:.3} {by:.3}\
         L{cx:.3} {cy:.3}A{CENTRE_RADIUS} {CENTRE_RADIUS} 0 {large} 0 {dx:.3} {dy:.3}Z"
    )
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::*;

    /// Never ends, but stops the test long before it could fill the memory.
    struct Endless(u64);

    impl Read for Endless {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            self.0 += buffer.len() as u64;
            assert!(self.0 <= 4 * LARGEST_ICON, "reads without a limit");
            buffer.fill(b'x');
            Ok(buffer.len())
        }
    }

    #[test]
    fn icons_are_only_read_up_to_the_limit() {
        assert_eq!(read_icon(Endless(0)), None);
        let largest = vec![b'x'; LARGEST_ICON as usize];
        assert_eq!(read_icon(largest.as_slice()).as_ref(), Some(&largest));
        assert_eq!(read_icon([largest.as_slice(), b"x"].concat().as_slice()), None);
    }
}
