//! The screens, each built the way the firmware builds it, from sample data.
//!
//! A scene names the firmware function it mirrors. The firmware composes its screens in
//! `catcard-fw`, which only builds for the device, so each one is re-assembled here from
//! the same `catcard-ui` calls. The widgets are the real ones; the composition is a
//! copy, and drifts if the firmware's does.
//!
//! Add a scene by adding a function and a row to [`ALL`].

use catcard_ui::approval::TssPrompt;
use catcard_ui::art::{chainicons, menuicons, tibane};
use catcard_ui::field::{self, Field, Skin};
use catcard_ui::grid::{self, CELLS, Cell, ROWS};
use catcard_ui::pinpage::{self, PinPage};
use catcard_ui::q1::{CANCEL, CONFIRM, grid_icon};
use catcard_ui::scramble::Layout as KeyLayout;
use catcard_ui::scroll::{Line, ScrollView};
use catcard_ui::statusbar::{Charge, Power, Status};
use catcard_ui::theme::PAGE;

use crate::frame::{FONTS, Frame, GRID_STRIP_INK, LAYOUT, SCREEN_H, SCREEN_W, Strip, strip_frame};

pub struct Scene {
    pub name: &'static str,
    pub about: &'static str,
    pub render: fn() -> Frame,
}

pub const ALL: &[Scene] = &[
    Scene {
        name: "splash",
        about: "Power-on splash, artwork palette, no bar (splash.rs)",
        render: splash,
    },
    Scene {
        name: "home",
        about: "Main menu as an icon grid, seed loaded (menu.rs draw_grid)",
        render: home,
    },
    Scene {
        name: "home-blank",
        about: "Main menu on a blank device (MAIN_ITEMS_BLANK)",
        render: home_blank,
    },
    Scene {
        name: "home-help-focus",
        about: "Main menu with the help strip focused",
        render: home_help_focus,
    },
    Scene {
        name: "home-passphrase",
        about: "Main menu with a passphrase in force and SHIFT held",
        render: home_passphrase,
    },
    Scene {
        name: "utils-grid",
        about: "A grid longer than a page: edge hint and page dots",
        render: utils_grid,
    },
    Scene {
        name: "utils-grid-mid",
        about: "Tools with both edges visible",
        render: || grid(&STATUS, UTILS, 6, Strip::Shown),
    },
    Scene {
        name: "utils-grid-end",
        about: "Final tools column with a two-line label",
        render: || grid(&STATUS, UTILS, 11, Strip::Shown),
    },
    Scene {
        name: "sign-grid",
        about: "Signing sources with a second page",
        render: || grid(&STATUS, SIGN, 2, Strip::Shown),
    },
    Scene {
        name: "sign-verify",
        about: "Last signing item in an odd-length grid",
        render: || grid(&STATUS, SIGN, 6, Strip::Shown),
    },
    Scene {
        name: "derive-grid",
        about: "Derive from the root wallet with TSS enabled",
        render: || grid(&STATUS, DERIVE, 0, Strip::Shown),
    },
    Scene {
        name: "settings-help-focus",
        about: "Help focused over the settings list",
        render: || settings(Strip::Focused),
    },
    Scene {
        name: "settings",
        about: "A list menu with the help strip (menu.rs build_menu_view)",
        render: || settings(Strip::Shown),
    },
    Scene {
        name: "chains",
        about: "Toggle list with full-colour chain marks (menu.rs, Chains)",
        render: chains,
    },
    Scene {
        name: "login",
        about: "PIN prefix, four digits entered",
        render: || pin_page(PinPage { typed: 4, ..PIN }),
    },
    Scene {
        name: "pin-prefix",
        about: "PIN entry, first half (pinentry.rs screen_pin)",
        render: pin_prefix,
    },
    Scene {
        name: "pin-words",
        about: "PIN entry, anti-phishing words shown (pinentry.rs screen_pin)",
        render: pin_words,
    },
    Scene {
        name: "pin-retry",
        about: "PIN entry after a wrong PIN: tries left",
        render: pin_retry,
    },
    Scene {
        name: "pin-scrambled",
        about: "PIN second half with the scrambled number row",
        render: pin_scrambled,
    },
    Scene {
        name: "pin-checking",
        about: "PIN first half accepted, words on their way",
        render: pin_checking,
    },
    Scene {
        name: "pin-start",
        about: "Empty first part",
        render: || pin_page(PinPage { typed: 0, ..PIN }),
    },
    Scene {
        name: "pin-full",
        about: "Six digits, ready for words",
        render: || pin_page(PinPage { typed: 6, ..PIN }),
    },
    Scene {
        name: "pin-ready",
        about: "Both halves entered",
        render: || {
            pin_page(PinPage {
                typed: 4,
                words: Some(["orbit", "lantern"]),
                ..PIN
            })
        },
    },
    Scene {
        name: "pin-shuffle-start",
        about: "Scrambled keys for the first part",
        render: || {
            pin_page(PinPage {
                typed: 0,
                legend: Some(example_layout(0)),
                ..PIN
            })
        },
    },
    Scene {
        name: "pin-shuffle-prefix",
        about: "First part ready with scrambled keys",
        render: || {
            pin_page(PinPage {
                typed: 4,
                legend: Some(example_layout(0)),
                ..PIN
            })
        },
    },
    Scene {
        name: "pin-shuffle-words",
        about: "New number row on the second part",
        render: || {
            pin_page(PinPage {
                typed: 0,
                words: Some(["orbit", "lantern"]),
                legend: Some(example_layout(1)),
                ..PIN
            })
        },
    },
    Scene {
        name: "pin-shuffle-ready",
        about: "Ready with a different number row",
        render: || {
            pin_page(PinPage {
                typed: 4,
                words: Some(["orbit", "lantern"]),
                legend: Some(example_layout(1)),
                ..PIN
            })
        },
    },
    Scene {
        name: "pin-last-try",
        about: "Last attempt, long words and both halves full",
        render: || {
            pin_page(PinPage {
                typed: 6,
                first: 6,
                tries: Some((1, 13)),
                words: Some(["abstract", "together"]),
                legend: Some(example_layout(1)),
                ..PIN
            })
        },
    },
    Scene {
        name: "pin-plain-row",
        about: "Scrambling requested, keys as printed",
        render: || {
            pin_page(PinPage {
                typed: 0,
                legend: Some(KeyLayout::PLAIN),
                ..PIN
            })
        },
    },
    Scene {
        name: "pin-wrong",
        about: "A wrong PIN with one attempt remaining",
        render: || Frame::draw(&STATUS_BLANK, |c| pinpage::wrong(c, &LAYOUT, 1, 9)),
    },
    Scene {
        name: "pin-locked",
        about: "No attempts remaining after the last wrong PIN",
        render: || Frame::draw(&STATUS_BLANK, |c| pinpage::wrong(c, &LAYOUT, 0, 9)),
    },
    Scene {
        name: "approval",
        about: "Sign-in question",
        render: sign_in,
    },
    Scene {
        name: "approval-rng",
        about: "Yes/no approval page (rngshare.rs)",
        render: approval,
    },
    Scene {
        name: "tss-delete",
        about: "Delete a required share",
        render: || tss(delete_share(3)),
    },
    Scene {
        name: "tss-delete-spare",
        about: "Delete one of three shares with two needed",
        render: || tss(delete_share(2)),
    },
    Scene {
        name: "tss-restore",
        about: "Restore the full key",
        render: || tss(TssPrompt::Restore { needed: 2 }),
    },
    Scene {
        name: "working",
        about: "Busy screen with its bar (widgets::working)",
        render: working,
    },
    Scene {
        name: "message",
        about: "Two-line message (widgets::message)",
        render: message,
    },
    Scene {
        name: "info",
        about: "Titled info lines (menu.rs info, the Boot screen)",
        render: info,
    },
    Scene {
        name: "seed-words",
        about: "Writing down 12 words, two columns (menu.rs show_words)",
        render: seed_words,
    },
    Scene {
        name: "seed-words-24",
        about: "A 24-word backup: two blocks of twelve, scrolled",
        render: seed_words_24,
    },
    Scene {
        name: "seed-words-24-end",
        about: "Last word of a 24-word backup",
        render: || words_page(&WORDS, true),
    },
    Scene {
        name: "tx-review",
        about: "Check both outputs",
        render: || tx(Example::Payment, 0),
    },
    Scene {
        name: "tx-review-end",
        about: "Final payment summary",
        render: || tx(Example::Payment, 1),
    },
    Scene {
        name: "tx-single",
        about: "Single Taproot output in sats",
        render: || tx(Example::Single, 0),
    },
    Scene {
        name: "tx-single-end",
        about: "Final summary in sats",
        render: || tx(Example::Single, 1),
    },
    Scene {
        name: "tx-consolidate-output",
        about: "Check the return address",
        render: || tx(Example::Consolidate, 0),
    },
    Scene {
        name: "tx-consolidate",
        about: "Consolidation summary",
        render: || tx(Example::Consolidate, 1),
    },
    Scene {
        name: "review",
        about: "High network fee",
        render: || tx(Example::Warning, 0),
    },
    Scene {
        name: "tx-warning-outputs",
        about: "Output with an unusual change path",
        render: || tx(Example::Warning, 1),
    },
    Scene {
        name: "tx-warning-path",
        about: "Inspect the change path",
        render: || tx(Example::Warning, 2),
    },
    Scene {
        name: "review-end",
        about: "Both warnings at approval",
        render: || tx(Example::Warning, 3),
    },
    Scene {
        name: "tx-unknown",
        about: "Fee not known",
        render: || tx(Example::Unknown, 0),
    },
    Scene {
        name: "tx-unknown-details",
        about: "Unverified input and locktime",
        render: || tx(Example::Unknown, 1),
    },
    Scene {
        name: "tx-unknown-outputs",
        about: "Foreign input, check outputs",
        render: || tx(Example::Unknown, 2),
    },
    Scene {
        name: "tx-unknown-end",
        about: "Fee remains unknown at approval",
        render: || tx(Example::Unknown, 3),
    },
    Scene {
        name: "tx-big",
        about: "20 outputs, step 1",
        render: || tx(Example::Batch, 0),
    },
    Scene {
        name: "tx-big-first",
        about: "20 outputs, step 2",
        render: || tx(Example::Batch, 1),
    },
    Scene {
        name: "tx-big-03",
        about: "20 outputs, step 3",
        render: || tx(Example::Batch, 2),
    },
    Scene {
        name: "tx-big-mid",
        about: "20 outputs, step 4",
        render: || tx(Example::Batch, 3),
    },
    Scene {
        name: "tx-big-page-end",
        about: "20 outputs, step 5",
        render: || tx(Example::Batch, 4),
    },
    Scene {
        name: "tx-big-09",
        about: "20 outputs, step 6",
        render: || tx(Example::Batch, 5),
    },
    Scene {
        name: "tx-big-change",
        about: "20 outputs, step 7",
        render: || tx(Example::Batch, 6),
    },
    Scene {
        name: "tx-big-path",
        about: "20 outputs, step 8",
        render: || tx(Example::Batch, 7),
    },
    Scene {
        name: "tx-big-13",
        about: "20 outputs, step 9",
        render: || tx(Example::Batch, 8),
    },
    Scene {
        name: "tx-big-15",
        about: "20 outputs, step 10",
        render: || tx(Example::Batch, 9),
    },
    Scene {
        name: "tx-big-17",
        about: "20 outputs, step 11",
        render: || tx(Example::Batch, 10),
    },
    Scene {
        name: "tx-big-19",
        about: "20 outputs, step 12",
        render: || tx(Example::Batch, 11),
    },
    Scene {
        name: "tx-big-last",
        about: "20 outputs, step 13",
        render: || tx(Example::Batch, 12),
    },
    Scene {
        name: "address",
        about: "Address QR without a path",
        render: || address(""),
    },
    Scene {
        name: "address-qr",
        about: "An address as a QR beside its text (menu.rs qr_screen_bytes)",
        render: || address("m/84'/1'/0'/0/0"),
    },
    Scene {
        name: "address-qr-long",
        about: "Custom path with a long address index",
        render: || address("m/84h/1h/2147483647h/2147483647/2147483647/10000001"),
    },
    Scene {
        name: "note-title",
        about: "Typing a new note's title (notes.rs read_into)",
        render: note_title,
    },
    Scene {
        name: "note-body",
        about: "Typing a new note's body, five lines (notes.rs read_into)",
        render: note_body,
    },
    Scene {
        name: "note-password",
        about: "A saved password's detail page (notes.rs open)",
        render: note_password,
    },
];

