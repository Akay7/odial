//! Draws a view of the dial.

use std::f64::consts::TAU;
use std::fmt::Write;
use std::io::Read;

use resvg::tiny_skia::{Pixmap, PixmapPaint, PremultipliedColorU8, Transform};
use resvg::usvg::{FontResolver, ImageHrefResolver, Options, Resolvers, Tree};

use odial::scheme::Rgb;

use crate::fonts;
use crate::look::{Fill, Line, Look, Shades};
use crate::message::{Slice, View};
use crate::platform::icons;

use self::keys::Keys;

mod keys;

/// The dial is described with this width and height, and then drawn in the size of its style.
const SIZE: f64 = 236.0;
const MIDDLE: f64 = SIZE / 2.0;
const RADIUS: f64 = 110.0;
const CENTRE_RADIUS: f64 = 70.0;
const RING_MIDDLE: f64 = (RADIUS + CENTRE_RADIUS) / 2.0;
/// The size of a title, and how far its middle is above that of a value, which is in the middle of
/// the dial.
const TITLE: f64 = 16.0;
const TITLE_ABOVE: f64 = 30.0;
/// How far the shadow of the centre reaches, and how much lower than the centre it is.
const SHADOW: f64 = 17.0;
const SHADOW_DROP: f64 = 3.0;
/// The dark edge around things without a background.
const OUTLINE: f64 = 1.3;

/// Many times the size of a usual icon. Drawing much larger ones can take very long.
const LARGEST_ICON: u64 = 64 * 1024;

pub struct Painter {
    fonts: Box<dyn FontResolver>,
}

impl Default for Painter {
    fn default() -> Self {
        Self::new()
    }
}

impl Painter {
    pub fn new() -> Self {
        Self { fonts: fonts::system() }
    }

    /// `scale` is the number of pixels per point.
    pub fn paint(&self, view: &View, look: &Look, scale: f64) -> Pixmap {
        let mut picture = new_pixmap(side_at(look.size, scale));
        let scale = f64::from(picture.width()) / SIZE;
        let (slices, selected) = match view {
            View::Off => return picture,
            View::Menu { slices, selected, .. } => (slices.as_slice(), *selected),
            _ => (&[][..], None),
        };
        let size = icon_size(slices.len());
        let icon = |(index, slice): (usize, &Slice)| {
            let colour = if selected == Some(index) { look.selected_text } else { look.text };
            silhouette(&self.icon(slice)?, (size * scale).round() as u32, colour)
        };
        let icons: Vec<_> = slices.iter().enumerate().map(icon).collect();
        let has_icon: Vec<_> = icons.iter().map(Option::is_some).collect();

        let dial = self.parse(svg(view, look, &has_icon, |text| self.width(text)).as_bytes());
        let dial = dial.expect("our own SVG is valid");
        let larger = Transform::from_scale(scale as f32, scale as f32);
        resvg::render(&dial, larger, &mut picture.as_mut());
        for (index, icon) in icons.iter().enumerate() {
            let Some(icon) = icon else { continue };
            let (x, y) = on_ring(index, icons.len(), look);
            let corner = |middle: f64| ((middle - size / 2.0) * scale).round() as i32;
            let (x, y, paint) = (corner(x), corner(y), PixmapPaint::default());
            let mut draw = |icon: &Pixmap, x: i32, y: i32| {
                picture.draw_pixmap(x, y, icon.as_ref(), &paint, Transform::identity(), None);
            };
            if let Some(outline) = look.outline {
                let edge = recoloured(icon, outline);
                for step in 0..12 {
                    let (sin, cos) = (f64::from(step) / 12.0 * TAU).sin_cos();
                    let shift = |part: f64| (part * OUTLINE * scale).round() as i32;
                    draw(&edge, x + shift(sin), y + shift(cos));
                }
            }
            draw(icon, x, y);
        }
        picture
    }

