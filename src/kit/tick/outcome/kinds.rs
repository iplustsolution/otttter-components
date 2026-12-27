use crate::kit::tick::scenery::book::{
    ARCHIVE, BANK, BELL, BROWSER, CALENDAR, CARD, CAT, CHART, CLOUD, COFFEE, CRANE, DATABASE, DOWNLOAD, FLAG, GIFT, HOURGLASS, INVOICE, LINK, LOCK, MAIL, MAP, MOON, OFFLINE, ORDERS, PHONE, PLANE, PLANT, PLUG, ROBOT,
    ROCKET, SERVER, SHIELD, SIGN, SPACE, STAR, TASKS, TICKET, TROPHY, UPLOAD, USERS, WALLET,
};
use crate::kit::tick::scenery::{Known, Scene};
use crate::Color;

const fn page(name: &'static str, code: &'static str, words: (&'static str, &'static str), cta: &'static str, color: Color, art: Scene) -> Known {
    Known { name, code, title: words.0, text: words.1, cta, color, art }
}

const fn end(name: &'static str, words: (&'static str, &'static str), cta: &'static str, color: Color, art: Scene) -> Known {
    page(name, "", words, cta, color, art)
}

pub const NOTFOUND: Known = page("notfound", "404", ("Page not found", "Sorry, we couldn't find the page you're looking for. It may have moved, or the link may be wrong."), "home", Color::Primary, SPACE);