/// A device with its seed loaded and nothing unusual about it.
const STATUS: Status = Status {
    shift: false,
    symbol: false,
    caps: false,
    key: "MASTER",
    key_set: false,
    fingerprint: Some([0x0f, 0x05, 0x6e, 0x8c]),
    power: Some(Power::Battery(Some(Charge::ThreeQuarters))),
};

/// A blank device: no seed, so no key word and no fingerprint.
const STATUS_BLANK: Status = Status {
    key: "",
    fingerprint: None,
    ..STATUS
};

/// The Q1's main menu with a seed (`menu::MAIN_ITEMS`, Q1 rows).
const MAIN: &[&str] = &["Sign", "Addresses", "Notes", "Utils", "Derive", "Settings"];

/// `menu::draw_grid`, for a frame that has not slid: the cursor's page of icons through
/// the art's palette, with the help strip under it.
fn grid(status: &Status, items: &[&str], cursor: usize, strip: Strip) -> Frame {
    let off = grid::window(cursor, items.len(), 0);
    Frame::draw_with(&PAGE, status, |c| {
        strip_frame(c, strip, GRID_STRIP_INK, |band| {
            let (col, row) = grid::place(cursor);
            let cells: Vec<Cell<'_>> = items
                .iter()
                .skip(off * ROWS)
                .take(CELLS)
                .map(|label| Cell {
                    label,
                    icon: grid_icon(label),
                })
                .collect();
            let within = col.saturating_sub(off) * ROWS + row;
            grid::render_page(
                band,
                LAYOUT.title,
                LAYOUT.body,
                &cells,
                if strip == Strip::Focused {
                    CELLS
                } else {
                    within
                },
                off,
                items.len(),
            );
        })
    })
}

