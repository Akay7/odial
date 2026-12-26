//! The keys in the centre of the dial. They say how to use a function without opening it.

use super::{CENTRE_RADIUS, Ink, Labels, MIDDLE, SIZE, TITLE_ABOVE, add, hex, shown};
use crate::look::Look;

// Sizes for a style with a `text_scale` of 1

/// "Hold and turn", "or hold", and what is printed on a key.
const WORDS: f64 = 11.0;
/// Titles in the list, which get smaller to have room.
const TITLE: f64 = 13.0;
/// About that of the other texts, but "Undo and redo" fits. In the compact size, that would be too
/// small on the screen, so there it is this in points.
const SMALLEST_TITLE: f64 = 8.8;
const SMALLEST_TITLE_IN_POINTS: f64 = 6.75;
/// Width and height of a key, and how round its corners are.
const KEY: (f64, f64) = (36.0, 17.0);
const ROUND: f64 = 4.0;
/// Between a key and the text beside it.
const SPACE: f64 = 6.0;
/// From one line of the list to the next, and from "Hold and turn" to the first one.
const LINE: f64 = 22.0;
const HEADING: f64 = 25.0;
/// From the title of a function to the middle of its key below, if there is no value.
const BELOW: f64 = 25.0;

/// As much as this can be larger in a style with larger texts. More would reach the mark of `dusk`.
const LARGEST: f64 = 1.15;
/// "Hold and turn" is never smaller than this on the screen, in points. The list grows for it, but
/// not with the texts of a style, because titles need the room.
const SMALLEST_WORDS: f64 = 8.0;
/// The list is not higher than this, or it has no "Hold and turn". Nothing in it is further from
/// the middle of the dial than the other one.
const HIGHEST: f64 = 84.0;
const FURTHEST: f64 = CENTRE_RADIUS - 4.0;
/// More would only be keys of a later version, and have no room.
const MOST: usize = 3;
/// More letters of a title never have room, and measuring them would take time.
const LETTERS: usize = 40;

/// Draws keys in one picture.
pub struct Keys<'l> {
    look: &'l Look,
    scale: f64,
}

impl<'l> Keys<'l> {
    pub fn new(look: &'l Look) -> Self {
        Self { look, scale: look.text_scale.min(LARGEST) }
    }

    /// The keys with the titles of their functions, below "Hold and turn". Like
    /// the others, tells how far up and down from the middle that is. `text_width` measures SVG
    /// texts.
    pub fn list(
        &self,
        svg: &mut String,
        keys: &[(String, String)],
        text_width: impl Fn(&str) -> Option<f64>,
    ) -> (f64, f64) {
        let keys = &keys[..keys.len().min(MOST)];
        let lines = LINE * keys.len().saturating_sub(1) as f64;
        let in_points = |size: f64| size * SIZE / f64::from(self.look.size);
        let scale = (in_points(SMALLEST_WORDS) / WORDS).max(1.0);
        let smallest = SMALLEST_TITLE.max(in_points(SMALLEST_TITLE_IN_POINTS));
        let list = Self { look: self.look, scale };
        // From the middle of the first key to the top.
        let with_heading = HEADING + WORDS / 2.0;
        let height = |above: f64| (above + lines + KEY.1 / 2.0) * scale;
        let has_heading = height(with_heading) <= HIGHEST;
        let above = if has_heading { with_heading } else { KEY.1 / 2.0 };

        let half = height(above) / 2.0;
        let first = MIDDLE - half + above * scale;
        if has_heading {
            list.words(svg, "Hold and turn", (MIDDLE, first - HEADING * scale), "middle");
        }
        // Where the last line ends, the centre is as narrow as at the top.
        let widest = 2.0 * (FURTHEST * FURTHEST - half * half).sqrt();
        let beside = (KEY.0 + SPACE) * scale;
        let titles = Titles::fit(&list, keys, widest - beside, smallest, text_width);
        let left = MIDDLE - (titles.width + beside) / 2.0;
        // All keys are one below the other, as in the menus of programs.
        let key_x = left + titles.width + beside - KEY.0 * scale / 2.0;
        for (index, ((key, _), title)) in keys.iter().zip(&titles.texts).enumerate() {
            let y = first + LINE * scale * index as f64;
            list.labels().write(svg, title, (left, y), Titles::ink(&list, titles.size));
            list.key(svg, key, (key_x, y));
        }
        (half, half)
    }

