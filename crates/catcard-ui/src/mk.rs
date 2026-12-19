//! Shared 128×64 OLED layouts for Mk3, Mk4 and Mk5.
pub(crate) mod fonts;

use crate::canvas::{Canvas, INK, PAPER};
use crate::icons::{self, KeyMark};
use crate::scramble::Layout;
use crate::text::{centred, draw_char_in, draw_text, draw_text_in, width_of};
use crate::{Key, keypad};
use core::fmt::Write;

pub const FONTS: crate::scroll::Fonts<'static> = crate::scroll::Fonts {
    title: &fonts::Body,
    body: &fonts::Body,
    small: &crate::font::misc4x6::FONT,
    gap: 1,
    margin: 2,
    colour: false,
    scrollbar: 3,
    title_rule: false,
};
pub const CONFIRM: KeyMark = KeyMark::Icon(&icons::CHECK);
pub const CANCEL: KeyMark = KeyMark::Icon(&icons::CROSS);

fn center(c: &mut impl Canvas, y: usize, s: &str, big: bool) {
    let f = if big { FONTS.body } else { FONTS.small };
    debug_assert!(width_of(f, s) <= 128);
    draw_text(c, f, centred(f, s, 128), y, s);
}

/// Only a count crosses into the renderer. The mapping is static for this
/// half of the PIN and never indicates which key was pressed.
pub fn pin(
    c: &mut impl Canvas,
    heading: &str,
    typed: usize,
    range: core::ops::RangeInclusive<usize>,
    remaining: Option<u32>,
    layout: Option<&Layout>,
) {
    c.clear();
    let grid = layout.filter(|l| !l.is_plain());
    let width = if grid.is_some() { 76 } else { 128 };
    let max = *range.end();
    let (w, h) = icons::dot_row_size(max, 1);
    let (mid, y) = if let Some(keys) = grid {
        // The matrix is mounted upside down. Walk it in printed order,
        // keeping the two action keys on either side of zero blank.
        for (i, &key) in keypad::LAYOUT.iter().rev().enumerate() {
            if let Key::Digit(d) = key {
                let x = 82 + 17 * (i % keypad::COLS);
                let y = 2 + 16 * (i / keypad::COLS);
                draw_char_in(c, FONTS.body, x, y, b'0' + keys.digit(d), INK);
            }
        }
        let face = if width_of(FONTS.body, heading) <= width {
            FONTS.body
        } else {
            FONTS.small
        };
        draw_text(c, face, centred(face, heading, width), 5, heading);
        (if remaining.is_some() { 25 } else { 30 }, 50)
    } else {
        if remaining.is_some() {
            draw_text(c, FONTS.body, 2, 0, heading);
        } else {
            center(c, if layout.is_some() { 0 } else { 3 }, heading, true);
        }
        if layout.is_some() {
            center(c, 34, "Keys as printed", true);
            (19, 57)
        } else {
            (30, 49)
        }
    };
    if let Some(left) = remaining {
        let mut count = heapless::String::<16>::new();
        let _ = write!(count, "{left} left");
        let text = if left == 1 { "Last try" } else { &count };
        let w = width_of(FONTS.small, text);
        let (x, y) = if grid.is_some() {
            ((width - w - 4) / 2, 35)
        } else {
            (124 - w, 2)
        };
        c.fill_rect(x, y, w + 4, 10, INK);
        draw_text_in(c, FONTS.small, x + 2, y + 2, text, PAPER);
    }
    icons::draw_dot_row(
        c,
        typed,
        max,
        (width - w) / 2,
        mid - h / 2,
        1,
        INK,
        Some(INK),
    );
    if typed < *range.start() {
        let mut hint = heapless::String::<24>::new();
        let _ = write!(hint, "{} to {max} digits", range.start());
        draw_text(c, FONTS.small, centred(FONTS.small, &hint, width), y, &hint);
    } else if grid.is_some() {
        icons::draw_key_hint(c, FONTS.small, 3, y, CONFIRM, "accept");
        icons::draw_key_hint(c, FONTS.small, 42, y, CANCEL, "delete");
    } else {
        icons::draw_answer_row(c, FONTS.small, y, (CONFIRM, "accept"), (CANCEL, "delete"));
    }
}

pub fn words(c: &mut impl Canvas, words: [&str; 2], new: bool) {
    c.clear();
    center(
        c,
        3,
        if new {
            "Remember both words"
        } else {
            "Recognise both words?"
        },
        false,
    );
    center(c, 15, words[0], true);
    center(c, 31, words[1], true);
    icons::draw_answer_row(
        c,
        FONTS.small,
        54,
        (CONFIRM, if new { "continue" } else { "yes" }),
        (CANCEL, "stop"),
    );
}

