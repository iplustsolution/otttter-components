#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SkipWord {
    Jump,
    Title,
    Content,
    Menu,
    Search,
    Footer,
    Sidebar,
    Contents,
    Comments,
    Filters,
    Results,
    Form,
    Help,
}

const TONGUES: [(&str, &str); 15] = [
    ("en", "Skip to content|Skip to|Content|Menu|Search|Footer|Sidebar|On this page|Comments|Filters|Results|Form|Help"),
    ("es", "Saltar al contenido|Saltar a|Contenido|Menú|Búsqueda|Pie de página|Barra lateral|En esta página|Comentarios|Filtros|Resultados|Formulario|Ayuda"),
    ("fr", "Aller au contenu|Aller à|Contenu|Menu|Recherche|Pied de page|Barre latérale|Sur cette page|Commentaires|Filtres|Résultats|Formulaire|Aide"),
    ("de", "Zum Inhalt springen|Springen zu|Inhalt|Menü|Suche|Fußzeile|Seitenleiste|Auf dieser Seite|Kommentare|Filter|Ergebnisse|Formular|Hilfe"),
    ("it", "Vai al contenuto|Vai a|Contenuto|Menu|Ricerca|Piè di pagina|Barra laterale|In questa pagina|Commenti|Filtri|Risultati|Modulo|Aiuto"),
    ("pt", "Ir para o conteúdo|Ir para|Conteúdo|Menu|Busca|Rodapé|Barra lateral|Nesta página|Comentários|Filtros|Resultados|Formulário|Ajuda"),
    ("nl", "Naar de inhoud|Ga naar|Inhoud|Menu|Zoeken|Voettekst|Zijbalk|Op deze pagina|Reacties|Filters|Resultaten|Formulier|Hulp"),
    ("pl", "Przejdź do treści|Przejdź do|Treść|Menu|Wyszukiwanie|Stopka|Panel boczny|Na tej stronie|Komentarze|Filtry|Wyniki|Formularz|Pomoc"),
    ("tr", "İçeriğe geç|Şuraya geç|İçerik|Menü|Arama|Alt bilgi|Kenar çubuğu|Bu sayfada|Yorumlar|Filtreler|Sonuçlar|Form|Yardım"),
    ("ru", "Перейти к содержимому|Перейти к разделу|Содержимое|Меню|Поиск|Подвал|Боковая панель|На этой странице|Комментарии|Фильтры|Результаты|Форма|Справка"),
    ("hi", "मुख्य सामग्री पर जाएँ|यहाँ जाएँ|सामग्री|मेन्यू|खोज|फ़ुटर|साइडबार|इस पेज पर|टिप्पणियाँ|फ़िल्टर|नतीजे|फ़ॉर्म|मदद"),
    ("ar", "انتقل إلى المحتوى|انتقل إلى|المحتوى|القائمة|البحث|التذييل|الشريط الجانبي|في هذه الصفحة|التعليقات|عوامل التصفية|النتائج|النموذج|المساعدة"),
    ("ja", "本文へ移動|移動先|本文|メニュー|検索|フッター|サイドバー|このページの内容|コメント|絞り込み|結果|フォーム|ヘルプ"),
    ("zh", "跳到正文|跳到|正文|菜单|搜索|页脚|侧边栏|本页内容|评论|筛选|结果|表单|帮助"),
    ("ko", "본문으로 건너뛰기|이동할 곳|본문|메뉴|검색|바닥글|사이드바|이 페이지의 내용|댓글|필터|결과|양식|도움말"),
];

fn short(lang: &str) -> String {
    lang.trim().split(['-', '_']).next().unwrap_or_default().to_ascii_lowercase()
}

pub fn word(lang: Option<&str>, which: SkipWord) -> &'static str {
    let code = lang.map(short).unwrap_or_default();
    let (_, all) = TONGUES.iter().find(|(known, _)| *known == code).unwrap_or(&TONGUES[0]);
    all.split('|').nth(which as usize).unwrap_or_default()
}

pub fn spoken(lang: Option<&str>) -> Option<&'static str> {
    let code = short(lang?);
    TONGUES.iter().map(|(known, _)| *known).find(|known| *known == code)
}

pub fn place(lang: Option<&str>, id: &str) -> String {
    let which = match id.to_ascii_lowercase().as_str() {
        "main" | "content" | "main-content" => SkipWord::Content,
        "nav" | "menu" | "navigation" => SkipWord::Menu,
        "search" => SkipWord::Search,
        "footer" => SkipWord::Footer,
        "sidebar" | "aside" => SkipWord::Sidebar,
        "toc" | "contents" => SkipWord::Contents,
        "comments" => SkipWord::Comments,
        "filters" => SkipWord::Filters,
        "results" => SkipWord::Results,
        "form" => SkipWord::Form,
        "help" => SkipWord::Help,
        _ => return named(id),
    };
    word(lang, which).into()
}

fn named(id: &str) -> String {
    let text = id.trim_matches('/').rsplit('/').next().unwrap_or_default().replace(['-', '_'], " ");
    let mut letters = text.trim().chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => id.into(),
    }
}
