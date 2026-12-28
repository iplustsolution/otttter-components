#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MegaWord {
    Menu,
    Close,
    Sections,
}

const TONGUES: [(&str, &str); 15] = [
    ("en", "Menu|Close menu|Sections"),
    ("es", "Menú|Cerrar menú|Secciones"),
    ("fr", "Menu|Fermer le menu|Sections"),
    ("de", "Menü|Menü schließen|Bereiche"),
    ("it", "Menu|Chiudi menu|Sezioni"),
    ("pt", "Menu|Fechar menu|Seções"),
    ("nl", "Menu|Menu sluiten|Onderdelen"),
    ("pl", "Menu|Zamknij menu|Sekcje"),
    ("tr", "Menü|Menüyü kapat|Bölümler"),
    ("ru", "Меню|Закрыть меню|Разделы"),
    ("hi", "मेन्यू|मेन्यू बंद करें|अनुभाग"),
    ("ar", "القائمة|إغلاق القائمة|الأقسام"),
    ("ja", "メニュー|メニューを閉じる|セクション"),
    ("zh", "菜单|关闭菜单|分区"),
    ("ko", "메뉴|메뉴 닫기|섹션"),
];

pub fn mega_word(lang: Option<&str>, which: MegaWord) -> &'static str {
    let code = lang.unwrap_or("en").trim().to_lowercase();
    let short = code.split(['-', '_']).next().unwrap_or_default();
    let (_, all) = TONGUES.iter().find(|(known, _)| *known == short).unwrap_or(&TONGUES[0]);
    all.split('|').nth(which as usize).unwrap_or_default()
}
