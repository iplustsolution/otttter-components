#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Title,
    Find,
    Nothing,
    Copy,
    Copied,
    Parts,
    AllOpen,
    AllShut,
}

pub const TONGUES: [(&str, &str); 15] = [
    ("en", "On this page|Find a heading|No headings found|Copy link to {x}|Link copied|Parts of {x}|Open all|Close all"),
    ("es", "En esta página|Buscar un título|No hay títulos|Copiar enlace a {x}|Enlace copiado|Partes de {x}|Abrir todo|Cerrar todo"),
    ("fr", "Sur cette page|Chercher un titre|Aucun titre trouvé|Copier le lien vers {x}|Lien copié|Parties de {x}|Tout ouvrir|Tout fermer"),
    ("de", "Auf dieser Seite|Überschrift suchen|Keine Überschrift gefunden|Link zu {x} kopieren|Link kopiert|Teile von {x}|Alle öffnen|Alle schließen"),
    ("it", "In questa pagina|Cerca un titolo|Nessun titolo trovato|Copia il link a {x}|Link copiato|Parti di {x}|Apri tutto|Chiudi tutto"),
    ("pt", "Nesta página|Procurar um título|Nenhum título encontrado|Copiar link para {x}|Link copiado|Partes de {x}|Abrir tudo|Fechar tudo"),
    ("nl", "Op deze pagina|Kop zoeken|Geen koppen gevonden|Link naar {x} kopiëren|Link gekopieerd|Delen van {x}|Alles openen|Alles sluiten"),
    ("pl", "Na tej stronie|Szukaj nagłówka|Brak nagłówków|Kopiuj link do {x}|Skopiowano link|Części: {x}|Otwórz wszystko|Zamknij wszystko"),
    ("tr", "Bu sayfada|Başlık ara|Başlık bulunamadı|{x} bağlantısını kopyala|Bağlantı kopyalandı|{x} bölümleri|Tümünü aç|Tümünü kapat"),
    ("ru", "На этой странице|Найти заголовок|Ничего не найдено|Скопировать ссылку: {x}|Ссылка скопирована|Части: {x}|Открыть все|Закрыть все"),
    ("hi", "इस पेज पर|शीर्षक खोजें|कोई शीर्षक नहीं मिला|{x} का लिंक कॉपी करें|लिंक कॉपी हो गया|{x} के भाग|सब खोलें|सब बंद करें"),
    ("ar", "في هذه الصفحة|ابحث عن عنوان|لا توجد عناوين|انسخ رابط {x}|تم نسخ الرابط|أجزاء {x}|افتح الكل|أغلق الكل"),
    ("ja", "このページの内容|見出しを検索|見出しが見つかりません|{x} のリンクをコピー|リンクをコピーしました|{x} の項目|すべて開く|すべて閉じる"),
    ("zh", "本页内容|搜索标题|未找到标题|复制“{x}”的链接|链接已复制|“{x}”的小节|全部展开|全部收起"),
    ("ko", "이 페이지의 내용|제목 찾기|제목을 찾을 수 없음|{x} 링크 복사|링크를 복사했습니다|{x}의 하위 항목|모두 열기|모두 닫기"),
];

pub fn say(lang: Option<&str>, word: Word) -> &'static str {
    let wanted = lang.unwrap_or("en").trim().to_lowercase();
    let short = wanted.split(['-', '_']).next().unwrap_or_default();
    let words = TONGUES.iter().find(|(code, _)| *code == short).unwrap_or(&TONGUES[0]).1;
    words.split('|').nth(word as usize).unwrap_or_default()
}
