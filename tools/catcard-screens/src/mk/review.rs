use super::{Fb, Scene, frame};
use crate::tx::{
    Example::{self, *},
    tx_step,
};

pub(super) const SCENES: &[Scene] = &[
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
];

fn tx(example: Example, step: usize) -> Fb {
    tx_step(example, step, true, |screen| {
        frame(|c| catcard_ui::txreview::mk::draw(c, screen).unwrap())
    })
}
