use super::{Scene, address, label, menu, settings};

pub(super) const SCENES: &[Scene] = &[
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
            label,
        )
    }),
    ("settings-labels", "Settings without values", |board| {
        settings(board, "Display units", label)
    }),
    ("address-qr", "Receiving address", |_| address()),
];
