//! Text shaping: how wide each character is in its context, which way it
//! runs, and where a line may break.
//!
//! By default a character has the width of its glyph in the bundled fonts,
//! which is enough for Latin, Greek and Cyrillic. Other scripts join letters,
//! stack marks, run from right to left or need a font that is not bundled.
//! An editor whose UI framework shapes text gives the core a [`Shaper`]
//! ([`crate::Fonts::with_shaper`]), so that both agree on every position.

use crate::fonts::Face;
use std::fmt::Debug;
use std::sync::Arc;

/// What a character takes up in its paragraph.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShapedChar {
    /// Width in pixels. Of several characters that form one unit, the first
    /// has all of it.
    pub width: f32,
    /// Bidirectional embedding level: odd runs from right to left.
    pub level: u8,
    /// Whether a line may break after the character.
    pub break_after: bool,
    /// Whether the caret may stand before the character, which it may not
    /// between a letter and its accent.
    pub caret: bool,
}

/// Shapes text with the fonts that the UI draws it with.
pub trait Shaper: Debug + Send + Sync {
    /// Shapes one paragraph without line breaks. `faces` has the face of each
    /// character; so has the result. It is asked again for every layout, so
    /// it should remember its answers.
    fn shape(&self, text: &[char], faces: &[Face], size: f32) -> Arc<Vec<ShapedChar>>;
}

/// Whether the first letter of the text belongs to a right-to-left script.
pub fn is_rtl(text: &[char]) -> bool {
    text.iter()
        .find(|c| c.is_alphabetic())
        .is_some_and(|&c| is_rtl_char(c))
}

fn is_rtl_char(c: char) -> bool {
    matches!(u32::from(c),
        0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF | 0x10800..=0x10FFF | 0x1E800..=0x1EFFF)
}

/// The order in which characters with these levels stand from left to right
/// (rule L2 of the Unicode Bidirectional Algorithm).
pub fn visual_order(levels: &[u8]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..levels.len()).collect();
    let highest = levels.iter().copied().max().unwrap_or(0);
    for level in (1..=highest).rev() {
        let mut i = 0;
        while i < order.len() {
            if levels[order[i]] < level {
                i += 1;
                continue;
            }
            let start = i;
            while i < order.len() && levels[order[i]] >= level {
                i += 1;
            }
            order[start..i].reverse();
        }
        // Reversing moves whole runs, so the levels are looked up through
        // `order` again for the next lower level.
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_keep_their_order_in_right_to_left_text() {
        // abc DEF 12 GHI, with capitals for right-to-left letters.
        assert_eq!(visual_order(&[0, 0, 1, 1, 1, 0]), [0, 1, 4, 3, 2, 5]);
        assert_eq!(visual_order(&[1, 1, 2, 2, 1]), [4, 2, 3, 1, 0]);
        assert_eq!(visual_order(&[]), Vec::<usize>::new());
    }

    #[test]
    fn the_first_letter_gives_the_direction() {
        let rtl = |text: &str| is_rtl(&text.chars().collect::<Vec<_>>());
        assert!(rtl("1. שלום world"));
        assert!(!rtl("Hello שלום"));
        assert!(!rtl("123"));
    }
}