fn splash() -> Frame {
    Frame::draw_with_palette(&tibane::LOGO.palette, |c| {
        catcard_ui::splash::draw_colour(c, &tibane::LOGO, "7.0.0", 40, &LAYOUT)
    })
}

fn home() -> Frame {
    grid(&STATUS, MAIN, 0, Strip::Shown)
}

fn home_blank() -> Frame {
    grid(
        &STATUS_BLANK,
        &["New", "Import", "Scan QR", "Utils", "Settings"],
        1,
        Strip::Shown,
    )
}

fn home_help_focus() -> Frame {
    grid(&STATUS, MAIN, 0, Strip::Focused)
}

fn home_passphrase() -> Frame {
    let status = Status {
        key: "PASSPHRASE",
        key_set: true,
        shift: true,
        fingerprint: Some([0xa1, 0x7c, 0x33, 0x02]),
        ..STATUS
    };
    grid(&status, MAIN, 3, Strip::Shown)
}

/// Q1 menu samples from menu.rs, with TSS enabled and games off.
const UTILS: &[&str] = &[
    "Analyze RNG",
    "USB Drive",
    "Export wallet",
    "Backup",
    "Paper wallet",
    "Browse files",
    "SD card",
    "Format",
    "Delete PSBTs",
    "WIF Store",
    "NFC Tools",
    "Upgrade Firmware",
];
const SIGN: &[&str] = &[
    "Scan",
    "From SD",
    "Batch sign",
    "By NFC",
    "Message",
    "Text file",
    "Verify",
];
const DERIVE: &[&str] = &[
    "Passphrase",
    "BIP-85",
    "Import key",
    "New words",
    "XOR split",
    "XOR join",
    "Codex32",
    "TSS wallets",
    "Key vault",
];

