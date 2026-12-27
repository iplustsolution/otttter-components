#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Title,
    Open,
    Close,
    Search,
    Nothing,
    All,
    Then,
    Or,
    Here,
    Change,
    Done,
    Reset,
    ResetAll,
    Undo,
    Press,
    Used,
    Replace,
    Cancel,
    Browser,
    Unset,
    Practice,
    Show,
    Skip,
    Right,
    Wrong,
    Score,
    Again,
    Print,
    Copy,
    Copied,
    Import,
    Apply,
    Applied,
    Clicked,
    Groups,
    Find,
    Other,
    Keys,
}

pub const NAMES: [&str; 38] = [
    "title", "open", "close", "search", "nothing", "all", "then", "or", "here", "change", "done", "reset", "reset_all", "undo", "press", "used", "replace", "cancel", "browser", "unset", "practice", "show", "skip",
    "right", "wrong", "score", "again", "print", "copy", "copied", "import", "apply", "applied", "clicked", "groups", "find", "other", "keys",
];

const TONGUES: [(&str, &str); 14] = [
    ("en", "Keyboard shortcuts|Shortcuts|Close|Search shortcuts|Nothing found for “{x}”|All|then|or|On this page|Change|Done|Back to the default|Reset all|Undo|Press the new keys|Already used for “{x}”|Replace|Cancel|The browser uses these keys too|Not set|Practice|Show me|Skip|Right|That was {x}|You know {n} of {m}|Again|Print|Copy|Copied|Paste as text|Use these|{n} changed|You clicked “{x}” {n} times. This is faster:|Groups|Find by pressing keys|Keys for|Press any keys"),
    ("es", "Atajos de teclado|Atajos|Cerrar|Buscar atajos|Nada para «{x}»|Todos|luego|o|En esta página|Cambiar|Listo|Volver al original|Restablecer todo|Deshacer|Pulsa las teclas nuevas|Ya se usa para «{x}»|Reemplazar|Cancelar|El navegador también usa estas teclas|Sin asignar|Practicar|Muéstrame|Saltar|Correcto|Has pulsado {x}|Sabes {n} de {m}|Otra vez|Imprimir|Copiar|Copiado|Pegar como texto|Usar estos|{n} cambiados|Has hecho clic en «{x}» {n} veces. Esto es más rápido:|Grupos|Buscar pulsando teclas|Teclas para|Pulsa cualquier tecla"),
    ("fr", "Raccourcis clavier|Raccourcis|Fermer|Chercher un raccourci|Rien pour « {x} »|Tous|puis|ou|Sur cette page|Modifier|Terminé|Revenir à l’original|Tout réinitialiser|Annuler|Appuyez sur les nouvelles touches|Déjà utilisé pour « {x} »|Remplacer|Annuler|Le navigateur utilise aussi ces touches|Non défini|S’entraîner|Montrer|Passer|Correct|C’était {x}|Vous en savez {n} sur {m}|Encore|Imprimer|Copier|Copié|Coller en texte|Utiliser|{n} modifiés|Vous avez cliqué {n} fois sur « {x} ». Plus rapide :|Groupes|Chercher en tapant les touches|Touches pour|Appuyez sur des touches"),
    ("de", "Tastenkürzel|Kürzel|Schließen|Kürzel suchen|Nichts gefunden für „{x}“|Alle|dann|oder|Auf dieser Seite|Ändern|Fertig|Zurück zum Standard|Alle zurücksetzen|Rückgängig|Neue Tasten drücken|Schon belegt mit „{x}“|Ersetzen|Abbrechen|Auch der Browser nutzt diese Tasten|Nicht belegt|Üben|Zeigen|Weiter|Richtig|Das war {x}|Du kennst {n} von {m}|Noch einmal|Drucken|Kopieren|Kopiert|Als Text einfügen|Übernehmen|{n} geändert|Du hast {n}-mal auf „{x}“ geklickt. Schneller geht es so:|Gruppen|Mit Tasten suchen|Tasten für|Beliebige Tasten drücken"),
    ("it", "Scorciatoie da tastiera|Scorciatoie|Chiudi|Cerca scorciatoie|Nessun risultato per “{x}”|Tutte|poi|o|In questa pagina|Modifica|Fatto|Torna all’originale|Ripristina tutto|Annulla|Premi i nuovi tasti|Già usato per “{x}”|Sostituisci|Annulla|Anche il browser usa questi tasti|Non impostato|Esercitati|Mostra|Salta|Giusto|Era {x}|Ne sai {n} su {m}|Di nuovo|Stampa|Copia|Copiato|Incolla come testo|Usa questi|{n} modificati|Hai fatto clic su “{x}” {n} volte. Così è più veloce:|Gruppi|Cerca premendo i tasti|Tasti per|Premi dei tasti"),
    ("pt", "Atalhos de teclado|Atalhos|Fechar|Buscar atalhos|Nada para “{x}”|Todos|depois|ou|Nesta página|Alterar|Pronto|Voltar ao padrão|Redefinir tudo|Desfazer|Pressione as novas teclas|Já usado para “{x}”|Substituir|Cancelar|O navegador também usa estas teclas|Não definido|Praticar|Mostrar|Pular|Certo|Foi {x}|Você sabe {n} de {m}|De novo|Imprimir|Copiar|Copiado|Colar como texto|Usar estes|{n} alterados|Você clicou em “{x}” {n} vezes. Assim é mais rápido:|Grupos|Buscar pressionando teclas|Teclas para|Pressione qualquer tecla"),
    ("nl", "Sneltoetsen|Sneltoetsen|Sluiten|Sneltoetsen zoeken|Niets gevonden voor “{x}”|Alle|dan|of|Op deze pagina|Wijzigen|Klaar|Terug naar standaard|Alles herstellen|Ongedaan maken|Druk op de nieuwe toetsen|Al in gebruik voor “{x}”|Vervangen|Annuleren|De browser gebruikt deze toetsen ook|Niet ingesteld|Oefenen|Laat zien|Overslaan|Goed|Dat was {x}|Je kent er {n} van {m}|Opnieuw|Afdrukken|Kopiëren|Gekopieerd|Als tekst plakken|Gebruiken|{n} gewijzigd|Je klikte {n} keer op “{x}”. Dit is sneller:|Groepen|Zoeken met toetsen|Toetsen voor|Druk op toetsen"),
    ("tr", "Klavye kısayolları|Kısayollar|Kapat|Kısayol ara|“{x}” için sonuç yok|Tümü|sonra|veya|Bu sayfada|Değiştir|Bitti|Varsayılana dön|Tümünü sıfırla|Geri al|Yeni tuşlara bas|Zaten “{x}” için kullanılıyor|Yerine koy|Vazgeç|Tarayıcı da bu tuşları kullanıyor|Ayarlanmadı|Alıştırma|Göster|Geç|Doğru|Bu {x} idi|{m} kısayoldan {n} tanesini biliyorsun|Yeniden|Yazdır|Kopyala|Kopyalandı|Metin olarak yapıştır|Bunları kullan|{n} değişti|“{x}” düğmesine {n} kez tıkladın. Bu daha hızlı:|Gruplar|Tuşlara basarak bul|Tuşlar:|Tuşlara bas"),
    ("ru", "Горячие клавиши|Клавиши|Закрыть|Найти сочетание|Ничего не найдено: «{x}»|Все|затем|или|На этой странице|Изменить|Готово|Вернуть исходное|Сбросить всё|Отменить|Нажмите новые клавиши|Уже занято: «{x}»|Заменить|Отмена|Браузер тоже использует эти клавиши|Не задано|Тренировка|Показать|Пропустить|Верно|Это было {x}|Вы знаете {n} из {m}|Ещё раз|Печать|Копировать|Скопировано|Вставить текстом|Применить|Изменено: {n}|Вы нажали «{x}» мышью {n} раз. Так быстрее:|Группы|Искать нажатием клавиш|Клавиши для|Нажмите клавиши"),
    ("hi", "कीबोर्ड शॉर्टकट|शॉर्टकट|बंद करें|शॉर्टकट खोजें|“{x}” के लिए कुछ नहीं मिला|सभी|फिर|या|इस पेज पर|बदलें|हो गया|मूल पर लौटें|सब रीसेट करें|वापस लें|नई कुंजियाँ दबाएँ|पहले से “{x}” के लिए है|बदल दें|रद्द करें|ब्राउज़र भी इन कुंजियों का उपयोग करता है|सेट नहीं|अभ्यास|दिखाएँ|छोड़ें|सही|यह {x} था|आप {m} में से {n} जानते हैं|फिर से|प्रिंट करें|कॉपी करें|कॉपी हुआ|टेक्स्ट से चिपकाएँ|इन्हें उपयोग करें|{n} बदले|आपने “{x}” पर {n} बार क्लिक किया। यह तेज़ है:|समूह|कुंजी दबाकर खोजें|कुंजियाँ:|कोई भी कुंजी दबाएँ"),
    ("ar", "اختصارات لوحة المفاتيح|الاختصارات|إغلاق|ابحث في الاختصارات|لا نتائج عن «{x}»|الكل|ثم|أو|في هذه الصفحة|تغيير|تم|العودة إلى الأصل|إعادة ضبط الكل|تراجع|اضغط المفاتيح الجديدة|مستخدم بالفعل لـ «{x}»|استبدال|إلغاء|المتصفح يستخدم هذه المفاتيح أيضًا|غير محدد|تدريب|أرني|تخطٍ|صحيح|كان هذا {x}|تعرف {n} من {m}|مرة أخرى|طباعة|نسخ|تم النسخ|لصق كنص|استخدم هذه|تم تغيير {n}|نقرت على «{x}» {n} مرات. هذا أسرع:|المجموعات|ابحث بالضغط على المفاتيح|مفاتيح|اضغط أي مفاتيح"),
    ("ja", "キーボードショートカット|ショートカット|閉じる|ショートカットを検索|「{x}」は見つかりません|すべて|次に|または|このページ|変更|完了|初期設定に戻す|すべてリセット|元に戻す|新しいキーを押してください|「{x}」で使用中|置き換える|キャンセル|ブラウザもこのキーを使います|未設定|練習|見せて|スキップ|正解|{x} が押されました|{m} 個中 {n} 個を覚えています|もう一度|印刷|コピー|コピーしました|テキストで貼り付け|これを使う|{n} 件変更|「{x}」を {n} 回クリックしました。こちらが速いです:|グループ|キーを押して探す|キー:|キーを押してください"),
    ("zh", "键盘快捷键|快捷键|关闭|搜索快捷键|没有找到“{x}”|全部|然后|或|本页|更改|完成|恢复默认|全部重置|撤销|请按新的按键|已用于“{x}”|替换|取消|浏览器也使用这些按键|未设置|练习|给我看|跳过|正确|刚才是 {x}|你掌握了 {m} 个中的 {n} 个|再来一次|打印|复制|已复制|以文本粘贴|使用这些|已更改 {n} 个|你点击了“{x}”{n} 次。这样更快：|分组|按键查找|按键：|请按任意按键"),
    ("ko", "키보드 단축키|단축키|닫기|단축키 검색|“{x}” 결과 없음|전체|다음|또는|이 페이지|변경|완료|기본값으로|모두 초기화|실행 취소|새 키를 누르세요|이미 “{x}”에 사용 중|바꾸기|취소|브라우저도 이 키를 사용합니다|설정 안 됨|연습|보여 주기|건너뛰기|정답|방금 누른 키: {x}|{m}개 중 {n}개를 알고 있어요|다시|인쇄|복사|복사됨|텍스트로 붙여넣기|사용하기|{n}개 변경됨|“{x}”을(를) {n}번 클릭했어요. 이게 더 빨라요:|그룹|키를 눌러 찾기|키:|아무 키나 누르세요"),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KbdWords(pub Vec<(String, String)>);

impl<A: ToString, B: ToString, const N: usize> From<[(A, B); N]> for KbdWords {
    fn from(all: [(A, B); N]) -> KbdWords {
        KbdWords(all.into_iter().map(|(name, word)| (name.to_string(), word.to_string())).collect())
    }
}

impl<A: ToString, B: ToString> From<Vec<(A, B)>> for KbdWords {
    fn from(all: Vec<(A, B)>) -> KbdWords {
        KbdWords(all.into_iter().map(|(name, word)| (name.to_string(), word.to_string())).collect())
    }
}

#[derive(Clone, Debug, Default)]
pub struct Voice {
    code: &'static str,
    own: KbdWords,
}

impl Voice {
    pub fn new(lang: Option<&str>, own: Option<KbdWords>) -> Voice {
        let wanted = lang.unwrap_or("en").trim().to_lowercase();
        let short = wanted.split(['-', '_']).next().unwrap_or_default();
        Voice { code: TONGUES.iter().find(|(code, _)| *code == short).map_or("en", |(code, _)| *code), own: own.unwrap_or_default() }
    }

    pub fn code(&self) -> &'static str {
        self.code
    }

    pub fn say(&self, word: Word) -> String {
        let at = word as usize;
        if let Some((_, own)) = self.own.0.iter().find(|(name, _)| name == NAMES[at]) {
            return own.clone();
        }
        TONGUES.iter().find(|(code, _)| *code == self.code).and_then(|(_, words)| words.split('|').nth(at)).unwrap_or_default().to_string()
    }

    pub fn with(&self, word: Word, name: &str) -> String {
        self.say(word).replace("{x}", name)
    }

    pub fn count(&self, word: Word, n: usize, m: usize) -> String {
        self.say(word).replace("{n}", &n.to_string()).replace("{m}", &m.to_string())
    }
}
