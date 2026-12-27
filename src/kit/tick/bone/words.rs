#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Busy,
    Slow,
    Failed,
    Retry,
}

pub const TONGUES: [(&str, [&str; 4]); 15] = [
    ("en", ["Loading", "Still loading…", "This could not be loaded.", "Try again"]),
    ("es", ["Cargando", "Sigue cargando…", "No se pudo cargar.", "Reintentar"]),
    ("fr", ["Chargement", "Toujours en cours…", "Le chargement a échoué.", "Réessayer"]),
    ("de", ["Wird geladen", "Lädt noch…", "Konnte nicht geladen werden.", "Erneut versuchen"]),
    ("it", ["Caricamento", "Ancora in caricamento…", "Impossibile caricare.", "Riprova"]),
    ("pt", ["Carregando", "Ainda carregando…", "Não foi possível carregar.", "Tentar de novo"]),
    ("nl", ["Laden", "Nog bezig met laden…", "Laden is niet gelukt.", "Opnieuw proberen"]),
    ("pl", ["Wczytywanie", "Nadal wczytuję…", "Nie udało się wczytać.", "Spróbuj ponownie"]),
    ("tr", ["Yükleniyor", "Hâlâ yükleniyor…", "Yüklenemedi.", "Tekrar dene"]),
    ("ru", ["Загрузка", "Всё ещё загружается…", "Не удалось загрузить.", "Повторить"]),
    ("hi", ["लोड हो रहा है", "अभी भी लोड हो रहा है…", "यह लोड नहीं हो सका।", "फिर कोशिश करें"]),
    ("ar", ["جارٍ التحميل", "ما زال التحميل جاريًا…", "تعذّر التحميل.", "أعد المحاولة"]),
    ("ja", ["読み込み中", "まだ読み込んでいます…", "読み込めませんでした。", "再試行"]),
    ("zh", ["加载中", "仍在加载…", "无法加载。", "重试"]),
    ("ko", ["불러오는 중", "아직 불러오는 중…", "불러오지 못했습니다.", "다시 시도"]),
];

pub fn say(lang: Option<&str>, word: Word) -> String {
    let wanted = lang.unwrap_or("en").trim().to_lowercase();
    let code = wanted.split(['-', '_']).next().unwrap_or_default();
    let (_, words) = TONGUES.iter().find(|(own, _)| *own == code).unwrap_or(&TONGUES[0]);
    words[word as usize].to_string()
}
