//! OLED fixtures. No wallet data or device input.
use crate::{
    Args, Board, png,
    scenes::{self, Example::*},
};
use anyhow::{Context, Result, bail};
use catcard_ui::{
    Mono128x64 as Fb,
    approval::TssPrompt,
    mk::{self, FONTS},
    pager::Scramble,
    scramble::Layout,
    scroll::{self, Line, ScrollView},
    widgets,
};
use std::fmt::Write as _;

type Scene = (&'static str, &'static str, fn(Board) -> Fb);

const ALL: &[Scene] = &[
    ("tx-review", "Payment overview", |_| tx(Payment, 0)),
    ("tx-pay", "Recipient", |_| tx(Payment, 1)),
    ("tx-change", "Change", |_| tx(Payment, 2)),
    ("tx-sign", "Final confirmation", |_| tx(Payment, 3)),
    ("tx-high", "High fee", |_| tx(Warning, 0)),
    ("tx-high-sign", "Confirm high fee", |_| tx(Warning, 3)),
    ("tx-unknown", "Unknown fee", |_| tx(Unknown, 0)),
    ("tx-unverified", "Unverified input", |_| tx(Unknown, 1)),
    ("tx-taproot", "Long address (1/2)", |_| tx(Single, 1)),
    ("tx-taproot-end", "Long address (2/2)", |_| tx(Single, 2)),
    ("tx-batch", "Batch payment", |_| tx(Batch, 0)),
    ("tx-path", "Unusual change path", |_| tx(Batch, 13)),
    ("tx-batch-sign", "Confirm batch", |_| tx(Batch, 22)),
    ("tx-self", "Consolidation", |_| tx(Consolidate, 0)),
    ("pin-prefix", "PIN entry", |_| {
        pin("PIN prefix", 4, None, None)
    }),
    ("pin-empty", "Empty PIN", |_| {
        pin("PIN prefix", 0, None, None)
    }),
    ("pin-scramble", "Scrambled keys", |_| {
        pin("PIN prefix", 4, None, Some(keys()))
    }),
    ("pin-scramble-empty", "Scrambled keys before typing", |_| {
        pin("PIN prefix", 0, None, Some(keys()))
    }),
    ("pin-test", "Test scrambled keys", |_| {
        pin("Test: suffix", 2, None, Some(keys()))
    }),
    ("pin-identity", "Keys as printed", |_| {
        pin("PIN prefix", 2, None, Some(Layout::PLAIN))
    }),
    ("pin-last", "Last try", |_| {
        pin("PIN suffix", 4, Some(1), Some(keys()))
    }),
    ("pin-words", "Anti-phishing words", |_| {
        frame(|c| mk::words(c, ["orbit", "lantern"], false))
    }),
    ("pin-new", "Learn new words", |_| {
        frame(|c| mk::words(c, ["orbit", "lantern"], true))
    }),
    ("pin-wrong", "Wrong PIN", |_| frame(|c| mk::wrong(c, 1, 9))),
    ("home", "Main menu", |_| {
        menu(
            "Mstr [0F056E8C]",
            &[
                "Sign",
                "Addresses",
                "Utils",
                "Derive",
                "Settings",
                "Help",
                "Logout",
            ],
            0,
        )
    }),
    ("settings", "Settings", settings),
    ("seed-words", "First backup words", |b| backup(b, false)),
    ("seed-end", "Last backup words", |b| backup(b, true)),
    ("address-explorer", "Receiving address controls", |board| {
        frame(|c| {
            mk::Explorer {
                title: "Native segwit",
                format: None,
                path: "m/84h/1h/0h/0/0",
                address: "tb1qw50...000000",
                types: true,
                accounts: true,
                change: Some(false),
                export: Some(if board == Board::Mk3 {
                    "6 to card"
                } else {
                    "6 export"
                }),
            }
            .draw(c)
        })
    }),
    ("address-fixed", "Multisig change address", |board| {
        frame(|c| {
            mk::Explorer {
                title: "2-of-3 multisig",
                format: None,
                path: ".../1/2147483647",
                address: "tb1q...0000",
                types: true,
                accounts: false,
                change: Some(true),
                export: (board != Board::Mk3).then_some("6 NFC"),
            }
            .draw(c)
        })
    }),
    ("address-qr", "Receiving address", |_| address()),
    ("tss-delete", "Delete a required share", |_| {
        frame(|c| scenes::delete_share(3).draw(c).unwrap())
    }),
    (
        "tss-delete-spare",
        "Delete one of three shares with two needed",
        |_| frame(|c| scenes::delete_share(2).draw(c).unwrap()),
    ),
    ("tss-restore", "Restore the full key", |_| {
        frame(|c| TssPrompt::Restore { needed: 2 }.draw(c).unwrap())
    }),
    ("rng-approval", "RNG sharing", |_| frame(mk::rng_approval)),
];

fn frame(draw: impl FnOnce(&mut Fb)) -> Fb {
    let mut fb = Fb::new();
    draw(&mut fb);
    fb
}

fn tx(example: scenes::Example, step: usize) -> Fb {
    scenes::tx_step(example, step, true, |screen| {
        frame(|c| catcard_ui::txreview::mk::draw(c, screen).unwrap())
    })
}

fn keys() -> Layout {
    let mut draws = [5, 0, 6, 2, 4, 1, 3, 0, 1].into_iter();
    Layout::shuffled(|_| Ok::<_, ()>(draws.next().unwrap())).unwrap()
}

fn pin(heading: &str, typed: usize, left: Option<u32>, layout: Option<Layout>) -> Fb {
    frame(|c| mk::pin(c, heading, typed, 2..=6, left, layout.as_ref()))
}

