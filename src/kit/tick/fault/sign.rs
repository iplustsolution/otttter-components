const SIGNS: [(&str, &str); 26] = [
    ("tick", "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2ZM8 12.500l3 3 5-6.500"),
    ("blank", "M4 20h16M12 4v11M9 4h6M9 15h6"),
    ("at", "M8 12a4 4 0 1 0 8 0a4 4 0 1 0-8 0ZM16 8v5a3 3 0 0 0 6 0v-1a10 10 0 1 0-4 8"),
    ("short", "M3 12h6M21 12h-6M6 8l4 4-4 4M18 8l-4 4 4 4"),
    ("long", "M3 12h18M7 8l-4 4 4 4M17 8l4 4-4 4"),
    ("number", "M4 9h16M4 15h16M10 3 8 21M16 3l-2 18"),
    ("date", "M8 2v4M16 2v4M5 4h14a2 2 0 0 1 2 2v13a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2ZM3 10h18"),
    ("differ", "M5 9h14M5 15h14M18 4 6 20"),
    ("taken", "M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M5 7a4 4 0 1 0 8 0a4 4 0 1 0-8 0ZM17 8l5 5M22 8l-5 5"),
    ("lock", "M4 11h16v10H4zM8 11V7a4 4 0 0 1 8 0v4"),
    ("file", "M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8l6 6v12a2 2 0 0 1-2 2zM14 2v6h6"),
    ("image", "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2ZM21 15l-5-5L5 21M9 8.500h.01"),
    ("card", "M4 5h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2ZM2 10h20"),
    ("limit", "M4 4v16M20 4v16M8 12h8M13 9l3 3-3 3"),
    ("server", "M4 3h16a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2ZM4 14h16a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2ZM6 6.500h.01M6 17.500h.01"),
    ("offline", "M12 20h.01M8.500 16.400a5 5 0 0 1 7 0M5 12.900a10 10 0 0 1 5.200-2.700M19 12.900a10 10 0 0 0-2-1.600M2 8.800a15 15 0 0 1 4.200-2.600M22 8.800a15 15 0 0 0-11.300-3.700M2 2l20 20"),
    ("key", "M7 21a4 4 0 1 0 0-8a4 4 0 1 0 0 8ZM10 14l9-9M15 9l3 3"),
    ("time", "M2 12a10 10 0 1 0 20 0a10 10 0 1 0-20 0ZM12 6v6l4 2"),
    ("choice", "M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0ZM11.500 12a.5.5 0 1 0 1 0a.5.5 0 1 0-1 0Z"),
    ("link", "M10 13a5 5 0 0 0 7.500.5l3-3a5 5 0 0 0-7-7l-1.700 1.700M14 11a5 5 0 0 0-7.500-.5l-3 3a5 5 0 0 0 7 7l1.700-1.700"),
    ("phone", "M7 2h10a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2ZM12 18h.01"),
    ("place", "M20 10c0 5-8 12-8 12S4 15 4 10a8 8 0 0 1 16 0ZM9.500 10a2.500 2.500 0 1 0 5 0a2.500 2.500 0 1 0-5 0Z"),
    ("person", "M7 8a5 5 0 1 0 10 0a5 5 0 1 0-10 0ZM20 21a8 8 0 0 0-16 0"),
    ("sides", "M16 3l4 4-4 4M20 7H4M8 21l-4-4 4-4M4 17h16"),
    ("warn", "M12 4v10M12 19.500h.01"),
    ("bulb", "M15 14c.2-1 .7-1.700 1.500-2.500A6 6 0 1 0 6 8c0 1 .2 2.200 1.500 3.500.7.7 1.300 1.500 1.500 2.500M9 18h6M10 22h4"),
];

const ALSO: [(&str, &str); 30] = [
    ("agree", "tick"),
    ("checkbox", "tick"),
    ("terms", "tick"),
    ("login", "key"),
    ("empty", "blank"),
    ("missing", "blank"),
    ("required", "blank"),
    ("format", "differ"),
    ("email", "at"),
    ("mismatch", "differ"),
    ("password", "lock"),
    ("upload", "file"),
    ("picture", "image"),
    ("photo", "image"),
    ("payment", "card"),
    ("range", "limit"),
    ("rule", "limit"),
    ("network", "offline"),
    ("permission", "lock"),
    ("expired", "time"),
    ("day", "date"),
    ("url", "link"),
    ("address", "place"),
    ("name", "person"),
    ("user", "person"),
    ("conflict", "sides"),
    ("warning", "warn"),
    ("hint", "bulb"),
    ("tip", "bulb"),
    ("choose", "choice"),
];

const PHRASES: [(&str, &str); 23] = [
    ("too long", "long"),
    ("at most", "long"),
    ("too short", "short"),
    ("at least", "short"),
    ("already", "taken"),
    ("is taken", "taken"),
    ("in use", "taken"),
    ("not match", "differ"),
    ("the same", "differ"),
    ("too large", "file"),
    ("too big", "file"),
    ("did not answer", "server"),
    ("went wrong", "server"),
    ("our side", "server"),
    ("offline", "offline"),
    ("no connection", "offline"),
    ("not allowed", "lock"),
    ("sign in", "key"),
    ("log in", "key"),
    ("expired", "time"),
    ("or more", "limit"),
    ("or less", "limit"),
    ("too high", "limit"),
];

