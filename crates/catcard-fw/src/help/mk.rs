//! Scrollable OLED help. Each section must fit in the 64 wrapped rows of a view.
use catcard_ui::scroll::Line;

pub(super) const MAIN_DOC: &[Line<'_>] = &[
    Line::title("Help"),
    Line::reading("Sign a payment, message or file. You still need to broadcast a signed payment."),
    #[cfg(not(feature = "board-mk3"))]
    Line::reading("Start HSM Mode to use a saved policy."),
    Line::reading("Use Addresses to check a receiving address."),
    Line::reading("Utils has backups, files, exports and upgrades."),
    Line::reading("Derive switches wallets. Check the fingerprint at the top."),
    Line::reading("Use Type Passwords to type a BIP-85 password over USB in keyboard mode."),
    Line::reading("Open Settings for login, fees and device details."),
    Line::reading("Logout ends this session."),
];

pub(super) const SETTINGS_DOC: &[Line<'_>] = &[
    Line::title("Settings help"),
    Line::reading("Login lets you change or test your PIN, scramble keys or set a delay."),
    Line::reading("Each passphrase opens a different wallet."),
    Line::reading("Multisig lists wallets you co-sign for."),
    #[cfg(not(feature = "board-mk3"))]
    Line::reading("Spending Policy limits what you can sign."),
    Line::reading(
        "Set logout time, units, fee limit, SLIP-132 export and menu wrapping per wallet.",
    ),
    Line::reading("Hardware On/Off controls USB and keyboard mode."),
    #[cfg(not(feature = "board-mk3"))]
    Line::reading("NFC Tx sets the link used to broadcast a signed payment."),
    #[cfg(feature = "multichain")]
    Line::reading("Use Chains to choose and order coins."),
    Line::reading(
        "Danger zone has seed tools and network options. Set High-Water is irreversible.",
    ),
    Line::reading("About shows your firmware and device identity."),
    Line::reading("Debug has tests. Warm Reset restarts the device."),
];

pub(super) const UTILS_DOC: &[Line<'_>] = &[
    Line::title("Utils help"),
    Line::reading("Analyze RNG checks random sources."),
    Line::reading("USB Drive lets a computer access storage."),
    Line::reading("Export wallet shares public keys and descriptors. Your seed stays private."),
    Line::reading("Backup saves or restores an encrypted wallet file."),
    #[cfg(not(feature = "board-mk3"))]
    Line::reading("Paper wallet saves a separate key on the card."),
    Line::reading("Browse files on the card or USB drive."),
    Line::reading("SD card shows card details, password lock and encryption."),
    Line::reading("Format erases the selected storage."),
    Line::reading("Delete PSBTs wipes spent transaction files."),
    #[cfg(feature = "games")]
    Line::reading("Games run without wallet keys."),
    Line::reading("WIF Store holds keys outside your seed."),
    #[cfg(not(feature = "board-mk3"))]
    Line::reading("NFC Tools sends and receives data by tap."),
    Line::reading("Upgrade Firmware installs a signed image."),
];