fn utils_grid() -> Frame {
    grid(&STATUS, UTILS, 2, Strip::Shown)
}

/// `menu::build_menu_view`, rows with an optional value at their right.
fn list(
    title: &str,
    note: &str,
    items: &[(&str, Option<&str>)],
    cursor: usize,
    strip: Strip,
) -> Frame {
    let mut lines = vec![Line::title(title)];
    if !note.is_empty() {
        lines.push(Line::body(note).small().centered().muted());
    }
    for (i, (item, now)) in items.iter().enumerate() {
        let mut line = Line::item(item, i as u32).wrapped();
        if let Some(now) = now {
            line = line.aside(now);
        }
        lines.push(line);
    }
    let mut view = ScrollView::build(&lines, SCREEN_W, strip.body_h(), FONTS);
    view.select(cursor as u32);
    Frame::draw_list(&STATUS, &view, strip)
}

/// `menu::settings_items` with `menu::setting_value`: each value-holding row says what it
/// is set to at its right. Sample values, the defaults.
fn settings(strip: Strip) -> Frame {
    list(
        "Settings",
        "",
        &[
            ("Login", None),
            ("Passphrase", None),
            ("Multisig", None),
            ("Spending Policy", None),
            ("Idle timeout", Some("Logout 5m")),
            ("Display units", Some("BTC")),
            ("Max network fee", Some("10%")),
            ("SLIP-132 export", Some("Off")),
            ("Hardware On/Off", None),
            ("NFC Push Tx", Some("Off")),
            ("Menu wrapping", Some("On")),
            ("LCD brightness", Some("80%")),
            ("Secure notes", Some("On")),
            ("Danger zone", None),
            ("About", None),
            ("Debug", None),
        ],
        5,
        strip,
    )
}

