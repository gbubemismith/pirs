//! Small string helpers shared by tools and the display.

/// Returns the longest prefix of `text` that is at most `max_bytes` long and
/// ends on a UTF-8 character boundary.
///
/// Slicing or truncating a `str` at an arbitrary byte index panics when that
/// index falls inside a multi-byte character, so every byte-limited cut goes
/// through this function.
pub fn prefix_within(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

#[cfg(test)]
mod tests {
    use super::prefix_within;

    #[test]
    fn short_text_is_returned_whole() {
        assert_eq!(prefix_within("hello", 10), "hello");
    }

    #[test]
    fn ascii_text_is_cut_at_the_limit() {
        assert_eq!(prefix_within("hello world", 5), "hello");
    }

    #[test]
    fn cut_inside_a_multibyte_character_backs_off_to_its_start() {
        // "é" is 2 bytes, so a 2-byte limit would split it after "a".
        let prefix = prefix_within("aé", 2);
        assert_eq!(prefix, "a", "the cut must not split the 2-byte 'é'");
    }

    #[test]
    fn cut_inside_an_emoji_backs_off_to_its_start() {
        // "🦀" is 4 bytes; any limit from 1 to 3 lands inside it.
        for limit in 1..4 {
            assert_eq!(
                prefix_within("🦀", limit),
                "",
                "limit {limit} falls inside the 4-byte emoji, so nothing fits"
            );
        }
    }
}
