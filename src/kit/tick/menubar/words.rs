#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BarWord {
    Bar,
    Menu,
    Search,
    Edited,
}

const TONGUES: [(&str, &str); 15] = [
    ("en", "Menu bar|Menu|Search commands|Edited"),
    ("es", "Barra de menús|Menú|Buscar comandos|Editado"),
    ("fr", "Barre de menus|Menu|Rechercher une commande|Modifié"),
    ("de", "Menüleiste|Menü|Befehle suchen|Bearbeitet"),
    ("it", "Barra dei menu|Menu|Cerca comandi|Modificato"),
    ("pt", "Barra de menus|Menu|Buscar comandos|Editado"),
    ("nl", "Menubalk|Menu|Opdrachten zoeken|Bewerkt"),
    ("pl", "Pasek menu|Menu|Szukaj poleceń|Zmieniono"),
    ("tr", "Menü çubuğu|Menü|Komut ara|Düzenlendi"),
    ("ru", "Строка меню|Меню|Поиск команд|Изменено"),
    ("hi", "मेन्यू बार|मेन्यू|कमांड खोजें|बदला गया"),
    ("ar", "شريط القوائم|القائمة|ابحث عن أمر|تم التعديل"),
    ("ja", "メニューバー|メニュー|コマンドを検索|編集済み"),
    ("zh", "菜单栏|菜单|搜索命令|已编辑"),
    ("ko", "메뉴 막대|메뉴|명령 검색|수정됨"),
];

pub fn say(lang: Option<&str>, which: BarWord) -> &'static str {
    let code = lang.unwrap_or("en").trim().to_lowercase();
    let short = code.split(['-', '_']).next().unwrap_or_default();
    let (_, all) = TONGUES.iter().find(|(known, _)| *known == short).unwrap_or(&TONGUES[0]);
    all.split('|').nth(which as usize).unwrap_or_default()
}
