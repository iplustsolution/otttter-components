#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TabWord {
    Close,
    Add,
}

const TONGUES: [(&str, &str, &str); 15] = [
    ("en", "Close", "New tab"),
    ("es", "Cerrar", "Nueva pestaña"),
    ("fr", "Fermer", "Nouvel onglet"),
    ("de", "Schließen", "Neuer Tab"),
    ("it", "Chiudi", "Nuova scheda"),
    ("pt", "Fechar", "Nova aba"),
    ("nl", "Sluiten", "Nieuw tabblad"),
    ("pl", "Zamknij", "Nowa karta"),
    ("tr", "Kapat", "Yeni sekme"),
    ("ru", "Закрыть", "Новая вкладка"),
    ("hi", "बंद करें", "नया टैब"),
    ("ar", "إغلاق", "علامة تبويب جديدة"),
    ("ja", "閉じる", "新しいタブ"),
    ("zh", "关闭", "新标签"),
    ("ko", "닫기", "새 탭"),
];

pub fn word(lang: Option<&str>, which: TabWord) -> &'static str {
    let code = lang.unwrap_or("en").trim().to_lowercase();
    let short = code.split(['-', '_']).next().unwrap_or_default();
    let (_, close, add) = TONGUES.iter().find(|(known, ..)| *known == short).unwrap_or(&TONGUES[0]);
    match which {
        TabWord::Close => close,
        TabWord::Add => add,
    }
}