pub fn wrong(c: &mut impl Canvas, left: u32, sent: u32) {
    c.clear();
    center(c, 0, "Wrong PIN", true);
    let mut line = heapless::String::<32>::new();
    let _ = write!(line, "Submitted length  {sent}");
    center(c, 16, &line, false);
    line.clear();
    let _ = write!(line, "{left} tries left");
    center(
        c,
        26,
        match left {
            0 => "Permanently locked",
            1 => "1 try left",
            _ => &line,
        },
        true,
    );
    if left == 1 {
        center(c, 41, "Another wrong PIN will", false);
        center(c, 48, "permanently lock this device.", false);
    }
    center(c, 58, "Press any key", false);
}

/// Fixed lines so that neither the scope nor the duration of consent
/// can disappear below the actions on the 64-pixel display.
pub fn rng_approval(c: &mut impl Canvas) {
    c.clear();
    center(c, 0, "Share RNG samples?", true);
    for (i, s) in [
        "Raw random bytes for the",
        "paired computer this session.",
        "Never your seed or keys.",
        "Not used for any wallet.",
    ]
    .iter()
    .enumerate()
    {
        center(c, 17 + i * 8, s, false);
    }
    icons::draw_answer_row(c, FONTS.small, 56, (CONFIRM, "share"), (CANCEL, "refuse"));
}

/// Keep the menu id and its action while leaving room for the value.
pub fn setting<'a>(item: &'a str, id: u32, value: &'a str) -> crate::scroll::Line<'a> {
    let value = value.strip_prefix("Logout ").unwrap_or(value);
    let label = match item {
        "Idle timeout" => "Auto logout",
        "Display units" => "Units",
        "Max network fee" => "Max fee",
        "SLIP-132 export" => "SLIP-132",
        "NFC Push Tx" => "NFC Tx",
        "Menu wrapping" => "Menu wrap",
        _ => item,
    };
    let line = crate::scroll::Line::item(label, id).aside(value);
    if label.len() + value.len() > 14 {
        line.small()
    } else {
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Mono128x64, scroll};

    #[test]
    fn scrambled_digits_follow_the_printed_keypad_and_stay_fixed() {
        let mut draws = [5, 0, 6, 2, 4, 1, 3, 0, 1].into_iter();
        let layout = Layout::shuffled(|_| Ok::<_, ()>(draws.next().unwrap())).unwrap();
        let mut expected = Mono128x64::new();
        for (y, row) in [
            (2, [1, 2, 3]),
            (18, [4, 5, 6]),
            (34, [7, 8, 9]),
            (50, [10, 0, 10]),
        ] {
            for (x, key) in [82, 99, 116].into_iter().zip(row) {
                if key < 10 {
                    draw_char_in(
                        &mut expected,
                        FONTS.body,
                        x,
                        y,
                        b'0' + layout.digit(key),
                        INK,
                    );
                }
            }
        }
        let mut fb = Mono128x64::new();
        for heading in ["PIN prefix", "PIN suffix", "Test: prefix", "Test: suffix"] {
            for typed in 0..=6 {
                for left in [None, Some(12), Some(1)] {
                    pin(&mut fb, heading, typed, 2..=6, left, Some(&layout));
                    for y in 0..64 {
                        for x in 76..128 {
                            assert_eq!(fb.get(x, y), expected.get(x, y));
                        }
                    }
                }
            }
        }
        pin(&mut fb, "PIN suffix", 2, 2..=6, None, Some(&Layout::PLAIN));
        let mut plain = Mono128x64::new();
        center(&mut plain, 34, "Keys as printed", true);
        for y in 30..56 {
            for x in 0..128 {
                assert_eq!(fb.get(x, y), plain.get(x, y));
            }
        }
        pin(&mut fb, "PIN suffix", 2, 2..=6, None, None);
        assert!((35..45).all(|y| (0..128).all(|x| !fb.get(x, y))));
    }

    #[test]
    fn oled_settings_keep_wide_values_on_the_selectable_row() {
        for (item, value) in [
            ("Idle timeout", "Logout 1440m"),
            ("Display units", "mBTC"),
            ("Max network fee", "No limit"),
            ("SLIP-132 export", "Off"),
            ("NFC Push Tx", "coldcard"),
            ("Menu wrapping", "Off"),
        ] {
            let lines = scroll::wrap(&[setting(item, 42, value)], 128, &FONTS);
            assert_eq!(lines.len(), 1);
            assert_eq!(lines[0].menu_item, Some(42));
            assert_eq!(
                lines[0].aside,
                Some(value.strip_prefix("Logout ").unwrap_or(value))
            );
        }
    }

    #[test]
    fn qr_gains_a_second_pixel_per_module_without_dropping_address_text() {
        let fit =
            crate::widgets::qr_text_fit((FONTS.body, FONTS.small), 1, 25, 42, 128, 64).unwrap();
        assert_eq!((fit.scale, fit.quiet, fit.blocks), (2, 3, 3));
        assert!(fit.text_x >= fit.qr_x + 62);
    }
}