/// The chain toggles in `menu.rs`: large rows, each with its logo and a switch.
fn chains() -> Frame {
    let rows = [
        ("Bitcoin", "BTC", true),
        ("Ethereum", "ETH", true),
        ("Solana", "SOL", false),
        ("Litecoin", "LTC", false),
        ("Bitcoin Cash", "BCH", false),
    ];
    let mut lines = vec![Line::title("Chains")];
    for (i, (name, ticker, on)) in rows.iter().enumerate() {
        let mut line = Line::item(name, i as u32).large().toggled(*on);
        if let Some(mark) = chainicons::mark(ticker) {
            line = line.with_mark(mark);
        }
        lines.push(line);
    }
    let mut view = ScrollView::build(&lines, SCREEN_W, SCREEN_H, FONTS);
    view.select(1);
    Frame::draw_list(&STATUS, &view, Strip::Off)
}

/// `pinentry::screen_pin`: the page is `catcard_ui::pinpage`, drawn through the typing
/// palette.
fn pin_page(p: PinPage<'_>) -> Frame {
    Frame::draw_with(&PAGE, &STATUS_BLANK, |c| {
        pinpage::draw(c, &LAYOUT, &p);
    })
}

/// The first half, three digits in.
const PIN: PinPage<'static> = PinPage {
    typed: 3,
    first: 4,
    max: 6,
    min: 2,
    words: None,
    busy: false,
    caret: true,
    tries: None,
    legend: None,
};

fn pin_prefix() -> Frame {
    pin_page(PIN)
}

fn pin_words() -> Frame {
    pin_page(PinPage {
        typed: 0,
        words: Some(["orbit", "lantern"]),
        ..PIN
    })
}

fn pin_retry() -> Frame {
    pin_page(PinPage {
        typed: 0,
        tries: Some((11, 13)),
        ..PIN
    })
}

fn pin_checking() -> Frame {
    pin_page(PinPage {
        busy: true,
        caret: false,
        first: PIN.typed,
        ..PIN
    })
}

/// Deterministic examples. The Q1 supplies the current half's actual layout.
fn example_layout(half: usize) -> KeyLayout {
    let mut draws = [[5, 0, 6, 2, 4, 1, 3, 0, 1], [1, 5, 0, 4, 1, 2, 0, 1, 0]][half].into_iter();
    KeyLayout::shuffled(|_| Ok::<_, ()>(draws.next().unwrap())).unwrap()
}

fn pin_scrambled() -> Frame {
    pin_page(PinPage {
        typed: 1,
        words: Some(["orbit", "lantern"]),
        legend: Some(example_layout(1)),
        ..PIN
    })
}

fn sign_in() -> Frame {
    Frame::draw_with(&PAGE, &STATUS, |c| {
        catcard_ui::approval::draw(
            c,
            &FONTS,
            &catcard_ui::approval::Approval {
                head: "Sign in",
                art: Some(&menuicons::SECURE_KEY),
                main: "example.invalid",
                small: &["user@example.invalid"],
                yes: (CONFIRM, "allow"),
                no: (CANCEL, "refuse"),
            },
        )
    })
}

