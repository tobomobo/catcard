use super::{Board, Scene, frame};
use catcard_ui::explorer::Explorer;

pub(super) const SCENES: &[Scene] = &[
    ("address-explorer", "Receiving address controls", |board| {
        frame(|c| {
            Explorer {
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
            Explorer {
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
];