pub const KINDS: [Known; 56] = [
    NOTFOUND,
    page("error", "500", ("Something went wrong", "An error happened on our side. Please try again in a moment."), "again", Color::Red, SERVER),
    page("forbidden", "403", ("Access denied", "You don't have permission to see this page. Ask the owner for access."), "ask", Color::Amber, LOCK),
    end("success", ("All done!", "Your changes have been saved."), "continue", Color::Emerald, TASKS),
    end("empty", ("Nothing here yet", "When there is something to show, it will appear here."), "open", Color::Stone, PLANT),
    end("maintenance", ("Down for maintenance", "We're making things better. We'll be back shortly."), "status", Color::Sky, CRANE),
    end("offline", ("You're offline", "Check your internet connection, then try again."), "again", Color::Stone, OFFLINE),
    page("badrequest", "400", ("We could not read that", "The address or the form was not complete. Go back and try once more."), "back", Color::Amber, LINK),
    page("unauthorized", "401", ("Please sign in", "This page is only for people we know. Sign in and we bring you right back."), "signin", Color::Violet, LOCK),
    page("paywall", "402", ("This one needs a plan", "Your plan does not include this page. A bigger one does."), "upgrade", Color::Violet, WALLET),
    page("method", "405", ("That does not work here", "The page is fine, but it cannot be used this way. Go back and take another way in."), "back", Color::Amber, SIGN),
    page("timeout", "408", ("That took too long", "Your connection was slower than we could wait. Nothing was lost."), "again", Color::Amber, HOURGLASS),
    page("conflict", "409", ("Somebody was faster", "This was changed while you were working on it. Load the new version and add your part."), "update", Color::Amber, USERS),
    page("gone", "410", ("This page is gone", "It was here once and was taken down for good."), "home", Color::Stone, ARCHIVE),
    page("toolarge", "413", ("That is too big", "Choose a smaller file, or split it into parts."), "back", Color::Amber, DATABASE),
    page("teapot", "418", ("I'm a teapot", "This server makes tea. For coffee, please ask another one."), "home", Color::Pink, COFFEE),
    page("invalid", "422", ("Something does not add up", "One of the answers cannot be right. Go back and have a look."), "back", Color::Amber, TASKS),
    page("toomany", "429", ("Slow down a little", "You asked for more than we can bring at once. Wait a moment, then go on."), "again", Color::Amber, COFFEE),
    page("legal", "451", ("We may not show this", "The law where you are does not allow it."), "home", Color::Stone, BANK),
    page("notbuilt", "501", ("Not built yet", "We know this belongs here. It is on our list."), "home", Color::Sky, CRANE),
    page("gateway", "502", ("Two of our servers lost each other", "They are already looking. Try again in a moment."), "again", Color::Red, PLUG),
    page("busy", "503", ("A lot is going on", "Too many people came at once. We are making room."), "again", Color::Amber, SERVER),
    page("slow", "504", ("No answer in time", "One of our servers is still thinking. Try again in a moment."), "again", Color::Red, HOURGLASS),
    end("paid", ("Payment received", "Thank you. The receipt is on its way to your inbox."), "continue", Color::Emerald, WALLET),
    end("declined", ("The payment did not go through", "Your bank said no. Nothing was charged. Try another card, or ask your bank."), "again", Color::Red, CARD),
    end("pending", ("Waiting for your bank", "This can take a minute. You may close the page, we write to you."), "status", Color::Sky, BANK),
    end("refunded", ("Your money is on its way back", "It arrives in 3 to 5 working days, on the card you paid with."), "view", Color::Emerald, WALLET),
    end("ordered", ("Your order is in", "We pack it now and tell you when it leaves."), "track", Color::Emerald, ORDERS),
    end("booked", ("You are booked", "We keep your place. Everything you need is in your inbox."), "view", Color::Emerald, CALENDAR),
    end("sent", ("Message sent", "Thank you. We answer within one working day."), "home", Color::Emerald, PLANE),
    end("invited", ("The invitations are out", "We tell you as soon as somebody joins."), "continue", Color::Emerald, USERS),
    end("welcome", ("Welcome! Good to have you", "Your account is ready. Let us show you around."), "continue", Color::Violet, ROCKET),
    end("checkmail", ("Check your mail", "We sent you a link. It works for 15 minutes."), "mail", Color::Sky, MAIL),
    end("verified", ("Your address is confirmed", "Thank you. You can close this page or go on."), "continue", Color::Emerald, SHIELD),
    end("expired", ("This link is too old", "Links work only for a short time, to keep you safe. We gladly send a new one."), "renew", Color::Amber, HOURGLASS),
    end("signedout", ("You were signed out", "You were away for a while, so we locked the door. Your work is saved."), "signin", Color::Violet, MOON),
    end("newpassword", ("New password saved", "Use it the next time you sign in. All other devices were signed out."), "continue", Color::Emerald, LOCK),
    end("unsubscribed", ("You are off the list", "No more letters from us. You can come back at any time."), "undo", Color::Stone, BELL),
    end("goodbye", ("Your account is deleted", "Everything was removed. Thank you for the time with us."), "home", Color::Stone, PLANE),
    end("subscribed", ("You are in", "Your plan starts today. You can change or stop it at any time."), "continue", Color::Violet, STAR),
    end("cancelled", ("Your plan is cancelled", "You can use everything until the end of the month you paid for."), "undo", Color::Stone, MOON),
    end("trialover", ("Your trial is over", "Your work is still here. Choose a plan and go on where you stopped."), "upgrade", Color::Violet, HOURGLASS),
    end("uploaded", ("Upload finished", "All files arrived safely."), "view", Color::Emerald, UPLOAD),
    end("partly", ("Almost everything arrived", "A few rows could not be read. The rest is saved."), "view", Color::Amber, CHART),
    end("deployed", ("You are live", "The new version is out, everywhere in the world."), "view", Color::Emerald, ROCKET),
    end("exported", ("Your export is ready", "The download starts by itself. The link works for 24 hours."), "view", Color::Emerald, DOWNLOAD),
    end("received", ("We have your answers", "Thank you for the time you took."), "home", Color::Emerald, INVOICE),
    end("voted", ("Your vote is counted", "The result comes out when the vote closes."), "view", Color::Emerald, FLAG),
    end("scored", ("Well done!", "You reached the end. This is what you got."), "continue", Color::Violet, TROPHY),
    end("levelup", ("Level up!", "You earned this one. The next level is open."), "continue", Color::Violet, TROPHY),
    end("waitlist", ("You are on the list", "We let people in week by week. You hear from us."), "share", Color::Violet, TICKET),
    end("soon", ("Opening soon", "We put the last screws in. Come back for the first day."), "home", Color::Violet, GIFT),
    end("region", ("Not in your country yet", "We are working on it. Tell us that you want it."), "contact", Color::Stone, MAP),
    end("oldbrowser", ("Your browser is too old", "Update it and this page opens. It takes two minutes."), "update", Color::Amber, BROWSER),
    end("update", ("A new version is here", "Update to get what is new. Your work is safe."), "update", Color::Sky, PHONE),
    end("scheduled", ("It is planned", "It goes out by itself at the right time."), "view", Color::Emerald, CALENDAR),
];

pub const OTHER_WINDOWS: [Scene; 4] = [CAT, ROBOT, MOON, CLOUD];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Tick,
    Cross,
    Alert,
    Wait,
}

impl Mark {
    pub fn named(name: &str) -> Option<Mark> {
        match name.trim() {
            "tick" | "check" => Some(Mark::Tick),
            "cross" | "x" => Some(Mark::Cross),
            "alert" | "!" => Some(Mark::Alert),
            "wait" | "clock" => Some(Mark::Wait),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Mark::Tick => "tick",
            Mark::Cross => "cross",
            Mark::Alert => "alert",
            Mark::Wait => "wait",
        }
    }

    pub fn usual(kind: &str) -> Option<(Mark, bool)> {
        match kind {
            "success" | "paid" | "verified" | "received" | "newpassword" => Some((Mark::Tick, true)),
            "ordered" | "booked" | "sent" | "refunded" | "uploaded" | "deployed" | "exported" | "voted" | "scheduled" | "subscribed" | "invited" => Some((Mark::Tick, false)),
            "declined" => Some((Mark::Cross, true)),
            "pending" => Some((Mark::Wait, true)),
            "expired" | "partly" | "trialover" | "oldbrowser" => Some((Mark::Alert, false)),
            _ => None,
        }
    }
}