fn approval() -> Frame {
    let page = catcard_ui::q1::rng_approval();
    Frame::draw_with(&PAGE, &STATUS, |c| {
        catcard_ui::approval::draw(c, &FONTS, &page)
    })
}

pub(crate) fn delete_share(needed: u8) -> TssPrompt {
    TssPrompt::Delete {
        fingerprint: [0x0F, 0x05, 0x6E, 0x8C],
        member: 1,
        members: 3,
        needed,
    }
}

fn tss(prompt: TssPrompt) -> Frame {
    Frame::draw_with(&PAGE, &STATUS, |c| prompt.draw(c).unwrap())
}

fn working() -> Frame {
    Frame::draw(&STATUS, |c| {
        catcard_ui::widgets::working(c, &LAYOUT, "Signing", "please wait", 7)
    })
}

/// `menu::message` as the export flows use it: a file's path, too long for one line,
/// and the key hint.
fn message() -> Frame {
    Frame::draw(&STATUS, |c| {
        catcard_ui::widgets::message(
            c,
            &LAYOUT,
            "Exported",
            "backups/catcard-0F056E8C-2026-11-23.7z",
            "any key to go back",
        )
    })
}

/// `menu::boot_screen`: what bring-up found, as names and values.
fn info() -> Frame {
    let rows = [
        ("HAL", "ok"),
        ("DWT", "ok"),
        ("entropy", "ok, 832 bit"),
        ("board", "q1"),
    ];
    Frame::draw(&STATUS, |c| {
        catcard_ui::widgets::facts(c, &LAYOUT, "Boot", &rows)
    })
}

const WORDS: [&str; 24] = [
    "orbit", "lantern", "cactus", "velvet", "harbor", "glimpse", "tunnel", "pepper", "anchor",
    "meadow", "fossil", "ripple", "candle", "walnut", "summit", "breeze", "copper", "island",
    "marble", "thrive", "pocket", "saddle", "violin", "zebra",
];

/// `menu::word_pairs`: two numbered words a row, each block of twelve read down its left
/// column, then down its right.
fn word_pairs(words: &[&str]) -> Vec<String> {
    const ROWS: usize = 6;
    let mut out = Vec::new();
    for (b, block) in words.chunks(2 * ROWS).enumerate() {
        let rows = block.len().div_ceil(2);
        for r in 0..rows {
            let n = b * 2 * ROWS + r;
            let mut s = format!("{:2}  {:<8}", n + 1, block[r]);
            if let Some(w) = block.get(rows + r) {
                s += &format!("   {:2}  {w}", n + rows + 1);
            }
            out.push(s);
        }
    }
    out
}

/// `menu::show_words` on the Q1: the numbered words two to a row, each secret, behind
/// the ragged sensitive-line marker, a rule between blocks of twelve. Sample words, not
/// a seed.
fn words_page(words: &[&str], end: bool) -> Frame {
    let texts = word_pairs(words);
    let heading = format!("Write down {} words", words.len());
    let mut lines = vec![
        Line::title(&heading),
        Line::body("1: show as BitCan").small().muted(),
    ];
    for (i, t) in texts.iter().enumerate() {
        if i > 0 && i % 6 == 0 {
            lines.push(Line::divider());
        }
        lines.push(Line::body(t).secret());
    }
    let mut view = ScrollView::build(&lines, SCREEN_W, Strip::Off.body_h(), FONTS)
        .with_scramble(catcard_ui::pager::Scramble::new(0x5eed_1234));
    if end {
        view.set_off(view.max_off());
    }
    Frame::draw_list(&STATUS, &view, Strip::Off)
}

fn seed_words() -> Frame {
    words_page(&WORDS[..12], false)
}

fn seed_words_24() -> Frame {
    words_page(&WORDS, false)
}

/// A payout batch: 41 inputs, 18 recipients and two change outputs, which `review` shows
/// in windows of eight. Made-up bech32-looking addresses, so every row reads differently.
const BIG_OUTPUTS: usize = 20;

/// The batch's change outputs; the first sits mid-batch on an odd path.
const BIG_CHANGE: [usize; 2] = [11, BIG_OUTPUTS - 1];

