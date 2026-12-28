#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TrailWord {
    Name,
    Home,
    More,
    Beside,
    Back,
    Copy,
    Copied,
    Edit,
    Field,
    Loading,
}

const TONGUES: [(&str, &str); 15] = [
    ("en", "Breadcrumb|Home|Show hidden levels|Switch from {x}|Back to {x}|Copy path|Copied|Edit path|Path|Loading"),
    ("es", "Ruta de navegación|Inicio|Mostrar niveles ocultos|Cambiar de {x}|Volver a {x}|Copiar ruta|Copiado|Editar ruta|Ruta|Cargando"),
    ("fr", "Fil d'Ariane|Accueil|Afficher les niveaux masqués|Changer de {x}|Retour à {x}|Copier le chemin|Copié|Modifier le chemin|Chemin|Chargement"),
    ("de", "Brotkrümelnavigation|Startseite|Verborgene Ebenen zeigen|Von {x} wechseln|Zurück zu {x}|Pfad kopieren|Kopiert|Pfad bearbeiten|Pfad|Wird geladen"),
    ("it", "Percorso di navigazione|Home|Mostra i livelli nascosti|Cambia da {x}|Torna a {x}|Copia percorso|Copiato|Modifica percorso|Percorso|Caricamento"),
    ("pt", "Trilha de navegação|Início|Mostrar níveis ocultos|Trocar de {x}|Voltar para {x}|Copiar caminho|Copiado|Editar caminho|Caminho|Carregando"),
    ("nl", "Kruimelpad|Home|Verborgen niveaus tonen|Wisselen van {x}|Terug naar {x}|Pad kopiëren|Gekopieerd|Pad bewerken|Pad|Laden"),
    ("pl", "Ścieżka nawigacji|Strona główna|Pokaż ukryte poziomy|Zmień: {x}|Wróć do: {x}|Kopiuj ścieżkę|Skopiowano|Edytuj ścieżkę|Ścieżka|Ładowanie"),
    ("tr", "Sayfa yolu|Ana sayfa|Gizli düzeyleri göster|Değiştir: {x}|Geri dön: {x}|Yolu kopyala|Kopyalandı|Yolu düzenle|Yol|Yükleniyor"),
    ("ru", "Навигационная цепочка|Главная|Показать скрытые уровни|Сменить: {x}|Назад: {x}|Копировать путь|Скопировано|Изменить путь|Путь|Загрузка"),
    ("hi", "पेज का रास्ता|होम|छिपे स्तर दिखाएँ|{x} से बदलें|{x} पर वापस|पथ कॉपी करें|कॉपी हो गया|पथ बदलें|पथ|लोड हो रहा है"),
    ("ar", "مسار التنقل|الرئيسية|إظهار المستويات المخفية|التبديل من {x}|رجوع إلى {x}|نسخ المسار|تم النسخ|تعديل المسار|المسار|جارٍ التحميل"),
    ("ja", "パンくずリスト|ホーム|隠れた階層を表示|{x} から切り替え|{x} に戻る|パスをコピー|コピーしました|パスを編集|パス|読み込み中"),
    ("zh", "面包屑导航|首页|显示隐藏层级|从 {x} 切换|返回 {x}|复制路径|已复制|编辑路径|路径|加载中"),
    ("ko", "탐색 경로|홈|숨은 단계 보기|{x}에서 전환|{x}(으)로 돌아가기|경로 복사|복사됨|경로 편집|경로|불러오는 중"),
];

pub fn word(lang: Option<&str>, which: TrailWord) -> &'static str {
    let code = lang.unwrap_or("en").trim().to_lowercase();
    let short = code.split(['-', '_']).next().unwrap_or_default();
    let (_, all) = TONGUES.iter().find(|(known, _)| *known == short).unwrap_or(&TONGUES[0]);
    all.split('|').nth(which as usize).unwrap_or_default()
}

pub fn about(lang: Option<&str>, which: TrailWord, name: &str) -> String {
    word(lang, which).replace("{x}", name)
}
