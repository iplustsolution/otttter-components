#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BarWord {
    Main,
    Menu,
    Skip,
    Close,
    Notice,
    Outside,
    Page,
}

const TONGUES: [(&str, &str); 15] = [
    ("en", "Main|Menu|Skip to content|Close the notice|Notice|opens in a new tab|Page"),
    ("es", "Principal|Menú|Saltar al contenido|Cerrar el aviso|Aviso|se abre en otra pestaña|Página"),
    ("fr", "Principale|Menu|Aller au contenu|Fermer l'annonce|Annonce|s'ouvre dans un nouvel onglet|Page"),
    ("de", "Hauptnavigation|Menü|Zum Inhalt springen|Hinweis schließen|Hinweis|öffnet in neuem Tab|Seite"),
    ("it", "Principale|Menu|Vai al contenuto|Chiudi l'avviso|Avviso|si apre in una nuova scheda|Pagina"),
    ("pt", "Principal|Menu|Ir para o conteúdo|Fechar o aviso|Aviso|abre em nova aba|Página"),
    ("nl", "Hoofdmenu|Menu|Naar de inhoud|Melding sluiten|Melding|opent in een nieuw tabblad|Pagina"),
    ("pl", "Główna|Menu|Przejdź do treści|Zamknij komunikat|Komunikat|otwiera się w nowej karcie|Strona"),
    ("tr", "Ana menü|Menü|İçeriğe geç|Duyuruyu kapat|Duyuru|yeni sekmede açılır|Sayfa"),
    ("ru", "Главная|Меню|К содержанию|Закрыть объявление|Объявление|откроется в новой вкладке|Страница"),
    ("hi", "मुख्य|मेनू|सामग्री पर जाएँ|सूचना बंद करें|सूचना|नए टैब में खुलता है|पृष्ठ"),
    ("ar", "الرئيسية|القائمة|انتقل إلى المحتوى|إغلاق الإشعار|إشعار|يفتح في علامة تبويب جديدة|الصفحة"),
    ("ja", "メイン|メニュー|本文へ移動|お知らせを閉じる|お知らせ|新しいタブで開く|ページ"),
    ("zh", "主导航|菜单|跳到正文|关闭通知|通知|在新标签页打开|页面"),
    ("ko", "주 메뉴|메뉴|본문으로 건너뛰기|알림 닫기|알림|새 탭에서 열림|페이지"),
];

pub fn word(lang: Option<&str>, which: BarWord) -> &'static str {
    let code = lang.unwrap_or("en").trim().to_lowercase();
    let short = code.split(['-', '_']).next().unwrap_or_default();
    let (_, all) = TONGUES.iter().find(|(known, _)| *known == short).unwrap_or(&TONGUES[0]);
    all.split('|').nth(which as usize).unwrap_or_default()
}
