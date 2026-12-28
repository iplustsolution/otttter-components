#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DockWord {
    Tabs,
    More,
    New,
    Hold,
}

const TONGUES: [(&str, &str); 15] = [
    ("en", "Tabs|More|new|Press and hold for more"),
    ("es", "Pestañas|Más|nuevo|Mantén pulsado para ver más"),
    ("fr", "Onglets|Plus|nouveau|Maintenez appuyé pour en voir plus"),
    ("de", "Tabs|Mehr|neu|Gedrückt halten für mehr"),
    ("it", "Schede|Altro|nuovo|Tieni premuto per altro"),
    ("pt", "Abas|Mais|novo|Mantenha pressionado para ver mais"),
    ("nl", "Tabbladen|Meer|nieuw|Houd ingedrukt voor meer"),
    ("pl", "Karty|Więcej|nowe|Przytrzymaj, aby zobaczyć więcej"),
    ("tr", "Sekmeler|Daha fazla|yeni|Daha fazlası için basılı tut"),
    ("ru", "Вкладки|Ещё|новое|Удерживайте, чтобы увидеть больше"),
    ("hi", "टैब|और|नया|और देखने के लिए दबाए रखें"),
    ("ar", "علامات التبويب|المزيد|جديد|اضغط مطولاً لعرض المزيد"),
    ("ja", "タブ|その他|新着|長押しでさらに表示"),
    ("zh", "标签|更多|新|长按查看更多"),
    ("ko", "탭|더보기|새 항목|길게 눌러 더보기"),
];

pub fn word(lang: Option<&str>, which: DockWord) -> &'static str {
    let code = lang.unwrap_or("en").trim().to_lowercase();
    let short = code.split(['-', '_']).next().unwrap_or_default();
    let (_, all) = TONGUES.iter().find(|(known, _)| *known == short).unwrap_or(&TONGUES[0]);
    all.split('|').nth(which as usize).unwrap_or_default()
}
