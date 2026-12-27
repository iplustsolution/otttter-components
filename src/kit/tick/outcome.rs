pub mod bars;
pub mod digits;
pub mod draw;
pub mod kinds;
pub mod near;
pub mod tongues;

use super::scenery::item::SceneItems;
use super::scenery::{known, Known};
use super::void::Empty;
use crate::kit::alert::item::Lasting;
use crate::kit::sect::Bell;

props! {
    Status [
        "notfound", "error", "forbidden", "success", "empty", "maintenance", "plain",
        "badrequest", "unauthorized", "paywall", "method", "timeout", "conflict", "gone", "toolarge", "teapot", "invalid", "toomany", "legal", "notbuilt", "gateway", "busy", "slow",
        "paid", "declined", "pending", "refunded", "ordered", "booked", "sent", "invited", "welcome", "checkmail", "verified", "expired", "signedout", "newpassword",
        "unsubscribed", "goodbye", "subscribed", "cancelled", "trialover", "uploaded", "partly", "deployed", "exported", "received", "voted", "scored", "levelup",
        "waitlist", "region", "oldbrowser", "update", "scheduled",
        "ticket", "receipt", "poster", "inside", "mosaic",
        "push", "confetti", "print",
    ] {
        code: String,
        code_look: String,
        code_class: String,
        mark: String,
        amount: String,
        amount_text: String,
        receipt: SceneItems,
        receipt_title: String,
        receipt_class: String,
        barcode: String,
        aside: N,
        aside_class: String,
        from: String,
        pages: SceneItems,
        search: String,
        next: String,
        after: Lasting,
        request: String,
        details: String,
        details_title: String,
        rate: String,
        onrate: Bell<u8>,
        save: String,
        share: String,
    } over Empty
}

impl<N> Status<N> {
    pub const fn kind(name: &str) -> Option<Known> {
        match known(&kinds::KINDS, name) {
            None => Empty::<N>::kind(name),
            found => found,
        }
    }

    pub const fn numbered(written: &str) -> Option<Known> {
        let written = written.as_bytes();
        let quotes = if !written.is_empty() && written[0] == b'"' { 1 } else { 0 };
        let mut at = 0;
        while at < kinds::KINDS.len() {
            let code = kinds::KINDS[at].code.as_bytes();
            let mut same = !code.is_empty() && written.len() == code.len() + 2 * quotes;
            let mut step = 0;
            while same && step < code.len() {
                same = code[step] == written[quotes + step];
                step += 1;
            }
            if same {
                return Some(kinds::KINDS[at]);
            }
            at += 1;
        }
        None
    }

    pub fn say(lang: &str, key: &str) -> Option<&'static str> {
        tongues::say(lang, key)
    }
}

#[macro_export]
macro_rules! result {
    (@view $p:ident $a:tt $b:tt []) => { $crate::__scene!(@light Status $p $a) };
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__scene!(@rich Status $p $a) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start result Status; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start result Status; $($t)*) };
}
