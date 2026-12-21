use super::{Scene, settings};
use catcard_ui::{menu::mk_setting, scroll::Line};

pub(super) const SCENES: &[Scene] = &[
    ("settings", "Settings with values", |board| {
        settings(board, "Display units", |item, id| row(item, id, false))
    }),
    ("settings-wide", "Long timeout and no fee limit", |board| {
        settings(board, "Max network fee", |item, id| row(item, id, true))
    }),
];

fn row(item: &str, id: u32, wide: bool) -> Line<'_> {
    let value = match item {
        "Idle timeout" if wide => "Logout 1440m",
        "Max network fee" if wide => "No limit",
        "Idle timeout" => "Logout 30m",
        "Display units" => "BTC",
        "Max network fee" => "10%",
        "SLIP-132 export" | "NFC Push Tx" => "Off",
        "Menu wrapping" => "On",
        _ => return Line::item(item, id).wrapped(),
    };
    mk_setting(item, id, value)
}