    fn icon(&self, slice: &Slice) -> Option<Tree> {
        self.parse(&read_icon(icons::open(slice.icon.as_deref()?)?)?)
    }

    fn width(&self, text: &str) -> Option<f64> {
        let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg">{text}</svg>"#);
        Some(self.parse(svg.as_bytes())?.root().bounding_box()?.width().into())
    }

    fn parse(&self, svg: &[u8]) -> Option<Tree> {
        // An icon must not make us read other files, which could be anything.
        let image_href = ImageHrefResolver {
            resolve_data: Box::new(|_, _, _, _| None),
            resolve_string: Box::new(|_, _, _| None),
        };
        let resolvers = Resolvers { font: &*self.fonts, image_href };
        Tree::from_data(svg, &Options::default(), &resolvers).ok()
    }
}

/// The width and height of a dial of that size, in pixels. `scale` is their number per point.
pub fn side_at(size: u32, scale: f64) -> u32 {
    (f64::from(size) * scale).round() as u32
}

/// Both Wayland and Windows want the bytes of a pixel in the order blue, green, red, alpha.
pub fn copy(picture: &Pixmap, canvas: &mut [u8]) {
    for (pixel, target) in picture.pixels().iter().zip(canvas.as_chunks_mut::<4>().0) {
        *target = [pixel.blue(), pixel.green(), pixel.red(), pixel.alpha()];
    }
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
fn silhouette(icon: &Tree, size: u32, colour: Rgb) -> Option<Pixmap> {
    let mut pixmap = new_pixmap(size);
    let (width, height) = (icon.size().width(), icon.size().height());
    let side = pixmap.width() as f32;
    let scale = side / width.max(height);
    let centred = Transform::from_scale(scale, scale)
        .post_translate((side - width * scale) / 2.0, (side - height * scale) / 2.0);
    resvg::render(icon, centred, &mut pixmap.as_mut());
    let visible = pixmap.pixels().iter().any(|pixel| pixel.alpha() > 0);
    visible.then(|| recoloured(&pixmap, colour))
}

fn recoloured(picture: &Pixmap, [red, green, blue]: Rgb) -> Pixmap {
    let mut picture = picture.clone();
    for pixel in picture.pixels_mut() {
        let alpha = pixel.alpha();
        let dim = |colour: u8| (u16::from(colour) * u16::from(alpha) / 255) as u8;
        *pixel = PremultipliedColorU8::from_rgba(dim(red), dim(green), dim(blue), alpha)
            .expect("no colour is stronger than its alpha");
    }
    picture
}

/// `text_width` measures SVG texts, if there is something to see.
fn svg(
    view: &View,
    look: &Look,
    has_icon: &[bool],
    text_width: impl Fn(&str) -> Option<f64>,
) -> String {
    let mut ring = String::new();
    let mut mark = String::new();
    let mut text = String::new();
    let mut centre = (look.centre, look.rim);
    // How far keys go up and down from the middle.
    let mut reach = None;
    let labels = Labels { scale: look.text_scale, outline: look.outline };
    let accent = hex(look.accent);
    match view {
        View::Off => {}
        View::Menu { slices, selected, keys, key } => {
            for (index, slice) in slices.iter().enumerate() {
                let (from, to) = (part(index, slices.len()), part(index + 1, slices.len()));
                let is_selected = *selected == Some(index);
                let (band, fill) = if is_selected {
                    (look.accent_band, accent.clone())
                } else {
                    let shade = |shades| shade(shades, slice, (from + to) / 2.0);
                    (look.band, look.shades.as_ref().map_or("none".into(), shade))
                };
                let path = if slices.len() == 1 && look.gap == 0.0 {
                    circle(band)
                } else {
                    segment(from, to, band, look.gap)
                };
                edge(&mut ring, &path, look);
                let line = look.part_line.map(stroke).unwrap_or_default();
                add(&mut ring, format_args!(r#"<path d="{path}" fill="{fill}"{line}/>"#));
                if let (false, Some(title)) = (has_icon[index], &slice.title) {
                    let (x, y) = on_ring(index, slices.len(), look);
                    let colour = if is_selected { look.selected_text } else { look.text };
                    let width = icon_size(slices.len()) * 1.5;
                    labels.add(&mut ring, title, (x, y), colour, 11.0, width);
                }
            }
            if let Some(index) = selected.filter(|index| look.has_mark && *index < slices.len()) {
                let middle = (index as f64 + 0.5) / slices.len() as f64;
                let half = (0.22 / slices.len() as f64).min(0.03);
                let path = arc(middle - half, middle + half, CENTRE_RADIUS - 5.0);
                add(
                    &mut mark,
                    format_args!(
                        r#"<path d="{path}" fill="none" stroke="{accent}" stroke-width="3.5" stroke-linecap="round"/>"#
                    ),
                );
            }
            let title = selected.and_then(|index| slices.get(index)?.title.as_deref());
            let title = title.unwrap_or_default();
            labels.add(&mut text, title, (MIDDLE, MIDDLE), look.title, TITLE, 118.0);
            match (selected, key) {
                (None, _) if !keys.is_empty() => {
                    reach = Some(Keys::new(look).list(&mut text, keys, &text_width));
                }
                (Some(_), Some(key)) => reach = Some(Keys::new(look).or_hold(&mut text, key)),
                _ => {}
            }
        }
        View::Pressed { title } => {
            track(&mut ring, look);
            centre = (look.pressed, look.pressed_rim);
            let title = title.as_deref().unwrap_or_default();
            labels.add(&mut text, title, (MIDDLE, MIDDLE), look.pressed_title, TITLE, 118.0);
        }
        View::Function { title, value, unit, key } => {
            track(&mut ring, look);
            let number = value.as_deref().and_then(|value| value.trim().parse::<f64>().ok());
            let number = number.filter(|number| number.is_finite());
            let filled = number.map_or(0.0, |number| (number / 100.0).clamp(0.0, 1.0));
            if filled > 0.0 {
                let path = if filled > 0.9999 {
                    circle(look.accent_band)
                } else {
                    segment(0.0, filled, look.accent_band, 0.0)
                };
                edge(&mut ring, &path, look);
                add(&mut ring, format_args!(r#"<path d="{path}" fill="{accent}"/>"#));
            }
            let title_y = if value.is_some() { MIDDLE - TITLE_ABOVE } else { MIDDLE };
            labels.add(&mut text, title, (MIDDLE, title_y), look.title, TITLE, 112.0);
            if let Some(key) = key {
                reach = Some(Keys::new(look).held(&mut text, key, value.is_some()));
            }
            if let Some(value) = value {
                let unit = unit.as_deref().filter(|_| number.is_some()).unwrap_or_default();
                let value = format!("{value}{unit}");
                labels.add(&mut text, &value, (MIDDLE, MIDDLE), look.value, 24.0, 108.0);
            }
        }
    }
    let mut under = String::new();
    if look.glow > 0.0 {
        shadow(&mut under, "glow", 0.0, (RADIUS, MIDDLE), look.glow);
    }
    if let Some(ground) = look.ground {
        disc(&mut under, "ground", RADIUS, ground, None);
    }
    let mut middle = String::new();
    if look.depth > 0.0 {
        let radii = (CENTRE_RADIUS - SHADOW_DROP, CENTRE_RADIUS + SHADOW);
        shadow(&mut middle, "depth", SHADOW_DROP, radii, look.depth);
    }
    match centre {
        (Some(fill), rim) => disc(&mut middle, "centre", CENTRE_RADIUS, fill, rim),
        (None, Some(rim)) => {
            let path = circle((CENTRE_RADIUS - rim.width, CENTRE_RADIUS));
            edge(&mut middle, &path, look);
            let colour = hex(rim.colour);
            add(&mut middle, format_args!(r#"<path d="{path}" fill="{colour}"/>"#));
        }
        (None, None) => {}
    }
    let behind = look.label.and_then(|fill| {
        let width = text_width(&text)?;
        let has_value = matches!(view, View::Function { value: Some(_), .. });
        Some(label(width, has_value, reach, look.text_scale, fill))
    });
    let behind = behind.unwrap_or_default();
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{SIZE}" height="{SIZE}">
<clipPath id="inside"><circle cx="{MIDDLE}" cy="{MIDDLE}" r="{CENTRE_RADIUS}"/></clipPath>
<clipPath id="dial"><circle cx="{MIDDLE}" cy="{MIDDLE}" r="{RADIUS}"/></clipPath>
{under}
<g clip-path="url(#dial)">{ring}</g>
{middle}{mark}
<g clip-path="url(#inside)">{behind}{text}</g>
</svg>"#
    )
}

/// A rounded background for texts in the centre that are this wide. `reach` is how far keys go up
/// and down from the middle, if there are any.
fn label(width: f64, has_value: bool, reach: Option<(f64, f64)>, scale: f64, fill: Fill) -> String {
    const SPACE: f64 = 11.0;
    const ROUND: f64 = 13.0;

    // Not from the height of the letters, or it would change from one name to the next.
    let (above, below) = if has_value { (TITLE_ABOVE, 17.0) } else { (0.0, 14.5) };
    let (mut top, mut bottom) = (MIDDLE - above - 14.5 * scale, MIDDLE + below * scale);
    if let Some((up, down)) = reach {
        top = top.min(MIDDLE - up - SPACE / 2.0);
        bottom = bottom.max(MIDDLE + down + SPACE / 2.0);
    }
    // If it is high, its round corners would not be in the centre any more. First it gets
    // narrower, and then its corners rounder, until they touch the edge of the centre.
    let high = (MIDDLE - top).max(bottom - MIDDLE);
    let (inside, corner) = (CENTRE_RADIUS - ROUND, high - ROUND);
    let half = ROUND + (inside * inside - corner * corner).max(0.0).sqrt();
    let space = (half - width / 2.0).clamp(SPACE / 2.0, SPACE);
    let wide = (width / 2.0 + space).min(CENTRE_RADIUS);
    let free = 2.0 * (CENTRE_RADIUS - wide) * (CENTRE_RADIUS - high.min(CENTRE_RADIUS));
    let round = (wide + high - CENTRE_RADIUS - free.sqrt()).max(ROUND);
    let (left, width, height) = (MIDDLE - width / 2.0 - space, width + 2.0 * space, bottom - top);
    let (colour, opacity) = (hex(fill.top), fill.opacity);
    format!(
        r#"<rect x="{left:.2}" y="{top:.2}" width="{width:.2}" height="{height:.2}" rx="{round}" fill="{colour}" fill-opacity="{opacity}"/>"#
    )
}

/// The ring without parts.
fn track(svg: &mut String, look: &Look) {
    let Some(shades) = look.shades else { return };
    let path = circle(look.band);
    edge(svg, &path, look);
    let fill = Fill { top: shades.top, bottom: shades.bottom, opacity: 1.0 };
    let paint = paint(svg, "track", fill);
    add(svg, format_args!(r#"<path d="{path}" fill="{paint}"/>"#));
}

/// Parts are darker towards the bottom.
fn shade(shades: &Shades, slice: &Slice, middle: f64) -> String {
    if slice.title.is_none() {
        return hex(shades.empty);
    }
    let down = (1.0 - (middle * TAU).cos()) / 2.0;
    let mix = |index: usize| {
        let (top, bottom) = (f64::from(shades.top[index]), f64::from(shades.bottom[index]));
        (top + (bottom - top) * down).round() as u8
    };
    hex([mix(0), mix(1), mix(2)])
}

/// Draws a dark edge around a shape that follows, if there is no background.
fn edge(svg: &mut String, path: &str, look: &Look) {
    if let Some(outline) = look.outline {
        let (colour, width) = (hex(outline), OUTLINE * 2.0);
        add(
            svg,
            format_args!(
                r#"<path d="{path}" fill="{colour}" stroke="{colour}" stroke-width="{width}"/>"#
            ),
        );
    }
}

fn disc(svg: &mut String, name: &str, radius: f64, fill: Fill, line: Option<Line>) {
    let paint = paint(svg, name, fill);
    let line = line.map(stroke).unwrap_or_default();
    let opacity = match fill.opacity {
        1.0 => String::new(),
        opacity => format!(r#" fill-opacity="{opacity}""#),
    };
    add(
        svg,
        format_args!(
            r#"<circle cx="{MIDDLE}" cy="{MIDDLE}" r="{radius}" fill="{paint}"{opacity}{line}/>"#
        ),
    );
}

/// The value for `fill`. Describes the gradient first, if it is one.
fn paint(svg: &mut String, name: &str, fill: Fill) -> String {
    let (top, bottom) = (hex(fill.top), hex(fill.bottom));
    if top == bottom {
        return top;
    }
    add(
        svg,
        format_args!(
            r#"<linearGradient id="{name}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{top}"/><stop offset="1" stop-color="{bottom}"/></linearGradient>"#
        ),
    );
    format!("url(#{name})")
}

/// Black that fades between two radii, a little below the middle. A gradient, because filters take long and much memory.
fn shadow(svg: &mut String, name: &str, down: f64, (from, to): (f64, f64), opacity: f64) {
    let start = from / to;
    // Not the whole circle, because gradients take time, too. What is drawn next hides the edge.
    let path = circle((from - 1.0, to));
    // Slower at the end, like a real one.
    let half = (start + 1.0) / 2.0;
    let weak = opacity * 0.3;
    add(
        svg,
        format_args!(
            r#"<radialGradient id="{name}"><stop offset="{start:.4}" stop-opacity="0"/><stop offset="{start:.4}" stop-opacity="{opacity}"/><stop offset="{half:.4}" stop-opacity="{weak:.3}"/><stop offset="1" stop-opacity="0"/></radialGradient><path d="{path}" transform="translate(0 {down})" fill="url(#{name})"/>"#
        ),
    );
}

fn stroke(line: Line) -> String {
    let Line { colour, opacity, width } = line;
    let colour = hex(colour);
    format!(r#" stroke="{colour}" stroke-opacity="{opacity}" stroke-width="{width}""#)
}

fn hex([red, green, blue]: Rgb) -> String {
    format!("#{red:02x}{green:02x}{blue:02x}")
}

fn add(svg: &mut String, element: std::fmt::Arguments) {
    svg.write_fmt(element).expect("writing to a string cannot fail");
}

/// How a line of text is written.
#[derive(Clone, Copy)]
struct Ink {
    /// Which part of it is at its place: "start", "middle" or "end".
    anchor: &'static str,
    size: f64,
    colour: Rgb,
    /// From 0 to 1.
    opacity: f64,
}

/// How texts are written in a style.
struct Labels {
    scale: f64,
    outline: Option<Rgb>,
}

impl Labels {
    /// Centred text that gets smaller, and is then cut off, to fit into `width`.
    fn add(
        &self,
        svg: &mut String,
        text: &str,
        (x, y): (f64, f64),
        colour: Rgb,
        size: f64,
        width: f64,
    ) {
        const SMALLEST: f64 = 9.0;
        /// Width of an average letter compared with the font size.
        const LETTER: f64 = 0.58;

        let (size, smallest) = (size * self.scale, SMALLEST * self.scale);
        let most = ((width / (smallest * LETTER)) as usize).max(1);
        let mut letters = shown(text);
        if letters.len() > most {
            letters.truncate(most.saturating_sub(1));
            letters.push('…');
        }
        if letters.is_empty() {
            return;
        }
        let size = size.min(width / (letters.len() as f64 * LETTER)).max(smallest);
        let ink = Ink { anchor: "middle", size, colour, opacity: 1.0 };
        self.write(svg, &letters, (x, y), ink);
    }

    /// Writes it as it is, however wide that is.
    fn write(&self, svg: &mut String, letters: &[char], (x, y): (f64, f64), ink: Ink) {
        let Ink { anchor, size, colour, opacity } = ink;
        // `dominant-baseline` is not supported everywhere, so move the baseline instead.
        let y = y + size * 0.35;
        let text: String = letters.iter().copied().map(escape).collect();
        let colour = hex(colour);
        let opacity = match opacity {
            1.0 => String::new(),
            opacity => format!(r#" fill-opacity="{opacity}""#),
        };
        let outline = self.outline.map_or(String::new(), |outline| {
            let (outline, width) = (hex(outline), OUTLINE * 2.0);
            format!(
                r#" stroke="{outline}" stroke-width="{width}" stroke-linejoin="round" paint-order="stroke""#
            )
        });
        add(
            svg,
            format_args!(
                r#"<text x="{x:.2}" y="{y:.2}" font-family="sans-serif" font-size="{size:.2}" text-anchor="{anchor}" fill="{colour}"{opacity}{outline}>{text}</text>"#
            ),
        );
    }
}

/// The letters of a text that can be shown in one line.
fn shown(text: &str) -> Vec<char> {
    let letters =
        text.trim().chars().map(|letter| if letter.is_whitespace() { ' ' } else { letter });
    letters.filter(|letter| is_allowed(*letter)).collect()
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
fn on_ring(index: usize, count: usize, look: &Look) -> (f64, f64) {
    point((index as f64 + 0.5) / count as f64, look.icons)
}

fn icon_size(slices: usize) -> f64 {
    (TAU * RING_MIDDLE / slices as f64 * 0.7).min(24.0)
}

/// A point on the circle, with the part of the circle counted clockwise from the top.
fn point(part: f64, radius: f64) -> (f64, f64) {
    let (sin, cos) = (part * TAU).sin_cos();
    (MIDDLE + radius * sin, MIDDLE - radius * cos)
}

/// The outline of a piece of the ring between two radii. Half of the `gap` to the next one is
/// left out at both ends.
fn segment(from: f64, to: f64, (inner, outer): (f64, f64), gap: f64) -> String {
    let large = u8::from(to - from > 0.5);
    let ends = |radius: f64| {
        let cut = (gap / 2.0 / radius).asin() / TAU;
        [point(from + cut, radius), point(to - cut, radius)]
    };
    let ([(ax, ay), (bx, by)], [(dx, dy), (cx, cy)]) = (ends(outer), ends(inner));
    format!(
        "M{ax:.3} {ay:.3}A{outer} {outer} 0 {large} 1 {bx:.3} {by:.3}\
         L{cx:.3} {cy:.3}A{inner} {inner} 0 {large} 0 {dx:.3} {dy:.3}Z"
    )
}

/// The whole ring, without a line from one edge to the other.
fn circle((inner, outer): (f64, f64)) -> String {
    // In two arcs, because one cannot end where it starts.
    let edge = |radius: f64, direction: u8| {
        let ((ax, ay), (bx, by)) = (point(0.0, radius), point(0.5, radius));
        format!(
            "M{ax:.3} {ay:.3}A{radius} {radius} 0 0 {direction} {bx:.3} {by:.3}\
             A{radius} {radius} 0 0 {direction} {ax:.3} {ay:.3}Z"
        )
    };
    edge(outer, 1) + &edge(inner, 0)
}

/// A line along a circle.
fn arc(from: f64, to: f64, radius: f64) -> String {
    let ((ax, ay), (bx, by)) = (point(from, radius), point(to, radius));
    format!("M{ax:.3} {ay:.3}A{radius} {radius} 0 0 1 {bx:.3} {by:.3}")
}

/// The area of a dial of that size as rectangles: left, top, width and height, in points.
pub fn strips(size: u32) -> Vec<[i32; 4]> {
    const HEIGHT: i32 = 4;

    let middle = f64::from(size) / 2.0;
    let radius = RADIUS * f64::from(size) / SIZE;
    let strip = |top: i32| {
        let distance = f64::from(top) + f64::from(HEIGHT) / 2.0 - middle;
        let half = (radius * radius - distance * distance).max(0.0).sqrt().round() as i32;
        let left = middle.round() as i32 - half;
        (half > 0).then_some([left, top, 2 * half, HEIGHT])
    };
    (0..size as i32).step_by(HEIGHT as usize).filter_map(strip).collect()
}

/// The area that takes the mouse, for a dial that is `side` pixels wide, as a picture that nobody
/// can see: black with the smallest opacity.
pub fn mouse_area(side: u32) -> Pixmap {
    let mut picture = new_pixmap(side);
    let width = picture.width();
    let (middle, radius) = (f64::from(width) / 2.0, f64::from(width) * RADIUS / SIZE);
    let faint = PremultipliedColorU8::from_rgba(0, 0, 0, 1).expect("black is always valid");
    for (index, pixel) in (0..).zip(picture.pixels_mut()) {
        let from_middle = |index: u32| f64::from(index) + 0.5 - middle;
        let (x, y) = (from_middle(index % width), from_middle(index / width));
        if x.hypot(y) <= radius {
            *pixel = faint;
        }
    }
    picture
}

#[cfg(test)]
mod tests {
    use std::io;

    use odial::config::{Size, Style};
    use odial::scheme::Scheme;

    use super::*;
    use crate::message::parse;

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

    /// A sum of what is drawn for some views, which stays the same as long as they do. It is made
    /// by hand, because that of the standard library may change.
    fn sum(look: &Look) -> u64 {
        let menu = |selected: &str| {
            format!(
                r#"{{"enabled":true,"titles":["Scroll","Volume","Volume of a <player>",null],"icons":[],"selected":{selected}}}"#
            )
        };
        let function = |title: &str, value: &str| {
            format!(r#"{{"enabled":true,"title":"{title}","value":{value},"unit":"%"}}"#)
        };
        let views = [
            menu("null"),
            menu("1"),
            menu("2"),
            menu("3"),
            function("Volume", "null"),
            function("Volume", r#""40""#),
            function("A title that is too long for the centre", r#""100""#),
            r#"{"enabled":true,"input":"center","value":1,"title":"Volume"}"#.into(),
        ];
        views.iter().fold(0xcbf2_9ce4_8422_2325, |sum, view| {
            let view = parse(view.as_bytes()).unwrap().view;
            // Not measured, so that the fonts of the computer do not matter.
            let svg = svg(&view, look, &[true, false, false, false], |_| Some(50.0));
            svg.bytes()
                .fold(sum, |sum, byte| (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3))
        })
    }

    /// The numbers are from the version before the centre could name keys, except that a value is in
    /// the middle since then. If the dial is meant to look different, take the new ones from the
    /// message of this test.
    #[test]
    fn without_keys_the_dial_looks_as_before_there_were_any() {
        let sums = Style::ALL.map(|style| {
            let look = |size| Look::of(style, size, || Some(Scheme::BREEZE_DARK));
            Size::ALL.map(|size| sum(&look(size)))
        });
        let before = [
            [0x7212_42f2_c9f8_63cb, 0x1f7f_bddb_1566_b883],
            [0x63c3_2113_ad5a_164a, 0x941d_a4b8_435a_1093],
            // The colours of the desktop, by both names
            [0x1c96_2c71_3507_9451, 0xd26f_beab_cb03_9d59],
            [0x1c96_2c71_3507_9451, 0xd26f_beab_cb03_9d59],
            [0x38d9_3cc5_1c1f_ac77, 0xe71b_7e30_4467_7c6d],
            [0xc2c9_9a45_e001_8e0a, 0x3b67_364b_f4f4_2201],
        ];
        assert_eq!(sums, before, "{sums:#x?}");
    }
}
