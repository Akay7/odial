//! Asks Windows for fonts.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::ptr;

use windows::Win32::Foundation::E_FAIL;
use windows::Win32::Globalization::GetUserDefaultLocaleName;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT_NORMAL, DWRITE_READING_DIRECTION, DWRITE_READING_DIRECTION_LEFT_TO_RIGHT,
    DWriteCreateFactory, IDWriteFactory2, IDWriteFont, IDWriteFontFile, IDWriteLocalFontFileLoader,
    IDWriteNumberSubstitution, IDWriteTextAnalysisSource, IDWriteTextAnalysisSource_Impl,
};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{FOLDERID_Fonts, KF_FLAG_DEFAULT, SHGetKnownFolderPath};
use windows_core::{Interface, OutRef, Result, implement, w};

use crate::fonts::Face;

/// The font of Windows 11, and the one of the versions before, which has more scripts.
const USUAL: [&str; 2] = ["SegUIVar.ttf", "segoeui.ttf"];

/// The longest name of a language that Windows has, with its end.
const LONGEST_LANGUAGE: usize = 85;

/// The font for the letter that is closest to the one of Windows.
pub(crate) fn find(letter: char) -> Option<Face> {
    let folder = folder()?;
    let mut usual = USUAL.iter().map(|name| Face { path: folder.join(name), index: 0 });
    let fits = |face: &Face| face.draws(letter);
    usual.find(fits).or_else(|| named(letter).ok().filter(fits))
}

/// Where the fonts of Windows are.
fn folder() -> Option<PathBuf> {
    // SAFETY: the text belongs to us afterwards, and is given back once.
    unsafe {
        let path = SHGetKnownFolderPath(&FOLDERID_Fonts, KF_FLAG_DEFAULT, None).ok()?;
        let folder = OsString::from_wide(path.as_wide());
        CoTaskMemFree(Some(path.0.cast()));
        Some(folder.into())
    }
}

/// The font that programs of Windows use for the letter if theirs does not have it.
fn named(letter: char) -> Result<Face> {
    let text = Text::new(letter);
    let length = text.letters.len() as u32;
    let text = IDWriteTextAnalysisSource::from(text);
    let (mut covered, mut font, mut scale) = (0, None::<IDWriteFont>, 0.0);
    // SAFETY: everything that is written to lives until the end, and `text` keeps what it lends.
    unsafe {
        let factory: IDWriteFactory2 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
        factory.GetSystemFontFallback()?.MapCharacters(
            &text,
            0,
            length,
            None,
            w!("Segoe UI"),
            DWRITE_FONT_WEIGHT_NORMAL,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            &mut covered,
            &mut font,
            &mut scale,
        )?;
    }
    // It succeeds without one, too.
    file_of(&font.ok_or(E_FAIL)?)
}

fn file_of(font: &IDWriteFont) -> Result<Face> {
    // SAFETY: as above. The key belongs to `file`, and is used while that exists.
    unsafe {
        let face = font.CreateFontFace()?;
        // Several are only for a kind of font from before 2000.
        let (mut count, mut file) = (1, None::<IDWriteFontFile>);
        face.GetFiles(&mut count, Some(&mut file))?;
        let file = file.ok_or(E_FAIL)?;
        // It fails for fonts that are not files.
        let loader: IDWriteLocalFontFileLoader = file.GetLoader()?.cast()?;
        let (mut key, mut size) = (ptr::null_mut(), 0);
        file.GetReferenceKey(&mut key, &mut size)?;
        let length = loader.GetFilePathLengthFromKey(key, size)? as usize;
        let mut path = vec![0; length + 1];
        loader.GetFilePathFromKey(key, size, &mut path)?;
        Ok(Face { path: OsString::from_wide(&path[..length]).into(), index: face.GetIndex() })
    }
}

/// One letter, as DirectWrite wants to be told about a text.
#[implement(IDWriteTextAnalysisSource)]
struct Text {
    letters: Vec<u16>,
    /// Of the user, with a zero at the end. Chinese and Japanese share letters, but not their
    /// shapes.
    language: [u16; LONGEST_LANGUAGE],
}

impl Text {
    fn new(letter: char) -> Self {
        let mut language = [0; LONGEST_LANGUAGE];
        // SAFETY: it writes at most as much as there is room. If it fails, no language is named.
        unsafe { GetUserDefaultLocaleName(&mut language) };
        Self { letters: letter.encode_utf16(&mut [0; 2]).to_vec(), language }
    }
}

/// Windows calls these with places for the answers, and does not keep them longer than `Text`.
impl IDWriteTextAnalysisSource_Impl for Text_Impl {
    fn GetTextAtPosition(&self, from: u32, text: *mut *mut u16, length: *mut u32) -> Result<()> {
        let rest = self.letters.get(from as usize..).filter(|rest| !rest.is_empty());
        let start = rest.map_or(ptr::null(), <[u16]>::as_ptr);
        // SAFETY: see above. Nobody writes into the text.
        unsafe {
            text.write(start.cast_mut());
            length.write(rest.map_or(0, <[u16]>::len) as u32);
        }
        Ok(())
    }

    fn GetTextBeforePosition(&self, to: u32, text: *mut *mut u16, length: *mut u32) -> Result<()> {
        let before = self.letters.get(..to as usize).filter(|before| !before.is_empty());
        let start = before.map_or(ptr::null(), <[u16]>::as_ptr);
        // SAFETY: as in `GetTextAtPosition`.
        unsafe {
            text.write(start.cast_mut());
            length.write(before.map_or(0, <[u16]>::len) as u32);
        }
        Ok(())
    }

    fn GetParagraphReadingDirection(&self) -> DWRITE_READING_DIRECTION {
        DWRITE_READING_DIRECTION_LEFT_TO_RIGHT
    }

    fn GetLocaleName(&self, from: u32, length: *mut u32, name: *mut *mut u16) -> Result<()> {
        // SAFETY: as in `GetTextAtPosition`.
        unsafe {
            length.write((self.letters.len() as u32).saturating_sub(from));
            name.write(self.language.as_ptr().cast_mut());
        }
        Ok(())
    }

    fn GetNumberSubstitution(
        &self,
        from: u32,
        length: *mut u32,
        substitution: OutRef<IDWriteNumberSubstitution>,
    ) -> Result<()> {
        // SAFETY: as in `GetTextAtPosition`.
        unsafe { length.write((self.letters.len() as u32).saturating_sub(from)) };
        substitution.write(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usual_letters_have_the_font_of_windows() {
        for letter in "aÄЖ1%…".chars() {
            let path = find(letter).unwrap_or_else(|| panic!("no font for {letter}")).path;
            let name = path.file_name().unwrap().to_ascii_lowercase();
            assert!(name == "seguivar.ttf" || name == "segoeui.ttf", "{}", path.display());
        }
    }
}
