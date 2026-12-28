#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Word {
    Pages,
    Previous,
    Next,
    PreviousPage,
    NextPage,
    First,
    Last,
    Page,
    Of,
    Showing,
    Nothing,
    Goto,
    Go,
    Wrong,
    PerPage,
    Load,
    Wait,
    End,
    Again,
    Back,
    Newer,
    Older,
    Skip,
}

pub const TONGUES: [(&str, &str); 15] = [
    ("en", "Pagination|Previous|Next|Previous page|Next page|First page|Last page|Page {n}|{n} of {m}|Showing {a}–{b} of {t}|Nothing to show|Go to page|Go|Pick a page from 1 to {m}|{n} per page|Load more|Loading…|You have seen everything|Try again|Back to page {n}|Newer|Older|Skip to page {n}"),
    ("es", "Paginación|Anterior|Siguiente|Página anterior|Página siguiente|Primera página|Última página|Página {n}|{n} de {m}|Mostrando {a}–{b} de {t}|Nada que mostrar|Ir a la página|Ir|Elige una página del 1 al {m}|{n} por página|Cargar más|Cargando…|Ya lo has visto todo|Reintentar|Volver a la página {n}|Más recientes|Más antiguos|Saltar a la página {n}"),
    ("fr", "Pagination|Précédent|Suivant|Page précédente|Page suivante|Première page|Dernière page|Page {n}|{n} sur {m}|{a}–{b} sur {t}|Rien à afficher|Aller à la page|Aller|Choisissez une page de 1 à {m}|{n} par page|Afficher plus|Chargement…|Vous avez tout vu|Réessayer|Revenir à la page {n}|Plus récents|Plus anciens|Sauter à la page {n}"),
    ("de", "Seiten|Zurück|Weiter|Vorherige Seite|Nächste Seite|Erste Seite|Letzte Seite|Seite {n}|{n} von {m}|{a}–{b} von {t}|Nichts anzuzeigen|Gehe zu Seite|Los|Wähle eine Seite von 1 bis {m}|{n} pro Seite|Mehr laden|Wird geladen…|Du hast alles gesehen|Erneut versuchen|Zurück zu Seite {n}|Neuere|Ältere|Zu Seite {n} springen"),
    ("it", "Paginazione|Precedente|Successiva|Pagina precedente|Pagina successiva|Prima pagina|Ultima pagina|Pagina {n}|{n} di {m}|{a}–{b} di {t}|Niente da mostrare|Vai alla pagina|Vai|Scegli una pagina da 1 a {m}|{n} per pagina|Carica altro|Caricamento…|Hai visto tutto|Riprova|Torna alla pagina {n}|Più recenti|Più vecchi|Salta alla pagina {n}"),
    ("pt", "Paginação|Anterior|Próxima|Página anterior|Próxima página|Primeira página|Última página|Página {n}|{n} de {m}|Mostrando {a}–{b} de {t}|Nada para mostrar|Ir para a página|Ir|Escolha uma página de 1 a {m}|{n} por página|Carregar mais|Carregando…|Você já viu tudo|Tentar de novo|Voltar à página {n}|Mais recentes|Mais antigos|Pular para a página {n}"),
    ("nl", "Paginering|Vorige|Volgende|Vorige pagina|Volgende pagina|Eerste pagina|Laatste pagina|Pagina {n}|{n} van {m}|{a}–{b} van {t}|Niets te tonen|Ga naar pagina|Ga|Kies een pagina van 1 tot {m}|{n} per pagina|Meer laden|Laden…|Je hebt alles gezien|Opnieuw proberen|Terug naar pagina {n}|Nieuwer|Ouder|Spring naar pagina {n}"),
    ("pl", "Strony|Poprzednia|Następna|Poprzednia strona|Następna strona|Pierwsza strona|Ostatnia strona|Strona {n}|{n} z {m}|{a}–{b} z {t}|Brak wyników|Idź do strony|Idź|Wybierz stronę od 1 do {m}|{n} na stronę|Pokaż więcej|Ładowanie…|To już wszystko|Spróbuj ponownie|Wróć do strony {n}|Nowsze|Starsze|Przejdź do strony {n}"),
    ("tr", "Sayfalar|Önceki|Sonraki|Önceki sayfa|Sonraki sayfa|İlk sayfa|Son sayfa|Sayfa {n}|{n} / {m}|{a}–{b} / {t}|Gösterilecek bir şey yok|Sayfaya git|Git|1 ile {m} arasında bir sayfa seç|Sayfada {n}|Daha fazla yükle|Yükleniyor…|Hepsini gördün|Tekrar dene|{n}. sayfaya dön|Daha yeni|Daha eski|{n}. sayfaya atla"),
    ("ru", "Страницы|Назад|Вперёд|Предыдущая страница|Следующая страница|Первая страница|Последняя страница|Страница {n}|{n} из {m}|{a}–{b} из {t}|Нечего показать|Перейти к странице|Перейти|Выберите страницу от 1 до {m}|По {n} на странице|Показать ещё|Загрузка…|Вы посмотрели всё|Повторить|Вернуться к странице {n}|Новее|Старее|К странице {n}"),
    ("hi", "पृष्ठ|पिछला|अगला|पिछला पृष्ठ|अगला पृष्ठ|पहला पृष्ठ|अंतिम पृष्ठ|पृष्ठ {n}|{m} में से {n}|{t} में से {a}–{b}|दिखाने को कुछ नहीं|पृष्ठ पर जाएँ|जाएँ|1 से {m} तक का पृष्ठ चुनें|प्रति पृष्ठ {n}|और लोड करें|लोड हो रहा है…|आपने सब देख लिया|फिर कोशिश करें|पृष्ठ {n} पर लौटें|नए|पुराने|पृष्ठ {n} पर जाएँ"),
    ("ar", "الصفحات|السابق|التالي|الصفحة السابقة|الصفحة التالية|الصفحة الأولى|الصفحة الأخيرة|الصفحة {n}|{n} من {m}|عرض {a}–{b} من {t}|لا شيء لعرضه|انتقل إلى الصفحة|انتقال|اختر صفحة من 1 إلى {m}|{n} في الصفحة|تحميل المزيد|جارٍ التحميل…|لقد شاهدت كل شيء|أعد المحاولة|العودة إلى الصفحة {n}|الأحدث|الأقدم|تخطَّ إلى الصفحة {n}"),
    ("ja", "ページ|前へ|次へ|前のページ|次のページ|最初のページ|最後のページ|{n} ページ|{n} / {m}|{t} 件中 {a}–{b} 件|表示するものがありません|ページへ移動|移動|1 から {m} までのページを選んでください|{n} 件ずつ|もっと見る|読み込み中…|すべて表示しました|再試行|{n} ページに戻る|新しい|古い|{n} ページへ飛ぶ"),
    ("zh", "分页|上一页|下一页|上一页|下一页|第一页|最后一页|第 {n} 页|{n} / {m}|第 {a}–{b} 条，共 {t} 条|没有内容|跳至页码|前往|请选择 1 到 {m} 之间的页码|每页 {n} 条|加载更多|加载中…|已全部显示|重试|返回第 {n} 页|较新|较旧|跳到第 {n} 页"),
    ("ko", "페이지|이전|다음|이전 페이지|다음 페이지|첫 페이지|마지막 페이지|{n}페이지|{n} / {m}|{t}개 중 {a}–{b}|표시할 항목 없음|페이지로 이동|이동|1부터 {m} 사이의 페이지를 고르세요|{n}개씩 보기|더 보기|불러오는 중…|모두 봤습니다|다시 시도|{n}페이지로 돌아가기|최신|이전 글|{n}페이지로 건너뛰기"),
];

fn short(lang: Option<&str>) -> String {
    lang.unwrap_or("en").trim().to_lowercase().split(['-', '_']).next().unwrap_or_default().to_string()
}

pub fn word(lang: Option<&str>, which: Word) -> &'static str {
    let short = short(lang);
    let (_, all) = TONGUES.iter().find(|(known, _)| *known == short).unwrap_or(&TONGUES[0]);
    all.split('|').nth(which as usize).unwrap_or_default()
}

pub fn backward(lang: Option<&str>) -> bool {
    ["ar", "he", "fa", "ur"].contains(&short(lang).as_str())
}

pub fn number(lang: Option<&str>, number: u64) -> String {
    let digits = number.to_string();
    let mark = match short(lang).as_str() {
        "de" | "es" | "it" | "pt" | "nl" | "tr" => '.',
        "fr" | "pl" | "ru" => '\u{202f}',
        _ => ',',
    };
    let mut out = String::new();
    for (at, c) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at) % 3 == 0 {
            out.push(mark);
        }
        out.push(c);
    }
    out
}