    /// Below the title of a selected function.
    pub fn or_hold(&self, svg: &mut String, key: &str) -> (f64, f64) {
        let y = BELOW * self.scale;
        let beside = SPACE / 2.0 * self.scale;
        // They end at the key, however wide the font is.
        self.words(svg, "or hold", (MIDDLE - beside, MIDDLE + y), "end");
        self.key(svg, key, (MIDDLE + beside + KEY.0 * self.scale / 2.0, MIDDLE + y));
        (0.0, y + KEY.1 * self.scale / 2.0)
    }

    /// Below the title of a function that a held key uses, and below its value.
    pub fn held(&self, svg: &mut String, key: &str, has_value: bool) -> (f64, f64) {
        let half = KEY.1 * self.scale / 2.0;
        // As far below the value as the title is above it.
        let end_of_title = TITLE_ABOVE - super::TITLE * self.look.text_scale * 0.35;
        let y = if has_value { end_of_title + half } else { BELOW * self.scale };
        self.key(svg, key, (MIDDLE, MIDDLE + y));
        (0.0, y + half)
    }

    /// Like on a keyboard, with its middle there.
    fn key(&self, svg: &mut String, name: &str, (x, y): (f64, f64)) {
        let (width, height, round) = (KEY.0 * self.scale, KEY.1 * self.scale, ROUND * self.scale);
        let (left, top) = (x - width / 2.0, y - height / 2.0);
        let (colour, filling) = (hex(self.look.title), self.look.key_filling());
        add(
            svg,
            format_args!(
                r#"<rect x="{left:.2}" y="{top:.2}" width="{width:.2}" height="{height:.2}" rx="{round:.2}" fill="{colour}" fill-opacity="{filling}" stroke="{colour}" stroke-opacity="0.6"/>"#
            ),
        );
        // It may reach the line, because letters are narrower than `add` expects.
        self.labels().add(svg, name, (x, y), self.look.title, WORDS, width);
    }

    fn words(&self, svg: &mut String, text: &str, place: (f64, f64), anchor: &'static str) {
        let (size, opacity) = (WORDS * self.scale, self.look.words());
        let ink = Ink { anchor, size, colour: self.look.title, opacity };
        self.labels().write(svg, &shown(text), place, ink);
    }

    fn labels(&self) -> Labels {
        Labels { scale: self.scale, outline: self.look.outline }
    }
}

/// The titles of the list, which start at the same place and have the same size.
struct Titles {
    texts: Vec<Vec<char>>,
    size: f64,
    /// Of the widest one.
    width: f64,
}

impl Titles {
    /// Makes them smaller, down to a size, and then shorter, until they are not wider than `most`.
    fn fit(
        keys: &Keys,
        named: &[(String, String)],
        most: f64,
        smallest: f64,
        text_width: impl Fn(&str) -> Option<f64>,
    ) -> Self {
        let measure = |text: &[char], size: f64| {
            let mut svg = String::new();
            keys.labels().write(&mut svg, text, (0.0, 0.0), Self::ink(keys, size));
            text_width(&svg).unwrap_or_default()
        };
        let largest = TITLE * keys.scale;
        let titles = named.iter().map(|(_, title)| cut(shown(title), LETTERS));
        let mut titles: Vec<_> = titles
            .map(|title| {
                let width = measure(&title, largest);
                (title, width)
            })
            .collect();
        let widest = titles.iter().map(|(_, width)| *width).fold(0.0, f64::max);
        let size = (largest * most / widest).clamp(smallest, largest);
        for (title, width) in &mut titles {
            *width *= size / largest;
            // Not for what is only a rounding error, after they got just as small as needed.
            while *width > most + 0.1 && title.len() > 1 {
                let fitting = (title.len() as f64 * most / *width) as usize;
                let fitting = fitting.clamp(1, title.len() - 1);
                *title = cut(std::mem::take(title), fitting);
                *width = measure(title, size);
            }
        }
        let width = titles.iter().map(|(_, width)| *width).fold(0.0, f64::max);
        Self { texts: titles.into_iter().map(|(title, _)| title).collect(), size, width }
    }

