use super::item::CmdModes;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Trigger,
    Holder,
    Name,
    List,
    None,
    Hint,
    Recent,
    Pinned,
    Suggested,
    Commands,
    Results,
    Close,
    Back,
    Move,
    Run,
    Open,
    Next,
    Actions,
    Count,
    One,
    Wait,
    Copy,
    Copied,
    Modes,
    Again,
    Chosen,
    Mean,
    Voice,
    Failed,
    Forget,
    Create,
    Ask,
    Refused,
    Blocked,
}

const MORE: [(&str, &str); 15] = [
    ("en", "Create|Ask AI|This address is not allowed|Copying is not allowed here"),
    ("es", "Crear|Preguntar a la IA|Esta dirección no está permitida|Aquí no se permite copiar"),
    ("fr", "Créer|Demander à l’IA|Cette adresse n’est pas autorisée|La copie n’est pas autorisée ici"),
    ("de", "Erstellen|KI fragen|Diese Adresse ist nicht erlaubt|Kopieren ist hier nicht erlaubt"),
    ("it", "Crea|Chiedi all’IA|Questo indirizzo non è consentito|Qui non è consentito copiare"),
    ("pt", "Criar|Perguntar à IA|Este endereço não é permitido|Não é permitido copiar aqui"),
    ("nl", "Maken|Vraag het AI|Dit adres is niet toegestaan|Kopiëren is hier niet toegestaan"),
    ("pl", "Utwórz|Zapytaj AI|Ten adres jest niedozwolony|Kopiowanie jest tu niedozwolone"),
    ("tr", "Oluştur|Yapay zekaya sor|Bu adrese izin verilmiyor|Burada kopyalamaya izin verilmiyor"),
    ("ru", "Создать|Спросить ИИ|Этот адрес запрещён|Копирование здесь запрещено"),
    ("hi", "बनाएँ|AI से पूछें|यह पता मान्य नहीं है|यहाँ कॉपी करने की अनुमति नहीं है"),
    ("ar", "إنشاء|اسأل الذكاء الاصطناعي|هذا العنوان غير مسموح|النسخ غير مسموح هنا"),
    ("ja", "作成|AI に聞く|このアドレスは使えません|ここではコピーできません"),
    ("zh", "新建|询问 AI|不允许使用此地址|此处不允许复制"),
    ("ko", "만들기|AI에게 묻기|허용되지 않는 주소입니다|여기서는 복사할 수 없습니다"),
];

const NAMES: [&str; 34] = [
    "trigger", "placeholder", "name", "list", "empty", "hint", "recent", "pinned", "suggested", "commands", "results", "close", "back", "move", "run", "open", "next", "actions", "count", "one", "wait", "copy", "copied", "modes", "again", "chosen", "mean", "voice", "failed", "forget",
    "create", "ask", "refused", "blocked",
];

