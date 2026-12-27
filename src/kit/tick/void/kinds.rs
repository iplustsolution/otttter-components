use crate::kit::tick::scenery::book::{ARCHIVE, CRANE, DATABASE, FILTER, FLAG, HOURGLASS, LOCK, OFFLINE, PLANT, PLUG, SEARCH, SERVER, TASKS, TRASH};
use crate::kit::tick::scenery::{Known, Scene};
use crate::Color;

const fn kind(name: &'static str, title: &'static str, text: &'static str, cta: &'static str, color: Color, art: Scene) -> Known {
    Known { name, code: "", title, text, cta, color, art }
}

pub const KINDS: [Known; 14] = [
    kind("first", "Nothing here yet", "Add the first one and it shows up here.", "open", Color::Default, PLANT),
    kind("nomatch", "No results", "Check the spelling, or try a shorter word.", "wipe", Color::Default, SEARCH),
    kind("filtered", "Nothing matches these filters", "Everything is still there. The filters hide it.", "clear", Color::Default, FILTER),
    kind("done", "All done", "Nothing is waiting for you. Enjoy the quiet.", "open", Color::Success, TASKS),
    kind("denied", "You cannot see this", "Ask the owner for access. They can let you in within a minute.", "ask", Color::Warning, LOCK),
    kind("broken", "This did not load", "The mistake is on our side. Your data is safe.", "again", Color::Danger, SERVER),
    kind("offline", "You are offline", "This part needs the internet. It loads when you are back.", "again", Color::Default, OFFLINE),
    kind("deleted", "This was deleted", "Somebody moved it to the trash. It can still be brought back.", "open", Color::Default, TRASH),
    kind("archived", "This is in the archive", "You can read it, but nobody can change it.", "open", Color::Default, ARCHIVE),
    kind("soon", "Coming soon", "We are still building this. It opens when it is good.", "open", Color::Info, CRANE),
    kind("limit", "You have used it all", "Your plan is full. Remove something, or take a bigger plan.", "upgrade", Color::Warning, DATABASE),
    kind("connect", "Nothing is connected", "Connect a service and its data shows up here.", "connect", Color::Default, PLUG),
    kind("waiting", "Waiting for others", "The others still have to answer. We tell you when they do.", "open", Color::Info, HOURGLASS),
    kind("setup", "One thing is missing", "Finish the setup, then this place comes to life.", "setup", Color::Default, FLAG),
];
