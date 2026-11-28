//! Non-Latin keyboard layout handling for modified terminal key events.
//!
//! Terminals report a chord like Ctrl+V typed on a Korean 2-Set or Thai
//! Kedmanee layout as Ctrl+<layout character>. crossterm drops the kitty
//! protocol's base-layout key, so shortcuts are folded back to the US-QWERTY
//! letter on the same physical key here.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Fold a modified Korean jamo or Thai character to the Latin letter on the
/// same physical key. Unmodified input remains unchanged.
pub fn normalize_key_event(mut key: KeyEvent) -> KeyEvent {
    let chord = KeyModifiers::CONTROL
        | KeyModifiers::ALT
        | KeyModifiers::SUPER
        | KeyModifiers::META
        | KeyModifiers::HYPER;
    if key.modifiers.intersects(chord)
        && let KeyCode::Char(c) = key.code
        && let Some(latin) = dubeolsik_jamo_to_latin(c).or_else(|| kedmanee_to_latin(c))
    {
        key.code = KeyCode::Char(latin);
    }
    key
}

/// Map a Thai Kedmanee character to the US-QWERTY letter on the same physical
/// key. Covers the letter keys only: unshifted, plus shifted keys that produce
/// a Thai letter.
fn kedmanee_to_latin(ch: char) -> Option<char> {
    Some(match ch {
        'ๆ' => 'q',
        'ไ' => 'w',
        'ำ' => 'e',
        'พ' => 'r',
        'ะ' => 't',
        '\u{0E31}' => 'y',
        '\u{0E35}' => 'u',
        'ร' => 'i',
        'น' => 'o',
        'ย' => 'p',
        'ฟ' => 'a',
        'ห' => 's',
        'ก' => 'd',
        'ด' => 'f',
        'เ' => 'g',
        '\u{0E49}' => 'h',
        '\u{0E48}' => 'j',
        'า' => 'k',
        'ส' => 'l',
        'ผ' => 'z',
        'ป' => 'x',
        'แ' => 'c',
        'อ' => 'v',
        '\u{0E34}' => 'b',
        '\u{0E37}' => 'n',
        'ท' => 'm',
        'ฎ' => 'E',
        'ฑ' => 'R',
        'ธ' => 'T',
        'ณ' => 'I',
        'ญ' => 'P',
        'ฤ' => 'A',
        'ฆ' => 'S',
        'ฏ' => 'D',
        'โ' => 'F',
        'ฌ' => 'G',
        'ษ' => 'K',
        'ศ' => 'L',
        'ฉ' => 'C',
        'ฮ' => 'V',
        _ => return None,
    })
}

/// Map a Korean 2-Set jamo to the US-QWERTY letter on the same physical key.
fn dubeolsik_jamo_to_latin(ch: char) -> Option<char> {
    Some(match ch {
        'ㅂ' => 'q',
        'ㅈ' => 'w',
        'ㄷ' => 'e',
        'ㄱ' => 'r',
        'ㅅ' => 't',
        'ㅛ' => 'y',
        'ㅕ' => 'u',
        'ㅑ' => 'i',
        'ㅐ' => 'o',
        'ㅔ' => 'p',
        'ㅁ' => 'a',
        'ㄴ' => 's',
        'ㅇ' => 'd',
        'ㄹ' => 'f',
        'ㅎ' => 'g',
        'ㅗ' => 'h',
        'ㅓ' => 'j',
        'ㅏ' => 'k',
        'ㅣ' => 'l',
        'ㅋ' => 'z',
        'ㅌ' => 'x',
        'ㅊ' => 'c',
        'ㅍ' => 'v',
        'ㅠ' => 'b',
        'ㅜ' => 'n',
        'ㅡ' => 'm',
        'ㅃ' => 'Q',
        'ㅉ' => 'W',
        'ㄸ' => 'E',
        'ㄲ' => 'R',
        'ㅆ' => 'T',
        'ㅒ' => 'O',
        'ㅖ' => 'P',
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dubeolsik_jamo_map_to_their_physical_latin_keys() {
        let row = "ㅂㅈㄷㄱㅅㅛㅕㅑㅐㅔㅁㄴㅇㄹㅎㅗㅓㅏㅣㅋㅌㅊㅍㅠㅜㅡ";
        let latin: String = row.chars().filter_map(dubeolsik_jamo_to_latin).collect();
        assert_eq!(latin, "qwertyuiopasdfghjklzxcvbnm");
        assert_eq!(dubeolsik_jamo_to_latin('ㅃ'), Some('Q'));
        assert_eq!(dubeolsik_jamo_to_latin('가'), None);
        assert_eq!(dubeolsik_jamo_to_latin('v'), None);
    }

    #[test]
    fn kedmanee_letters_map_to_their_physical_latin_keys() {
        let rows = "ๆไำพะ\u{0E31}\u{0E35}รนยฟหกดเ\u{0E49}\u{0E48}าสผปแอ\u{0E34}\u{0E37}ท";
        let latin: String = rows.chars().filter_map(kedmanee_to_latin).collect();
        assert_eq!(latin, "qwertyuiopasdfghjklzxcvbnm");
        assert_eq!(kedmanee_to_latin('ฮ'), Some('V'));
        assert_eq!(kedmanee_to_latin('v'), None);
    }

    #[test]
    fn thai_ctrl_v_becomes_ctrl_v_but_plain_thai_still_types() {
        let ctrl = normalize_key_event(KeyEvent::new(KeyCode::Char('อ'), KeyModifiers::CONTROL));
        assert_eq!(ctrl.code, KeyCode::Char('v'));
        assert_eq!(ctrl.modifiers, KeyModifiers::CONTROL);
        let plain = normalize_key_event(KeyEvent::new(KeyCode::Char('อ'), KeyModifiers::NONE));
        assert_eq!(plain.code, KeyCode::Char('อ'));
        let shifted = normalize_key_event(KeyEvent::new(KeyCode::Char('อ'), KeyModifiers::SHIFT));
        assert_eq!(shifted.code, KeyCode::Char('อ'));
    }
}