fn big_address(i: usize) -> String {
    const SET: &[u8] = b"qpzry9x8gf2tvdw0s3jn54khce6mua7l";
    let mut x = 0x9E37_79B9u32.wrapping_mul(i as u32 + 7);
    let mut out = String::from("bc1q");
    for _ in 0..38 {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        out.push(SET[(x % 32) as usize] as char);
    }
    out
}

fn big_sats(i: usize) -> u64 {
    150_000 + (i as u64 * 7_919_731) % 9_000_000
}

fn btc(sats: u64) -> String {
    format!("{}.{:08} BTC", sats / 100_000_000, sats % 100_000_000)
}

// Deliberately invalid checksum so a preview cannot be used for payments.
pub(crate) const SAMPLE: &str = "TB1QW508D6QEJXTDG4Y5R3ZARVARY0C5XW7K000000";

#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) enum Example {
    Payment,
    Batch,
    Warning,
    Unknown,
    Consolidate,
    Single,
}

/// Drive the same pages and ENTER transitions as the firmware. Only the
/// already-formatted wallet values and destinations are synthetic.
fn tx(example: Example, step: usize) -> Frame {
    tx_step(example, step, false, |screen| {
        Frame::draw_with(&catcard_ui::txreview::PALETTE, &STATUS, |c| {
            screen.draw(c).unwrap()
        })
    })
}

pub(crate) fn tx_step<T>(
    example: Example,
    step: usize,
    oled: bool,
    draw: impl Fn(catcard_ui::txreview::Screen<'_>) -> T,
) -> T {
    use Example::*;
    use catcard_ui::txreview::{self, Fee, Note, Output, Summary, Unusual};
    let batch = example == Batch;
    let high = example == Warning;
    let unknown = example == Unknown;
    let own = example == Consolidate;
    let single = example == Single;
    let batch_change = BIG_CHANGE.into_iter().map(big_sats).sum::<u64>();
    let batch_sent = btc((0..BIG_OUTPUTS).map(big_sats).sum::<u64>() - batch_change);
    let batch_back = btc(batch_change);
    let (sent, change, fee, share) = match example {
        Batch => (
            batch_sent.as_str(),
            batch_back.as_str(),
            "0.00031540 BTC",
            "0.04%",
        ),
        Warning if oled => (
            "0.01500000 BTC",
            "0.00447900 BTC",
            "0.00105000 BTC",
            "7.00%",
        ),
        Warning => (
            "0.01000000 BTC",
            "0.00500000 BTC",
            "0.00070000 BTC",
            "7.00%",
        ),
        Consolidate => (
            "1.20431577 BTC",
            "1.20431577 BTC",
            "0.00018200 BTC",
            "0.02%",
        ),
        Single => ("85000 sats", "0 sats", "255 sats", "0.30%"),
        _ => (
            "0.01500000 BTC",
            "0.00447900 BTC",
            "0.00002100 BTC",
            "0.14%",
        ),
    };
    let total = if batch {
        41
    } else if own {
        23
    } else {
        2
    };
    let summary = Summary {
        amount: sent,
        change,
        inputs: total,
        signing: if unknown { 1 } else { total },
        outputs: if batch {
            BIG_OUTPUTS
        } else if own || single {
            1
        } else {
            2
        },
        change_outputs: if batch {
            2
        } else if single {
            0
        } else {
            1
        },
        fee: (!unknown).then_some(Fee {
            amount: fee,
            share,
            high,
        }),
    };
    let notes = [
        Note {
            text: "1 input(s) unverified: fee cap not checked",
            warning: true,
        },
        Note {
            text: "Locktime: block 980000",
            warning: false,
        },
    ];
    let load = |i| {
        let back = if batch {
            BIG_CHANGE.contains(&i)
        } else {
            own || i == 1
        };
        let amount = if batch {
            btc(big_sats(i))
        } else if back {
            change.to_owned()
        } else {
            sent.to_owned()
        };
        let address = match example {
            Batch => big_address(i),
            Single => "bc1p0xlxvlhemja6c4dqv22uapctqupfhlxm9h8z3k2e72q4k9hcz7vq000000".into(),
            Payment | Warning if oled && back => {
                "bc1q9h7garjrt0pvkhsdwhs3njzmmvm9nvr3j00000".into()
            }
            Warning if oled => "bc1qar0srrr7xfkvy5l643lydnw9re59gtzz000000".into(),
            Warning if back => {
                "TB1P0XLXVLHEMJA6C4DQV22UAPCTQUPFHLXM9H8Z3K2E72Q4K9HCZ7VQ000000".into()
            }
            Warning => SAMPLE.into(),
            _ if back => "bc1q9h7garjt0pvkhsdwhs3njzmmvm9mvr3j000000".into(),
            _ => "bc1qar0srrr7xfkvy5l643lydnw9re59gtzz000000".into(),
        };
        let unusual = ((high && back && !oled) || (batch && i == BIG_CHANGE[0])).then(|| Unusual {
            path: (if high {
                "m/86h/1h/0h/1/22000"
            } else {
                "m/84h/0h/0h/1/4821"
            })
            .try_into()
            .unwrap(),
            reason: "index far past inputs",
        });
        Some(Output {
            amount: amount.as_str().try_into().unwrap(),
            address: address.as_str().try_into().unwrap(),
            change: back,
            p2pk: false,
            unusual,
        })
    };
    let mut image = None;
    let mut current = 0;
    let show = |screen: txreview::Screen<'_>| {
        if current == step {
            image = Some(draw(screen));
            return None;
        }
        current += 1;
        Some(catcard_ui::Key::Confirm)
    };
    let notes: &[_] = if unknown { &notes } else { &[] };
    if oled {
        txreview::mk::review(&summary, notes, load, show);
    } else {
        txreview::review(&summary, notes, load, show);
    }
    image.expect("the requested review step is reachable")
}

