use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Name,
    Hint,
    Hold,
    Sure,
    Search,
    None,
    Many,
    Back,
    Again,
}

const NAMES: [&str; 9] = ["name", "hint", "hold", "sure", "search", "none", "many", "back", "again"];

const TONGUES: [(&str, &str); 15] = [
    ("en", "Context menu|Right-click here|Press and hold here|Press again to confirm|Search|Nothing found|{n} selected|Back|Last used"),
    ("es", "Menú contextual|Haz clic derecho aquí|Mantén pulsado aquí|Pulsa otra vez para confirmar|Buscar|Sin resultados|{n} seleccionados|Atrás|Último usado"),
    ("fr", "Menu contextuel|Clic droit ici|Appui long ici|Appuyez encore pour confirmer|Rechercher|Aucun résultat|{n} sélectionnés|Retour|Dernière action"),
    ("de", "Kontextmenü|Hier rechtsklicken|Hier gedrückt halten|Zum Bestätigen erneut drücken|Suchen|Nichts gefunden|{n} ausgewählt|Zurück|Zuletzt benutzt"),
    ("it", "Menu contestuale|Clic destro qui|Tieni premuto qui|Premi di nuovo per confermare|Cerca|Nessun risultato|{n} selezionati|Indietro|Ultima usata"),
    ("pt", "Menu de contexto|Clique com o botão direito aqui|Mantenha premido aqui|Prima de novo para confirmar|Procurar|Nada encontrado|{n} selecionados|Voltar|Última usada"),
    ("nl", "Contextmenu|Klik hier met rechts|Houd hier ingedrukt|Druk nog eens om te bevestigen|Zoeken|Niets gevonden|{n} geselecteerd|Terug|Laatst gebruikt"),
    ("pl", "Menu kontekstowe|Kliknij tu prawym przyciskiem|Przytrzymaj tutaj|Naciśnij ponownie, aby potwierdzić|Szukaj|Brak wyników|Zaznaczono: {n}|Wstecz|Ostatnio użyte"),
    ("tr", "Bağlam menüsü|Buraya sağ tıkla|Buraya basılı tut|Onaylamak için tekrar bas|Ara|Sonuç yok|{n} seçildi|Geri|Son kullanılan"),
    ("ru", "Контекстное меню|Нажмите правой кнопкой здесь|Нажмите и удерживайте|Нажмите ещё раз для подтверждения|Поиск|Ничего не найдено|Выбрано: {n}|Назад|Недавнее"),
    ("hi", "संदर्भ मेनू|यहाँ राइट-क्लिक करें|यहाँ दबाकर रखें|पुष्टि के लिए फिर दबाएँ|खोजें|कुछ नहीं मिला|{n} चुने गए|वापस|पिछली बार"),
    ("ar", "قائمة السياق|انقر بالزر الأيمن هنا|اضغط مطولاً هنا|اضغط مرة أخرى للتأكيد|بحث|لا نتائج|تم تحديد {n}|رجوع|آخر استخدام"),
    ("ja", "コンテキストメニュー|ここを右クリック|ここを長押し|もう一度押して確定|検索|見つかりません|{n} 件を選択中|戻る|前回の操作"),
    ("zh", "上下文菜单|在此处右键单击|在此处长按|再按一次确认|搜索|没有结果|已选择 {n} 项|返回|上次使用"),
    ("ko", "컨텍스트 메뉴|여기를 마우스 오른쪽 버튼으로 클릭|여기를 길게 누르기|한 번 더 눌러 확인|검색|결과 없음|{n}개 선택됨|뒤로|최근 사용"),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CtxWords(pub Rc<Vec<(String, String)>>);

impl<A: Into<String>, B: Into<String>, const N: usize> From<[(A, B); N]> for CtxWords {
    fn from(words: [(A, B); N]) -> CtxWords {
        CtxWords(Rc::new(words.into_iter().map(|(name, word)| (name.into(), word.into())).collect()))
    }
}

impl<A: Into<String>, B: Into<String>> From<Vec<(A, B)>> for CtxWords {
    fn from(words: Vec<(A, B)>) -> CtxWords {
        CtxWords(Rc::new(words.into_iter().map(|(name, word)| (name.into(), word.into())).collect()))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Speech {
    pub lang: String,
    pub own: CtxWords,
}

impl Speech {
    fn code(&self) -> String {
        self.lang.trim().to_lowercase().split(['-', '_']).next().unwrap_or_default().to_string()
    }

    pub fn rtl(&self) -> bool {
        self.code() == "ar"
    }

    pub fn say(&self, word: Word) -> String {
        if let Some((_, own)) = self.own.0.iter().find(|(name, _)| name == NAMES[word as usize]) {
            return own.clone();
        }
        let code = self.code();
        let words = TONGUES.iter().find(|(own, _)| *own == code).unwrap_or(&TONGUES[0]).1;
        words.split('|').nth(word as usize).unwrap_or_default().to_string()
    }
}
