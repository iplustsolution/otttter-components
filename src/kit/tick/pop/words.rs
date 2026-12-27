#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Close,
    Copy,
    Copied,
    Refused,
    Send,
    Thanks,
    Save,
    Cancel,
    Reset,
    Apply,
    Search,
    Nothing,
    Back,
    Next,
    Skip,
    Done,
    Step,
    Retry,
    Remove,
    Open,
    Tell,
    Stars,
    Empty,
    Unsafe,
    Loading,
    Up,
    Down,
    Chosen,
    Less,
    More,
    Link,
    Result,
    Pin,
    Clear,
}

const NAMES: [&str; 34] = [
    "close", "copy", "copied", "refused", "send", "thanks", "save", "cancel", "reset", "apply", "search", "nothing", "back", "next", "skip", "done", "step", "retry", "remove", "open", "tell",
    "stars", "empty", "unsafe", "loading", "up", "down", "chosen", "less", "more", "link", "result", "pin", "clear",
];

const TONGUES: [(&str, &str); 15] = [
    ("en", "Close|Copy|Copied|Copy it by hand|Send|Thank you. We got it.|Save|Cancel|Reset|Apply|Search|Nothing found|Back|Next|Skip|Done|{n} of {m}|Try again|Remove|Open|Tell us more, if you like|{n} of 5 stars|Write something first|This address is not allowed|Loading|Move up|Move down|{n} chosen|Less|More|Link|Result|Keep open|Clear"),
    ("es", "Cerrar|Copiar|Copiado|Cópialo a mano|Enviar|Gracias. Lo hemos recibido.|Guardar|Cancelar|Restablecer|Aplicar|Buscar|Sin resultados|Atrás|Siguiente|Omitir|Listo|{n} de {m}|Intentar de nuevo|Quitar|Abrir|Cuéntanos más, si quieres|{n} de 5 estrellas|Escribe algo primero|Esta dirección no está permitida|Cargando|Subir|Bajar|{n} elegidos|Menos|Más|Enlace|Resultado|Mantener abierto|Borrar"),
    ("fr", "Fermer|Copier|Copié|Copiez-le à la main|Envoyer|Merci. C’est bien reçu.|Enregistrer|Annuler|Réinitialiser|Appliquer|Rechercher|Aucun résultat|Retour|Suivant|Passer|Terminé|{n} sur {m}|Réessayer|Retirer|Ouvrir|Dites-nous en plus, si vous voulez|{n} étoiles sur 5|Écrivez d’abord quelque chose|Cette adresse n’est pas autorisée|Chargement|Monter|Descendre|{n} choisis|Moins|Plus|Lien|Résultat|Garder ouvert|Effacer"),
    ("de", "Schließen|Kopieren|Kopiert|Bitte von Hand kopieren|Senden|Danke. Es ist angekommen.|Speichern|Abbrechen|Zurücksetzen|Anwenden|Suchen|Nichts gefunden|Zurück|Weiter|Überspringen|Fertig|{n} von {m}|Noch einmal versuchen|Entfernen|Öffnen|Erzähl uns mehr, wenn du magst|{n} von 5 Sternen|Schreib zuerst etwas|Diese Adresse ist nicht erlaubt|Lädt|Nach oben|Nach unten|{n} gewählt|Weniger|Mehr|Link|Ergebnis|Offen lassen|Leeren"),
    ("it", "Chiudi|Copia|Copiato|Copialo a mano|Invia|Grazie. Lo abbiamo ricevuto.|Salva|Annulla|Ripristina|Applica|Cerca|Nessun risultato|Indietro|Avanti|Salta|Fatto|{n} di {m}|Riprova|Rimuovi|Apri|Dicci di più, se vuoi|{n} stelle su 5|Scrivi prima qualcosa|Questo indirizzo non è consentito|Caricamento|Sposta su|Sposta giù|{n} scelti|Meno|Più|Link|Risultato|Tieni aperto|Svuota"),
    ("pt", "Fechar|Copiar|Copiado|Copie à mão|Enviar|Obrigado. Recebemos.|Salvar|Cancelar|Redefinir|Aplicar|Buscar|Nada encontrado|Voltar|Próximo|Pular|Pronto|{n} de {m}|Tentar de novo|Remover|Abrir|Conte mais, se quiser|{n} de 5 estrelas|Escreva algo primeiro|Este endereço não é permitido|Carregando|Mover para cima|Mover para baixo|{n} escolhidos|Menos|Mais|Link|Resultado|Manter aberto|Limpar"),
    ("nl", "Sluiten|Kopiëren|Gekopieerd|Kopieer het met de hand|Versturen|Dank je. We hebben het.|Opslaan|Annuleren|Herstellen|Toepassen|Zoeken|Niets gevonden|Terug|Volgende|Overslaan|Klaar|{n} van {m}|Opnieuw proberen|Verwijderen|Openen|Vertel ons meer, als je wilt|{n} van 5 sterren|Schrijf eerst iets|Dit adres is niet toegestaan|Laden|Omhoog|Omlaag|{n} gekozen|Minder|Meer|Link|Uitkomst|Open houden|Wissen"),
    ("tr", "Kapat|Kopyala|Kopyalandı|Elle kopyala|Gönder|Teşekkürler. Bize ulaştı.|Kaydet|Vazgeç|Sıfırla|Uygula|Ara|Sonuç yok|Geri|İleri|Geç|Tamam|{n}/{m}|Yeniden dene|Kaldır|Aç|İstersen biraz daha anlat|5 yıldızdan {n}|Önce bir şey yaz|Bu adrese izin yok|Yükleniyor|Yukarı taşı|Aşağı taşı|{n} seçildi|Daha az|Daha çok|Bağlantı|Sonuç|Açık tut|Temizle"),
    ("ru", "Закрыть|Копировать|Скопировано|Скопируйте вручную|Отправить|Спасибо. Мы всё получили.|Сохранить|Отмена|Сбросить|Применить|Поиск|Ничего не найдено|Назад|Далее|Пропустить|Готово|{n} из {m}|Повторить|Убрать|Открыть|Расскажите подробнее, если хотите|{n} из 5 звёзд|Сначала напишите что-нибудь|Этот адрес запрещён|Загрузка|Выше|Ниже|Выбрано: {n}|Меньше|Больше|Ссылка|Результат|Не закрывать|Очистить"),
    ("hi", "बंद करें|कॉपी करें|कॉपी हुआ|हाथ से कॉपी करें|भेजें|धन्यवाद। हमें मिल गया।|सहेजें|रद्द करें|रीसेट करें|लागू करें|खोजें|कुछ नहीं मिला|पीछे|आगे|छोड़ें|हो गया|{m} में से {n}|फिर कोशिश करें|हटाएँ|खोलें|चाहें तो और बताएँ|5 में से {n} सितारे|पहले कुछ लिखें|इस पते की अनुमति नहीं है|लोड हो रहा है|ऊपर ले जाएँ|नीचे ले जाएँ|{n} चुने गए|कम|ज़्यादा|लिंक|नतीजा|खुला रखें|साफ़ करें"),
    ("ar", "إغلاق|نسخ|تم النسخ|انسخه يدويا|إرسال|شكرا. وصلنا ذلك.|حفظ|إلغاء|إعادة ضبط|تطبيق|بحث|لا نتائج|رجوع|التالي|تخط|تم|{n} من {m}|حاول مرة أخرى|إزالة|فتح|أخبرنا المزيد إن أردت|{n} من 5 نجوم|اكتب شيئا أولا|هذا العنوان غير مسموح|جار التحميل|تحريك لأعلى|تحريك لأسفل|تم اختيار {n}|أقل|أكثر|رابط|النتيجة|إبقاء مفتوحا|مسح"),
    ("ja", "閉じる|コピー|コピーしました|手動でコピーしてください|送信|ありがとうございます。受け取りました。|保存|キャンセル|リセット|適用|検索|見つかりません|戻る|次へ|スキップ|完了|{m} 中 {n}|もう一度試す|外す|開く|よければ詳しく教えてください|星 5 つ中 {n}|先に何か入力してください|このアドレスは使えません|読み込み中|上へ移動|下へ移動|{n} 件を選択|減らす|増やす|リンク|結果|開いたままにする|消去"),
    ("zh", "关闭|复制|已复制|请手动复制|发送|谢谢，我们收到了。|保存|取消|重置|应用|搜索|没有找到|返回|下一步|跳过|完成|{n} / {m}|重试|移除|打开|愿意的话再多说一点|5 星中的 {n} 星|请先写点内容|不允许使用这个地址|加载中|上移|下移|已选 {n} 项|减少|增加|链接|结果|保持打开|清除"),
    ("ko", "닫기|복사|복사됨|직접 복사해 주세요|보내기|감사합니다. 잘 받았습니다.|저장|취소|초기화|적용|검색|찾을 수 없음|뒤로|다음|건너뛰기|완료|{m} 중 {n}|다시 시도|제거|열기|원하면 더 알려 주세요|별 5개 중 {n}개|먼저 내용을 적어 주세요|허용되지 않는 주소입니다|불러오는 중|위로|아래로|{n}개 선택됨|줄이기|늘리기|링크|결과|열어 두기|지우기"),
    ("pl", "Zamknij|Kopiuj|Skopiowano|Skopiuj ręcznie|Wyślij|Dziękujemy. Mamy to.|Zapisz|Anuluj|Przywróć|Zastosuj|Szukaj|Nic nie znaleziono|Wstecz|Dalej|Pomiń|Gotowe|{n} z {m}|Spróbuj ponownie|Usuń|Otwórz|Napisz więcej, jeśli chcesz|{n} z 5 gwiazdek|Najpierw coś napisz|Ten adres jest niedozwolony|Ładowanie|W górę|W dół|Wybrano: {n}|Mniej|Więcej|Link|Wynik|Zostaw otwarte|Wyczyść"),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PopWords(pub Vec<(String, String)>);

impl<A: ToString, B: ToString, const N: usize> From<[(A, B); N]> for PopWords {
    fn from(words: [(A, B); N]) -> PopWords {
        PopWords(words.iter().map(|(name, word)| (name.to_string(), word.to_string())).collect())
    }
}

impl<A: ToString, B: ToString> From<Vec<(A, B)>> for PopWords {
    fn from(words: Vec<(A, B)>) -> PopWords {
        PopWords(words.iter().map(|(name, word)| (name.to_string(), word.to_string())).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Speech {
    pub lang: Option<String>,
    pub own: PopWords,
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
        TONGUES.iter().find(|(own, _)| *own == code).and_then(|(_, words)| words.split('|').nth(word as usize)).unwrap_or_default().to_string()
    }

    pub fn count(&self, word: Word, number: usize, all: usize) -> String {
        self.say(word).replace("{n}", &number.to_string()).replace("{m}", &all.to_string())
    }
}

pub fn counts() -> Vec<(&'static str, usize)> {
    std::iter::once(("names", NAMES.len())).chain(TONGUES.iter().map(|(code, words)| (*code, words.split('|').count()))).collect()
}