/// `menu::qr_screen_captioned` for a bech32 address from the explorer: the upper-cased
/// payload as a QR, the same characters beside it in blocks of four, the path across the
/// top, through the greys a camera wants.
fn address(caption: &str) -> Frame {
    use anyd::codes::qr::{EcLevel, QrEncoder, Version};
    const MAX: Version = match Version::new(8) {
        Some(v) => v,
        None => unreachable!(),
    };
    const BUF: usize = QrEncoder::buffer_len(MAX);
    let payload = SAMPLE;
    let (mut scratch, mut storage) = ([0u8; BUF], [0u8; BUF]);
    let (grid, _) = QrEncoder::new()
        .encode_text_into(payload.as_bytes(), EcLevel::M, &mut scratch, &mut storage)
        .expect("a sample address encodes");
    Frame::draw_with(&catcard_ui::st7789::GREYS, &STATUS, |c| {
        let faces = (FONTS.body, FONTS.small);
        let fits = catcard_ui::widgets::qr_with_text(
            c,
            faces,
            FONTS.gap,
            grid.width(),
            |x, y| grid.get(x, y),
            payload,
            caption,
        );
        assert!(fits.is_some(), "the address and its QR fit the panel");
    })
}

/// `notes::read_into`: `field::page`, through the typing palette.
fn note_entry(head: &str, label: &str, text: &str, lines: usize, hint: &str) -> Frame {
    let fields = [Field::text("", text).lines(lines).live(true)];
    Frame::draw_with(&PAGE, &STATUS, |c| {
        field::page(c, &LAYOUT, head, label, &fields, Skin::Outline, true, hint);
    })
}

fn note_title() -> Frame {
    note_entry("New Note", "title", "Home wifi", 1, "ENTER to continue")
}

fn note_body() -> Frame {
    note_entry(
        "New Note",
        "note",
        "Router is in the hall cupboard. Guest network password is on the fridge",
        5,
        "ENTER to save",
    )
}

/// `notes::open` for a password: the title, small labels over each value, then actions.
fn note_password() -> Frame {
    let lines = [
        Line::title("Home wifi"),
        Line::body("user").small().muted(),
        Line::body("admin").wrapped().value(),
        Line::body("site").small().muted(),
        Line::body("192.168.1.1").wrapped().value(),
        Line::body("notes").small().muted(),
        Line::body("Router in the hall cupboard").wrapped().value(),
        Line::divider(),
        Line::item("View Password", 0).action(),
        Line::item("Send Password", 1).action(),
        Line::item("Edit Metadata", 2).action(),
    ];
    let strip = Strip::Shown;
    let mut view = ScrollView::build(&lines, SCREEN_W, strip.body_h(), FONTS);
    view.select(0);
    Frame::draw_list(&STATUS, &view, strip)
}
