use super::{Scene, settings};
use catcard_ui::{menu::mk_setting, scroll::Line};

pub(super) const SCENES: &[Scene] = &[("settings", "Settings with values", |board| {
    settings(board, |item, id| {
        let value = match item {
            "Idle timeout" => "Logout 30m",
            "Display units" => "BTC",
            "Max network fee" => "10%",
            "SLIP-132 export" | "NFC Push Tx" => "Off",
            "Menu wrapping" => "On",
            _ => return Line::item(item, id).wrapped(),
        };
        mk_setting(item, id, value)
    })
})];
