//! Reading lines and parsing what the player types.

use std::io::{self, BufRead};

use crate::board::{Coord, Orientation, SIZE};

/// Longest line kept; the rest of an overlong line is read and discarded.
const MAX_LINE: usize = 256;

/// Reads one line (without its newline). Returns `None` at end of input.
/// Invalid UTF-8 is replaced rather than treated as an error.
pub fn read_line(input: &mut impl BufRead) -> io::Result<Option<String>> {
    let mut kept = Vec::new();
    let mut read_anything = false;
    loop {
        let buf = match input.fill_buf() {
            Ok(buf) => buf,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        if buf.is_empty() {
            break;
        }
        read_anything = true;
        let newline = buf.iter().position(|&b| b == b'\n');
        let chunk = &buf[..newline.unwrap_or(buf.len())];
        let room = MAX_LINE.saturating_sub(kept.len());
        kept.extend_from_slice(&chunk[..chunk.len().min(room)]);
        let used = newline.map_or(buf.len(), |i| i + 1);
        input.consume(used);
        if newline.is_some() {
            break;
        }
    }
    Ok(read_anything.then(|| String::from_utf8_lossy(&kept).into_owned()))
}

pub fn is_quit(text: &str) -> bool {
    let text = text.trim();
    text.eq_ignore_ascii_case("q") || text.eq_ignore_ascii_case("quitter")
}

/// Parses a coordinate such as `A5` or ` j10 `.
pub fn parse_coord(text: &str) -> Option<Coord> {
    let mut chars = text.trim().chars();
    let letter = chars.next()?.to_ascii_uppercase();
    let digits = chars.as_str();
    if !letter.is_ascii_uppercase()
        || digits.is_empty()
        || digits.len() > 2
        || !digits.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let col = usize::from(letter as u8 - b'A');
    let row: usize = digits.parse().ok()?;
    (col < SIZE && (1..=SIZE).contains(&row)).then(|| Coord { col, row: row - 1 })
}

/// Parses a placement such as `A5 H` or `b2v`: a start cell then `H` or `V`.
pub fn parse_placement(text: &str) -> Option<(Coord, Orientation)> {
    let text = text.trim();
    let last = text.chars().last()?;
    let orientation = match last.to_ascii_uppercase() {
        'H' => Orientation::Horizontal,
        'V' => Orientation::Vertical,
        _ => return None,
    };
    // `last` is ASCII here, so slicing one byte off is safe.
    let coord = parse_coord(&text[..text.len() - 1])?;
    Some((coord, orientation))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(col: usize, row: usize) -> Coord {
        Coord { col, row }
    }

    #[test]
    fn parses_valid_coordinates() {
        assert_eq!(parse_coord("A5"), Some(at(0, 4)));
        assert_eq!(parse_coord("a10"), Some(at(0, 9)));
        assert_eq!(parse_coord("  J1 \r"), Some(at(9, 0)));
        assert_eq!(parse_coord("j10"), Some(at(9, 9)));
        assert_eq!(parse_coord("C07"), Some(at(2, 6)));
    }

    #[test]
    fn rejects_invalid_coordinates() {
        let long = format!("A{}", "9".repeat(500));
        for bad in [
            "", "   ", "A", "5", "A0", "A11", "K5", "Z1", "5A", "é5", "Aé", "A-1", "A+1", "A 5",
            "AA5", "A5x", "🚢5", "A100", &long,
        ] {
            assert_eq!(parse_coord(bad), None, "{bad:?} should be rejected");
        }
    }

    #[test]
    fn parses_placements() {
        assert_eq!(
            parse_placement("A5 H"),
            Some((at(0, 4), Orientation::Horizontal))
        );
        assert_eq!(
            parse_placement(" b10v "),
            Some((at(1, 9), Orientation::Vertical))
        );
        for bad in ["", "A5", "A5 X", "H", "K1 H", "A5 H V", "é5 V"] {
            assert_eq!(parse_placement(bad), None, "{bad:?} should be rejected");
        }
    }

    #[test]
    fn recognises_quit() {
        for quit in ["q", "Q", " quitter ", "QUITTER"] {
            assert!(is_quit(quit));
        }
        assert!(!is_quit("A5"));
        assert!(!is_quit("qu"));
    }

    #[test]
    fn reads_lines_lossily_and_caps_length() {
        let mut data: Vec<u8> = b"A5\r\n\xff\xfe\n".to_vec();
        data.extend(std::iter::repeat_n(b'7', 10_000));
        data.extend_from_slice(b"\nlast");
        let mut input = &data[..];
        assert_eq!(read_line(&mut input).unwrap().as_deref(), Some("A5\r"));
        assert_eq!(
            read_line(&mut input).unwrap().as_deref(),
            Some("\u{FFFD}\u{FFFD}")
        );
        assert_eq!(
            read_line(&mut input).unwrap().map(|l| l.len()),
            Some(MAX_LINE)
        );
        assert_eq!(read_line(&mut input).unwrap().as_deref(), Some("last"));
        assert_eq!(read_line(&mut input).unwrap(), None);
    }
}
