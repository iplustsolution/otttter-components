#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MenuWord {
    Search,
    Nothing,
    Back,
    Again,
    New,
    Options,
    Chosen,
    Outside,
    Up,
}

const TONGUES: [(&str, &str); 15] = [
    ("en", "Search|Nothing found|Back|Press again|New|Options|{n} chosen|opens elsewhere|More actions"),
    ("es", "Buscar|Sin resultados|Atrás|Pulsa otra vez|Nuevo|Opciones|{n} elegidos|se abre aparte|Más acciones"),
    ("fr", "Rechercher|Aucun résultat|Retour|Appuyez encore|Nouveau|Options|{n} choisis|s'ouvre ailleurs|Plus d'actions"),
    ("de", "Suchen|Nichts gefunden|Zurück|Noch einmal drücken|Neu|Optionen|{n} gewählt|öffnet sich extern|Weitere Aktionen"),
    ("it", "Cerca|Nessun risultato|Indietro|Premi di nuovo|Nuovo|Opzioni|{n} scelti|si apre altrove|Altre azioni"),
    ("pt", "Buscar|Nada encontrado|Voltar|Pressione de novo|Novo|Opções|{n} escolhidos|abre em outro lugar|Mais ações"),
    ("nl", "Zoeken|Niets gevonden|Terug|Druk nog eens|Nieuw|Opties|{n} gekozen|opent elders|Meer acties"),
    ("pl", "Szukaj|Brak wyników|Wstecz|Naciśnij ponownie|Nowe|Opcje|Wybrano: {n}|otwiera się osobno|Więcej działań"),
    ("tr", "Ara|Sonuç yok|Geri|Tekrar bas|Yeni|Seçenekler|{n} seçildi|başka yerde açılır|Diğer işlemler"),
    ("ru", "Поиск|Ничего не найдено|Назад|Нажмите ещё раз|Новое|Параметры|Выбрано: {n}|откроется отдельно|Ещё действия"),
    ("hi", "खोजें|कुछ नहीं मिला|वापस|फिर से दबाएँ|नया|विकल्प|{n} चुने गए|अलग खुलता है|और कार्य"),
    ("ar", "بحث|لا توجد نتائج|رجوع|اضغط مرة أخرى|جديد|خيارات|تم اختيار {n}|يفتح في مكان آخر|إجراءات أخرى"),
    ("ja", "検索|見つかりません|戻る|もう一度押す|新着|オプション|{n} 件選択|別の場所で開く|その他の操作"),
    ("zh", "搜索|没有结果|返回|再按一次|新|选项|已选 {n} 项|在别处打开|更多操作"),
    ("ko", "검색|결과 없음|뒤로|한 번 더 누르기|새 항목|옵션|{n}개 선택됨|다른 곳에서 열림|추가 작업"),
];

pub fn word(lang: Option<&str>, which: MenuWord) -> &'static str {
    let code = lang.unwrap_or("en").trim().to_lowercase();
    let short = code.split(['-', '_']).next().unwrap_or_default();
    let (_, all) = TONGUES.iter().find(|(known, _)| *known == short).unwrap_or(&TONGUES[0]);
    all.split('|').nth(which as usize).unwrap_or_default()
}

pub fn backward(lang: Option<&str>) -> bool {
    lang.is_some_and(|lang| ["ar", "he", "fa", "ur"].contains(&lang.split(['-', '_']).next().unwrap_or_default()))
}