    fn ink(keys: &Keys, size: f64) -> Ink {
        Ink { anchor: "start", size, colour: keys.look.title, opacity: 1.0 }
    }
}

/// So many letters at most, and "…" as the last one if something is missing.
fn cut(mut text: Vec<char>, most: usize) -> Vec<char> {
    if text.len() > most {
        text.truncate(most.saturating_sub(1));
        while text.last() == Some(&' ') {
            text.pop();
        }
        text.push('…');
    }
    text
}

#[cfg(test)]
mod tests {
    use odial::config::{Size, Style};
    use odial::scheme::Scheme;

    use super::super::svg;
    use super::*;
    use crate::message::parse;

    #[derive(Debug)]
    struct Text {
        text: String,
        anchor: String,
        x: f64,
        y: f64,
        size: f64,
    }

    fn elements<'s>(svg: &'s str, start: &'s str) -> impl Iterator<Item = &'s str> {
        svg.split(start).skip(1)
    }

    fn attribute<'s>(element: &'s str, name: &str) -> &'s str {
        let (_, rest) = element.split_once(&format!(r#" {name}=""#)).unwrap();
        rest.split_once('"').unwrap().0
    }

    fn texts(svg: &str) -> Vec<Text> {
        let read = |element: &str| {
            let (_, text) = element.split_once("</text>").unwrap().0.rsplit_once('>').unwrap();
            let number = |name| attribute(element, name).parse::<f64>().unwrap();
            let (x, y, size) = (number("x"), number("y"), number("font-size"));
            let anchor = attribute(element, "text-anchor").into();
            Text { text: text.into(), anchor, x, y: y - size * 0.35, size }
        };
        elements(svg, "<text").map(read).collect()
    }

    /// Width of everything there, as if every letter was half as wide as it is high. So the fonts
    /// of the computer do not matter.
    fn width(svg: &str) -> Option<f64> {
        let text = |text: Text| {
            let width = text.text.chars().count() as f64 * text.size / 2.0;
            let before = match text.anchor.as_str() {
                "start" => 0.0,
                "middle" => width / 2.0,
                _ => width,
            };
            (text.x - before, text.x - before + width)
        };
        let keys = elements(svg, "<rect");
        let keys = keys.map(|key| {
            let [x, width] =
                ["x", "width"].map(|name| attribute(key, name).parse::<f64>().unwrap());
            (x, x + width)
        });
        let all = texts(svg).into_iter().map(text).chain(keys);
        let (left, right) = all.reduce(|one, other| (one.0.min(other.0), one.1.max(other.1)))?;
        Some(right - left)
    }

    /// The picture for a message with these parts, in all styles and both sizes.
    fn pictures(parts: &str) -> Vec<(Look, String)> {
        let view = parse(format!(r#"{{"enabled":true,{parts}}}"#).as_bytes()).unwrap().view;
        let looks = Style::ALL.into_iter().flat_map(|style| {
            Size::ALL.map(|size| Look::of(style, size, || Some(Scheme::BREEZE_DARK)))
        });
        looks
            .map(|look| {
                let svg = svg(&view, &look, &[true; 4], width);
                (look, svg)
            })
            .collect()
    }

    fn menu(keys: &str) -> Vec<(Look, String)> {
        pictures(&format!(r#""titles":["Volume","Undo"],"icons":[],"selected":null,"keys":{keys}"#))
    }

    fn words(texts: &[Text]) -> Vec<&str> {
        texts.iter().map(|text| text.text.as_str()).collect()
    }

    #[test]
    fn a_menu_lists_the_keys_in_their_order() {
        for (_, svg) in menu(r#"[["Shift","Volume"],["Alt","A & B"]]"#) {
            let texts = texts(&svg);
            let expected = ["Hold and turn", "Volume", "Shift", "A &amp; B", "Alt"];
            assert_eq!(words(&texts), expected);
            let [above, volume, shift, other, alt] = &texts[..] else { unreachable!() };
            assert!(above.y < shift.y && shift.y < alt.y, "{texts:?}");
            for (title, key) in [(volume, shift), (other, alt)] {
                assert!((key.y - title.y).abs() < 0.1 && title.x < key.x, "{texts:?}");
                assert_eq!((title.x, title.size), (volume.x, volume.size));
                assert_eq!((key.x, key.size), (shift.x, shift.size), "one below the other");
            }
        }
    }

    #[test]
    fn a_selected_function_has_its_key_below() {
        let parts = r#""titles":["Volume"],"icons":[],"selected":0,"key":"Ctrl""#;
        for (_, svg) in pictures(parts) {
            let texts = texts(&svg);
            assert_eq!(words(&texts), ["Volume", "or hold", "Ctrl"]);
            assert!(texts[0].y + 15.0 < texts[1].y, "{texts:?}");
            assert!((texts[1].y - texts[2].y).abs() < 0.1 && texts[1].x < texts[2].x, "{texts:?}");
        }
    }

    #[test]
    fn a_function_has_the_key_that_is_held_at_the_bottom() {
        for value in ["", r#""value":"40","unit":"%","#] {
            for (_, svg) in pictures(&format!(r#""title":"Volume",{value}"key":"Alt""#)) {
                let mut texts = texts(&svg);
                texts.sort_by(|one, other| one.y.total_cmp(&other.y));
                let expected = if value.is_empty() {
                    vec!["Volume", "Alt"]
                } else {
                    vec!["Volume", "40%", "Alt"]
                };
                assert_eq!(words(&texts), expected);
                let [.., last, key] = &texts[..] else { unreachable!() };
                let height: f64 =
                    attribute(elements(&svg, "<rect").last().unwrap(), "height").parse().unwrap();
                let free = key.y - height / 2.0 - (last.y + last.size * 0.35);
                assert!((9.0..17.0).contains(&free), "{free} between {last:?} and {key:?}");
                if let [title, value, _] = &texts[..] {
                    let above = value.y - title.y - (value.size + title.size) * 0.35;
                    assert!((above - free).abs() < 0.1, "{above} above and {free} below");
                }
                let corner = (KEY.0 / 2.0).hypot(key.y + height / 2.0 - MIDDLE);
                assert!(corner < CENTRE_RADIUS - 6.0, "{corner}");
            }
        }
    }

    #[test]
    fn long_titles_are_shortened_and_the_keys_stay() {
        let (long, longer) = ("Move to the next window on this computer", "x".repeat(1000));
        let keys = format!(r#"[["Shift","{long}"],["Ctrl","Undo"],["Alt","{longer}"]]"#);
        for (look, svg) in menu(&keys) {
            let mut texts = texts(&svg);
            let has_heading = texts[0].text == "Hold and turn";
            assert_eq!(has_heading, look.size > 200, "only the compact size has no room for it");
            if has_heading {
                texts.remove(0);
            }
            assert_eq!([&texts[1], &texts[3], &texts[5]].map(|key| &key.text), KEYS);
            let titles = [&texts[0], &texts[2], &texts[4]];
            assert!(titles[0].text.starts_with("Move to"), "{titles:?}");
            assert!(titles[2].text.starts_with("xxxxxxx"), "{titles:?}");
            assert_eq!(titles[1].text, "Undo");
            assert!(titles.iter().all(|title| title.size == titles[0].size), "{titles:?}");
            for (title, is_cut) in titles.into_iter().zip([true, false, true]) {
                assert_eq!(title.text.ends_with('…'), is_cut, "{title:?}");
                let end = title.x + title.text.chars().count() as f64 * title.size / 2.0 - MIDDLE;
                assert!(end.hypot(title.y - MIDDLE) < CENTRE_RADIUS, "{end}: {title:?}");
            }
        }
    }

    const KEYS: [&str; 3] = ["Shift", "Ctrl", "Alt"];

    #[test]
    fn a_third_key_does_not_make_the_letters_smaller() {
        let two = menu(r#"[["Shift","Volume"],["Ctrl","Undo"]]"#);
        let three = menu(r#"[["Shift","Volume"],["Ctrl","Undo"],["Alt","Tabs"]]"#);
        for ((look, two), (_, three)) in two.iter().zip(&three) {
            let sizes = [two, three].map(|svg| {
                let texts = texts(svg);
                let size = |name| texts.iter().find(|text| text.text == name).unwrap().size;
                ["Shift", "Volume"].map(size)
            });
            assert_eq!(sizes[0], sizes[1], "{}", look.size);
        }
    }

    #[test]
    fn titles_get_smaller_before_they_are_shortened() {
        let size = |title: &str| {
            let texts = texts(&menu(&format!(r#"[["Shift","{title}"]]"#))[0].1);
            assert_eq!(texts[1].text, title);
            texts[1].size
        };
        assert!((size("Volume") - TITLE).abs() < 0.1);
        assert!((SMALLEST_TITLE..TITLE - 1.0).contains(&size("Vertical scroll")));
    }

    #[test]
    fn a_title_is_as_long_in_one_style_as_in_the_others() {
        let all = menu(r#"[["Shift","Volume"],["Ctrl","Undo and redo"],["Alt","Tabs"]]"#);
        for (look, svg) in all {
            let texts = texts(&svg);
            assert!(words(&texts).contains(&"Undo and redo"), "{}: {texts:?}", look.size);
        }
    }

    #[test]
    fn no_text_beside_a_key_is_too_small() {
        for (look, svg) in menu(r#"[["Shift","Vertical scrolling"],["Ctrl","x"],["Alt","x"]]"#) {
            let texts = texts(&svg);
            assert!(texts.len() >= 6, "{texts:?}");
            for text in texts {
                let points = text.size * f64::from(look.size) / SIZE;
                assert!(points > 6.5, "{points:.1}: {text:?}");
            }
        }
    }

    #[test]
    fn a_label_behind_keys_has_its_round_corners_in_the_centre() {
        let mut widest = 0.0_f64;
        for letters in 1..30 {
            let title = "x".repeat(letters);
            let list = |count| {
                let keys = vec![format!(r#"["Alt","{title}"]"#); count].join(",");
                menu(&format!("[{keys}]"))
            };
            let used =
                |value| pictures(&format!(r#""title":"{title}",{value}"unit":"%","key":"Alt""#));
            let value = r#""value":"40","#;
            let no_key = pictures(&format!(r#""title":"{title}",{value}"unit":"%""#));
            let all = [list(1), list(2), list(3), used(""), used(value), no_key];
            for (_, svg) in all.into_iter().flatten() {
                let is_label = |rect: &&str| !rect.split_once('>').unwrap().0.contains("stroke=");
                let Some(label) = elements(&svg, "<rect").find(is_label) else { continue };
                let [x, y, height, round] = ["x", "y", "height", "rx"]
                    .map(|name| attribute(label, name).parse::<f64>().unwrap());
                let (left, top, bottom) = (MIDDLE - x, MIDDLE - y, y + height - MIDDLE);
                widest = widest.max((left - round).hypot(top.max(bottom) - round) + round);
            }
        }
        assert!((60.0..CENTRE_RADIUS + 0.5).contains(&widest), "{widest}");
    }

    #[test]
    fn keys_are_only_listed_while_nothing_is_selected() {
        let parts = r#""titles":["Volume"],"icons":[],"selected":0,"keys":[["Shift","Volume"]]"#;
        for (_, svg) in pictures(parts) {
            assert_eq!(words(&texts(&svg)), ["Volume"]);
        }
    }

    #[test]
    fn more_keys_than_there_are_do_not_matter() {
        let all = r#"["Shift","a"],["Ctrl","b"],["Alt","c"]"#;
        for ((_, three), (_, more)) in
            menu(&format!("[{all}]")).iter().zip(menu(&format!("[{all},{all},{all}]")))
        {
            assert_eq!(*three, more);
        }
    }

    #[test]
    fn keys_are_drawn_even_if_nothing_can_be_measured() {
        let view =
            r#"{"enabled":true,"titles":[],"icons":[],"selected":null,"keys":[["Alt","x"]]}"#;
        let view = parse(view.as_bytes()).unwrap().view;
        let look = Look::of(Style::Minimal, Size::Normal, || None);
        assert_eq!(words(&texts(&svg(&view, &look, &[], |_| None))), ["Hold and turn", "x", "Alt"]);
    }
}