const HIDDEN: [&str; 19] = [
    "password",
    "passwort",
    "passphrase",
    "passcode",
    "passwd",
    "kennwort",
    "mot de passe",
    "contrase\u{f1}a",
    "senha",
    "wachtwoord",
    "has\u{142}o",
    "\u{43f}\u{430}\u{440}\u{43e}\u{43b}\u{44c}",
    "\u{5bc6}\u{7801}",
    "\u{30d1}\u{30b9}\u{30ef}\u{30fc}\u{30c9}",
    "\u{be44}\u{bc00}\u{bc88}\u{d638}",
    "\u{643}\u{644}\u{645}\u{629} \u{627}\u{644}\u{645}\u{631}\u{648}\u{631}",
    "\u{92a}\u{93e}\u{938}\u{935}\u{930}\u{94d}\u{921}",
    "secret",
    "token",
];
const HIDDEN_WORDS: [&str; 7] = ["pin", "pwd", "cvc", "cvv", "otp", "ssn", "pass"];
const MONEY: [&str; 4] = ["card", "iban", "account number", "sort code"];

const WORDS: [(&str, &str); 77] = [
    ("password", "lock"),
    ("passphrase", "lock"),
    ("passcode", "lock"),
    ("pin", "lock"),
    ("tick", "tick"),
    ("checkbox", "tick"),
    ("rules", "tick"),
    ("consent", "tick"),
    ("email", "at"),
    ("mail", "at"),
    ("phone", "phone"),
    ("mobile", "phone"),
    ("date", "date"),
    ("birthday", "date"),
    ("birth", "date"),
    ("day", "date"),
    ("month", "date"),
    ("year", "date"),
    ("card", "card"),
    ("cvc", "card"),
    ("iban", "card"),
    ("payment", "card"),
    ("photo", "image"),
    ("picture", "image"),
    ("image", "image"),
    ("avatar", "image"),
    ("logo", "image"),
    ("file", "file"),
    ("upload", "file"),
    ("pdf", "file"),
    ("cv", "file"),
    ("document", "file"),
    ("passport", "file"),
    ("receipt", "file"),
    ("server", "server"),
    ("connection", "offline"),
    ("internet", "offline"),
    ("network", "offline"),
    ("permission", "lock"),
    ("time", "time"),
    ("hour", "time"),
    ("choose", "choice"),
    ("pick", "choice"),
    ("select", "choice"),
    ("accept", "tick"),
    ("agree", "tick"),
    ("terms", "tick"),
    ("link", "link"),
    ("url", "link"),
    ("website", "link"),
    ("domain", "link"),
    ("postcode", "place"),
    ("zip", "place"),
    ("address", "place"),
    ("street", "place"),
    ("city", "place"),
    ("town", "place"),
    ("country", "place"),
    ("number", "number"),
    ("code", "number"),
    ("digits", "number"),
    ("amount", "number"),
    ("price", "number"),
    ("name", "person"),
    ("username", "person"),
    ("type", "blank"),
    ("enter", "blank"),
    ("write", "blank"),
    ("fill", "blank"),
    ("add", "blank"),
    ("empty", "blank"),
    ("missing", "blank"),
    ("required", "blank"),
    ("title", "blank"),
    ("message", "blank"),
    ("answer", "blank"),
    ("text", "blank"),
];

pub fn known(name: &str) -> Option<&'static str> {
    let name = name.trim().to_ascii_lowercase();
    let own = |name: &str| SIGNS.iter().find(|(known, _)| *known == name).map(|(known, _)| *known);
    own(&name).or_else(|| ALSO.iter().find(|(also, _)| *also == name).and_then(|(_, known)| own(known)))
}

pub fn path(name: &str) -> &'static str {
    SIGNS.iter().find(|(known, _)| *known == name).map_or("", |(_, path)| *path)
}

fn parted(text: &str) -> Vec<&str> {
    text.split(|letter: char| !letter.is_alphanumeric()).filter(|word| !word.is_empty()).collect()
}

pub fn private(text: &str) -> bool {
    let text = text.to_lowercase();
    HIDDEN.iter().any(|word| text.contains(word)) || parted(&text).iter().any(|word| HIDDEN_WORDS.contains(word))
}

pub fn money(text: &str) -> bool {
    let text = text.to_lowercase();
    MONEY.iter().any(|word| text.contains(word))
}

fn worded(text: &str) -> Option<&'static str> {
    let words = parted(text);
    WORDS.iter().find(|(word, _)| words.contains(word)).map(|(_, sign)| *sign)
}

pub fn guess(name: &str, text: &str, field: &str) -> &'static str {
    let (name, text, field) = (name.to_lowercase(), text.to_lowercase(), field.to_lowercase());
    let own = worded(&name);
    PHRASES
        .iter()
        .find(|(phrase, _)| text.contains(phrase))
        .map(|(_, sign)| *sign)
        .filter(|sign| own != Some("lock") || !matches!(*sign, "short" | "long"))
        .or(own)
        .or_else(|| worded(&text).filter(|sign| *sign != "blank"))
        .or_else(|| worded(&field))
        .or_else(|| worded(&text))
        .unwrap_or(if text.contains('@') { "at" } else { "warn" })
}