fn menu(title: &str, items: &[&str], cursor: u32) -> Fb {
    let mut lines = vec![Line::title(title)];
    for (i, &item) in items.iter().enumerate() {
        let value = match item {
            "Idle timeout" => Some("Logout 30m"),
            "Display units" => Some("BTC"),
            "Max network fee" => Some("10%"),
            "SLIP-132 export" | "NFC Push Tx" => Some("Off"),
            "Menu wrapping" => Some("On"),
            _ => None,
        };
        lines.push(match value {
            Some(v) => mk::setting(item, i as u32, v),
            None => Line::item(item, i as u32).wrapped(),
        });
    }
    let mut view = ScrollView::build(&lines, 128, 64, FONTS);
    view.select(cursor);
    frame(|c| scroll::render(c, &view))
}

fn settings(board: Board) -> Fb {
    let mut items = vec![
        "Login",
        "Passphrase",
        "Multisig",
        "Spending Policy",
        "Idle timeout",
        "Display units",
        "Max network fee",
        "SLIP-132 export",
        "Hardware On/Off",
        "NFC Push Tx",
        "Menu wrapping",
        "Danger zone",
        "About",
        "Debug",
        "Help",
    ];
    if board == Board::Mk3 {
        items.retain(|&s| s != "Spending Policy" && s != "NFC Push Tx");
    }
    let cursor = items.iter().position(|&s| s == "Display units").unwrap();
    menu("Settings", &items, cursor as u32)
}

fn backup(board: Board, end: bool) -> Fb {
    let words = [
        "orbit", "lantern", "cactus", "velvet", "harbor", "glimpse", "tunnel", "pepper", "anchor",
        "meadow", "fossil", "ripple",
    ];
    let texts: Vec<_> = words
        .iter()
        .enumerate()
        .map(|(i, w)| format!("{:2}  {w}", i + 1))
        .collect();
    let mut lines = vec![if board == Board::Mk3 {
        Line::title("Write 12 words")
    } else {
        Line::body("Write 12 words").small().aside("1: BitCan")
    }];
    lines.extend(texts.iter().map(|s| Line::body(s).secret()));
    let mut view =
        ScrollView::build(&lines, 128, 64, FONTS).with_scramble(Scramble::new(0x5eed_1234));
    if end {
        view.set_off(view.max_off());
    }
    frame(|c| scroll::render(c, &view))
}

fn address() -> Fb {
    use anyd::codes::qr::{EcLevel, QrEncoder};
    let (mut scratch, mut storage) = ([0u8; 4096], [0u8; 4096]);
    let faces = (FONTS.body, FONTS.small);
    let mut best = None;
    let mut scale = 0;
    for level in [EcLevel::M, EcLevel::L] {
        let (grid, _) = QrEncoder::new()
            .encode_text_into(scenes::SAMPLE.as_bytes(), level, &mut scratch, &mut storage)
            .unwrap();
        let mut fb = Fb::new();
        let fit = widgets::qr_with_text(
            &mut fb,
            faces,
            FONTS.gap,
            grid.width(),
            |x, y| grid.get(x, y),
            scenes::SAMPLE,
            "",
        )
        .unwrap();
        if fit.scale > scale {
            best = Some(fb);
            scale = fit.scale;
        }
        if scale > 1 {
            break;
        }
    }
    best.unwrap()
}

fn pixels(fb: &Fb) -> Vec<u16> {
    (0..128 * 64)
        .map(|i| {
            if fb.get(i % 128, i / 128) {
                u16::MAX
            } else {
                0
            }
        })
        .collect()
}

fn available(board: Board, name: &str) -> bool {
    board != Board::Mk3 || !name.starts_with("tss-")
}

pub fn run(args: &Args) -> Result<()> {
    let mut options = String::new();
    let mut first = None;
    for &(name, about, render) in ALL {
        if !available(args.board, name) {
            continue;
        }
        if !args.filter.is_empty() && !args.filter.iter().any(|f| name.contains(f)) {
            continue;
        }
        if args.list {
            println!("{name:<18} {about}");
            continue;
        }
        if first.is_none() {
            std::fs::create_dir_all(&args.out)?;
            first = Some(name);
        }
        let bytes = png::encode::<128, 64>(&pixels(&render(args.board)), args.scale);
        let path = args.out.join(format!("{name}.png"));
        std::fs::write(&path, bytes).with_context(|| format!("writing {}", path.display()))?;
        println!("{}", path.display());
        let _ = write!(options, "<option value=\"{name}.png\">{about}</option>");
    }
    if args.list {
        return Ok(());
    }
    let Some(first) = first else {
        bail!("no scene matches {:?}; --list shows them", args.filter)
    };
    let board = match args.board {
        Board::Mk3 => "Mk3",
        Board::Mk4 => "Mk4",
        Board::Mk5 => "Mk5",
        Board::Q1 => unreachable!(),
    };
    let html = include_str!("mk.html")
        .replace("@board@", board)
        .replace("@options@", &options)
        .replace("@first@", first);
    let index = args.out.join("index.html");
    std::fs::write(&index, html)?;
    println!("{}", index.display());
    Ok(())
}

#[test]
fn oled_scenes_round_trip_to_panel_pixels() {
    let mut names = std::collections::HashSet::new();
    for &(name, _, render) in ALL {
        assert!(names.insert(name));
        for board in [Board::Mk3, Board::Mk4, Board::Mk5] {
            if !available(board, name) {
                continue;
            }
            png::check::<128, 64>(name, &pixels(&render(board)), &pixels(&render(board)));
        }
    }
}
