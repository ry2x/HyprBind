use egui::FontData;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

// Limit startup IO for systems with hundreds of installed fallback fonts.
const MAX_FONTS: usize = 5;
const MATCH_FORMAT: &str = "--format=%{file}\t%{index}\n";

fn parse_match(line: &str) -> Option<(PathBuf, u32)> {
    let (path, index) = line.rsplit_once('\t')?;
    Some((path.into(), index.parse().ok()?))
}

fn read_face(path: &Path, index: u32) -> Option<FontData> {
    if !path.is_file() {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    // epaint panics on invalid data. Validate with its parser before registration.
    ab_glyph::FontRef::try_from_slice_and_index(&bytes, index).ok()?;
    let mut data = FontData::from_owned(bytes);
    data.index = index;
    Some(data)
}

pub fn resolve(family: &str) -> Vec<FontData> {
    let family = family.trim();
    let path = Path::new(family);
    let mut fonts = Vec::new();
    if let Some(data) = read_face(path, 0) {
        fonts.push(data);
    }
    let pattern = if family.is_empty() || path.is_absolute() || path.is_file() {
        "sans-serif"
    } else {
        family
    };
    // -s includes the best match first, followed by fontconfig's fallback order.
    if let Ok(output) = Command::new("fc-match")
        .args(["-s", MATCH_FORMAT, "--", pattern])
        .output()
        && output.status.success()
    {
        for (file, index) in String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(parse_match)
        {
            if file == path && index == 0 {
                continue;
            }
            if let Some(data) = read_face(&file, index) {
                fonts.push(data);
                if fonts.len() == MAX_FONTS {
                    break;
                }
            }
        }
    }
    // egui's default_fonts feature embeds four fonts. If fontconfig is
    // unavailable, try common Linux system fonts directly instead.
    if fonts.is_empty() {
        let fallback = [
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/ubuntu/Ubuntu-R.ttf",
        ]
        .into_iter()
        .find_map(|name| read_face(Path::new(name), 0));
        fonts.extend(fallback);
    }
    fonts
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_ttc_index_and_skips_invalid_faces() -> std::io::Result<()> {
        assert_eq!(
            parse_match("/fonts/Noto CJK.ttc\t2"),
            Some(("/fonts/Noto CJK.ttc".into(), 2))
        );
        assert!(parse_match("invalid\tindex").is_none());
        let file = tempfile::NamedTempFile::new()?;
        fs::write(file.path(), b"not a font")?;
        assert!(read_face(file.path(), 0).is_none());
        Ok(())
    }
}