const TONGUES: [(&str, &str); 15] = [
    ("en", "Search…|Type a command or search…|Command palette|Commands|No results|Try fewer letters or another word|Recent|Pinned|Suggested|Commands|Results|Close|Back|Move|Run|Open|Next|Actions|{n} results|1 result|Searching…|Copy|Copied|What you can type|Press again to confirm|{n} chosen|Did you mean|Speak|The microphone is not allowed here|Forget recent"),
    ("es", "Buscar…|Escribe un comando o busca…|Paleta de comandos|Comandos|Sin resultados|Prueba con menos letras u otra palabra|Recientes|Fijados|Sugeridos|Comandos|Resultados|Cerrar|Atrás|Mover|Ejecutar|Abrir|Siguiente|Acciones|{n} resultados|1 resultado|Buscando…|Copiar|Copiado|Qué puedes escribir|Pulsa otra vez para confirmar|{n} elegidos|Quizás quisiste decir|Hablar|El micrófono no está permitido aquí|Olvidar recientes"),
    ("fr", "Rechercher…|Tapez une commande ou cherchez…|Palette de commandes|Commandes|Aucun résultat|Essayez moins de lettres ou un autre mot|Récents|Épinglés|Suggestions|Commandes|Résultats|Fermer|Retour|Déplacer|Lancer|Ouvrir|Suivant|Actions|{n} résultats|1 résultat|Recherche…|Copier|Copié|Ce que vous pouvez taper|Appuyez encore pour confirmer|{n} choisis|Vouliez-vous dire|Parler|Le micro n’est pas autorisé ici|Oublier les récents"),
    ("de", "Suchen…|Befehl eingeben oder suchen…|Befehlspalette|Befehle|Keine Treffer|Weniger Buchstaben oder ein anderes Wort versuchen|Zuletzt|Angeheftet|Vorschläge|Befehle|Treffer|Schließen|Zurück|Bewegen|Ausführen|Öffnen|Weiter|Aktionen|{n} Treffer|1 Treffer|Suche läuft…|Kopieren|Kopiert|Was man eingeben kann|Zum Bestätigen erneut drücken|{n} gewählt|Meintest du|Sprechen|Das Mikrofon ist hier nicht erlaubt|Verlauf vergessen"),
    ("it", "Cerca…|Scrivi un comando o cerca…|Tavolozza dei comandi|Comandi|Nessun risultato|Prova con meno lettere o un’altra parola|Recenti|Fissati|Suggeriti|Comandi|Risultati|Chiudi|Indietro|Sposta|Esegui|Apri|Avanti|Azioni|{n} risultati|1 risultato|Ricerca…|Copia|Copiato|Cosa puoi scrivere|Premi ancora per confermare|{n} scelti|Forse cercavi|Parla|Il microfono non è consentito qui|Dimentica recenti"),
    ("pt", "Buscar…|Digite um comando ou busque…|Paleta de comandos|Comandos|Nenhum resultado|Tente menos letras ou outra palavra|Recentes|Fixados|Sugeridos|Comandos|Resultados|Fechar|Voltar|Mover|Executar|Abrir|Próximo|Ações|{n} resultados|1 resultado|Buscando…|Copiar|Copiado|O que você pode digitar|Pressione de novo para confirmar|{n} escolhidos|Você quis dizer|Falar|O microfone não é permitido aqui|Esquecer recentes"),
    ("nl", "Zoeken…|Typ een opdracht of zoek…|Opdrachtenpalet|Opdrachten|Geen resultaten|Probeer minder letters of een ander woord|Recent|Vastgezet|Voorgesteld|Opdrachten|Resultaten|Sluiten|Terug|Bewegen|Uitvoeren|Openen|Volgende|Acties|{n} resultaten|1 resultaat|Zoeken…|Kopiëren|Gekopieerd|Wat je kunt typen|Druk nogmaals om te bevestigen|{n} gekozen|Bedoelde je|Spreken|De microfoon is hier niet toegestaan|Recente vergeten"),
    ("pl", "Szukaj…|Wpisz polecenie lub szukaj…|Paleta poleceń|Polecenia|Brak wyników|Spróbuj mniej liter lub innego słowa|Ostatnie|Przypięte|Sugerowane|Polecenia|Wyniki|Zamknij|Wstecz|Przesuń|Uruchom|Otwórz|Dalej|Działania|Wyniki: {n}|1 wynik|Szukam…|Kopiuj|Skopiowano|Co można wpisać|Naciśnij ponownie, aby potwierdzić|Wybrane: {n}|Czy chodziło o|Mów|Mikrofon jest tu niedozwolony|Zapomnij ostatnie"),
    ("tr", "Ara…|Komut yaz veya ara…|Komut paleti|Komutlar|Sonuç yok|Daha az harf ya da başka bir kelime dene|Son kullanılan|Sabitlenen|Önerilen|Komutlar|Sonuçlar|Kapat|Geri|Gez|Çalıştır|Aç|İleri|İşlemler|{n} sonuç|1 sonuç|Aranıyor…|Kopyala|Kopyalandı|Neler yazabilirsin|Onaylamak için tekrar bas|{n} seçildi|Bunu mu demek istedin|Konuş|Mikrofona burada izin yok|Geçmişi unut"),
    ("ru", "Поиск…|Введите команду или запрос…|Палитра команд|Команды|Ничего не найдено|Попробуйте меньше букв или другое слово|Недавние|Закреплённые|Рекомендуемые|Команды|Результаты|Закрыть|Назад|Выбор|Выполнить|Открыть|Далее|Действия|Найдено: {n}|Найдено: 1|Идёт поиск…|Копировать|Скопировано|Что можно ввести|Нажмите ещё раз для подтверждения|Выбрано: {n}|Возможно, вы имели в виду|Говорить|Микрофон здесь запрещён|Забыть недавние"),
    ("hi", "खोजें…|कमांड लिखें या खोजें…|कमांड पैलेट|कमांड|कोई परिणाम नहीं|कम अक्षर या दूसरा शब्द आज़माएँ|हाल के|पिन किए|सुझाव|कमांड|परिणाम|बंद करें|वापस|चलें|चलाएँ|खोलें|आगे|क्रियाएँ|{n} परिणाम|1 परिणाम|खोज जारी…|कॉपी करें|कॉपी हुआ|आप क्या लिख सकते हैं|पुष्टि के लिए फिर दबाएँ|{n} चुने|क्या आपका मतलब था|बोलें|यहाँ माइक्रोफ़ोन की अनुमति नहीं है|हाल के भूलें"),
    ("ar", "بحث…|اكتب أمرًا أو ابحث…|لوحة الأوامر|الأوامر|لا نتائج|جرّب أحرفًا أقل أو كلمة أخرى|الأخيرة|المثبتة|المقترحة|الأوامر|النتائج|إغلاق|رجوع|تنقّل|تشغيل|فتح|التالي|إجراءات|{n} نتائج|نتيجة واحدة|جارٍ البحث…|نسخ|تم النسخ|ما يمكنك كتابته|اضغط مرة أخرى للتأكيد|{n} محدد|هل تقصد|تحدّث|الميكروفون غير مسموح هنا|نسيان الأخيرة"),
    ("ja", "検索…|コマンドを入力または検索…|コマンドパレット|コマンド|見つかりません|文字を減らすか別の言葉で試してください|最近|ピン留め|おすすめ|コマンド|結果|閉じる|戻る|移動|実行|開く|次へ|操作|{n} 件|1 件|検索中…|コピー|コピーしました|入力できるもの|もう一度押して確定|{n} 件選択|もしかして|話す|ここではマイクを使えません|最近の項目を消す"),
    ("zh", "搜索…|输入命令或搜索…|命令面板|命令|没有结果|试试更少的字母或换个词|最近|已固定|推荐|命令|结果|关闭|返回|移动|运行|打开|下一步|操作|{n} 个结果|1 个结果|搜索中…|复制|已复制|可以输入什么|再按一次确认|已选 {n} 个|你是不是要找|说话|此处不允许使用麦克风|清除最近"),
    ("ko", "검색…|명령을 입력하거나 검색…|명령 팔레트|명령|결과 없음|글자를 줄이거나 다른 단어를 써 보세요|최근|고정됨|추천|명령|결과|닫기|뒤로|이동|실행|열기|다음|작업|결과 {n}개|결과 1개|검색 중…|복사|복사됨|입력할 수 있는 것|확인하려면 다시 누르세요|{n}개 선택|이것을 찾으셨나요|말하기|여기서는 마이크를 쓸 수 없습니다|최근 기록 지우기"),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Speech {
    pub lang: Option<String>,
    pub own: CmdModes,
}

impl Speech {
    pub fn code(&self) -> &'static str {
        let wanted = self.lang.as_deref().unwrap_or("en").trim().to_lowercase();
        let short = wanted.split(['-', '_']).next().unwrap_or_default();
        TONGUES.iter().find(|(code, _)| *code == short).map_or("en", |(code, _)| *code)
    }

    pub fn say(&self, word: Word) -> String {
        if let Some((_, own)) = self.own.0.iter().find(|(name, _)| name == NAMES[word as usize]) {
            return own.clone();
        }
        let code = self.code();
        let own = |table: &'static [(&str, &str); 15]| table.iter().find(|(own, _)| *own == code).map_or("", |(_, words)| *words).split('|');
        own(&TONGUES).chain(own(&MORE)).nth(word as usize).unwrap_or_default().to_string()
    }

    pub fn count(&self, word: Word, number: usize) -> String {
        self.say(word).replace("{n}", &number.to_string())
    }
}
