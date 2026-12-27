use crate::icons::{self, Icon};
use crate::Color;

pub struct Kind {
    pub name: &'static str,
    pub icon: fn() -> Icon,
    pub color: Color,
    pub label: &'static str,
    pub text: &'static str,
    pub cta: &'static str,
    pub dot: bool,
    pub urgent: bool,
}

const fn kind(name: &'static str, icon: fn() -> Icon, color: Color, label: &'static str, text: &'static str) -> Kind {
    Kind { name, icon, color, label, text, cta: "", dot: false, urgent: false }
}

pub const KINDS: [Kind; 28] = [
    kind("announcement", icons::megaphone, Color::Primary, "", ""),
    kind("launch", icons::rocket, Color::Violet, "New", ""),
    kind("sale", icons::tag, Color::Rose, "Sale", ""),
    kind("shipping", icons::truck, Color::Emerald, "", "Free shipping on every order this week."),
    Kind { urgent: true, ..kind("maintenance", icons::wrench, Color::Amber, "Maintenance", "We are improving things tonight. Some pages may be slow.") },
    Kind { dot: true, urgent: true, ..kind("incident", icons::triangle_exclamation_point, Color::Red, "Incident", "Some people cannot sign in. We are working on it.") },
    kind("resolved", icons::circle_check, Color::Emerald, "Resolved", "Everything works again. Thank you for waiting."),
    Kind { cta: "Reload", ..kind("update", icons::refresh_cw, Color::Blue, "", "A new version is ready.") },
    Kind { urgent: true, ..kind("offline", icons::wifi_off, Color::Default, "", "You are offline. Your changes wait here until the connection is back.") },
    kind("online", icons::wifi, Color::Emerald, "", "You are back online."),
    kind("draft", icons::pencil, Color::Amber, "Draft", "Only you can see this page."),
    kind("preview", icons::eye, Color::Violet, "Preview", "This is how the page will look."),
    kind("staging", icons::construction, Color::Amber, "Staging", "This is a test system. Nothing here is real."),
    Kind { urgent: true, ..kind("production", icons::flag, Color::Red, "Production", "Changes are live at once.") },
    kind("viewas", icons::eye, Color::Violet, "", "You see the site as somebody else."),
    kind("trial", icons::timer, Color::Indigo, "Trial", ""),
    Kind { cta: "Update card", urgent: true, ..kind("billing", icons::credit_card, Color::Red, "", "Your last payment did not go through.") },
    Kind { dot: true, ..kind("live", icons::radio, Color::Red, "Live", "") },
    kind("event", icons::calendar_days, Color::Indigo, "", ""),
    kind("survey", icons::message_circle, Color::Default, "", "How likely are you to tell a friend about us?"),
    Kind { cta: "Send again", ..kind("email", icons::mail, Color::Sky, "", "Please confirm your email address.") },
    Kind { cta: "Join", ..kind("newsletter", icons::mail, Color::Default, "", "One good email a month. No noise.") },
    kind("region", icons::globe, Color::Default, "", "It looks like you are in another country."),
    Kind { cta: "Open", ..kind("app", icons::smartphone, Color::Default, "", "") },
    kind("cookies", icons::cookie, Color::Default, "", "Some cookies keep the site working. Others help us make it better, and those are up to you."),
    kind("security", icons::shield_check, Color::Emerald, "", ""),
    kind("stars", icons::star, Color::Default, "", ""),
    kind("hiring", icons::briefcase, Color::Indigo, "", ""),
];

pub fn known(name: &str) -> Option<&'static Kind> {
    let name = name.trim();
    KINDS.iter().find(|kind| kind.name.eq_ignore_ascii_case(name))
}
