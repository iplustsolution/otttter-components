const KEYS: &str = "title|count|left|check|fix|done|done_text|send|next|back|copy|copied|more|search|none|fix_all|keep|kept|fixed|retry|wait|offline|online|mine|theirs|request|step|row|column|save|warning|hint|close|walk|other|first";

const TONGUES: [(&str, &str); 14] = [
    ("en", "Please check these answers|{n} to fix|{n} of {m} left|{n} to look at|Fix|All good|You can send it again.|Send again|Next|Back|Copy all|Copied|Show {n} more|Search|Nothing found|Fix all|Keep it|Kept|Fixed|Try again|Try again in {t}|You are offline. Your answers are safe here.|You are back online.|Keep mine|Take theirs|Request|Step|Row|Column|Save as a file|Warning|Tip|Close|{n} of {m}|Other|First"),
    ("es", "Revisa estas respuestas|{n} por corregir|Quedan {n} de {m}|{n} por revisar|Corregir|Todo bien|Ya puedes enviarlo.|Enviar de nuevo|Siguiente|Anterior|Copiar todo|Copiado|Mostrar {n} más|Buscar|No hay resultados|Corregir todo|Dejarlo así|Aceptado|Corregido|Reintentar|Reintentar en {t}|Sin conexión. Tus respuestas están a salvo.|Vuelves a tener conexión.|Mantener lo mío|Usar lo suyo|Solicitud|Paso|Fila|Columna|Guardar archivo|Aviso|Consejo|Cerrar|{n} de {m}|Otros|Primero"),
    ("fr", "Vérifiez ces réponses|{n} à corriger|Encore {n} sur {m}|{n} à vérifier|Corriger|Tout est bon|Vous pouvez renvoyer.|Renvoyer|Suivant|Précédent|Tout copier|Copié|Afficher {n} de plus|Rechercher|Aucun résultat|Tout corriger|Garder ainsi|Accepté|Corrigé|Réessayer|Réessayer dans {t}|Vous êtes hors ligne. Vos réponses sont conservées.|Vous êtes de nouveau en ligne.|Garder la mienne|Prendre l’autre|Requête|Étape|Ligne|Colonne|Enregistrer le fichier|Attention|Conseil|Fermer|{n} sur {m}|Autres|D’abord"),
    ("de", "Bitte prüfe diese Angaben|{n} zu korrigieren|Noch {n} von {m}|{n} zu prüfen|Korrigieren|Alles in Ordnung|Du kannst erneut senden.|Erneut senden|Weiter|Zurück|Alles kopieren|Kopiert|{n} weitere zeigen|Suchen|Nichts gefunden|Alle korrigieren|So lassen|Belassen|Korrigiert|Erneut versuchen|Erneut in {t}|Du bist offline. Deine Angaben bleiben erhalten.|Du bist wieder online.|Meine behalten|Andere übernehmen|Anfrage|Schritt|Zeile|Spalte|Als Datei sichern|Warnung|Tipp|Schließen|{n} von {m}|Weitere|Zuerst"),
    ("it", "Controlla queste risposte|{n} da correggere|Ancora {n} su {m}|{n} da controllare|Correggi|Tutto a posto|Puoi inviare di nuovo.|Invia di nuovo|Avanti|Indietro|Copia tutto|Copiato|Mostra altri {n}|Cerca|Nessun risultato|Correggi tutto|Lascia così|Accettato|Corretto|Riprova|Riprova tra {t}|Sei offline. Le tue risposte sono al sicuro.|Sei di nuovo online.|Tieni la mia|Usa l’altra|Richiesta|Passo|Riga|Colonna|Salva file|Attenzione|Consiglio|Chiudi|{n} di {m}|Altro|Prima"),
    ("pt", "Confira estas respostas|{n} para corrigir|Faltam {n} de {m}|{n} para conferir|Corrigir|Tudo certo|Você já pode enviar.|Enviar de novo|Próximo|Anterior|Copiar tudo|Copiado|Mostrar mais {n}|Buscar|Nada encontrado|Corrigir tudo|Deixar assim|Aceito|Corrigido|Tentar de novo|Tentar em {t}|Você está sem conexão. Suas respostas estão seguras.|Você está online de novo.|Manter a minha|Usar a outra|Pedido|Etapa|Linha|Coluna|Salvar arquivo|Aviso|Dica|Fechar|{n} de {m}|Outros|Primeiro"),
    ("nl", "Controleer deze antwoorden|{n} te verbeteren|Nog {n} van {m}|{n} te bekijken|Verbeteren|Alles klopt|U kunt opnieuw verzenden.|Opnieuw verzenden|Volgende|Vorige|Alles kopiëren|Gekopieerd|Nog {n} tonen|Zoeken|Niets gevonden|Alles verbeteren|Zo laten|Behouden|Verbeterd|Opnieuw proberen|Opnieuw over {t}|U bent offline. Uw antwoorden blijven bewaard.|U bent weer online.|Die van mij houden|De andere nemen|Verzoek|Stap|Rij|Kolom|Bestand opslaan|Let op|Tip|Sluiten|{n} van {m}|Overig|Eerst"),
    ("tr", "Lütfen bu yanıtları kontrol edin|Düzeltilecek: {n}|Kalan: {n} / {m}|Bakılacak: {n}|Düzelt|Her şey tamam|Yeniden gönderebilirsiniz.|Yeniden gönder|Sonraki|Önceki|Tümünü kopyala|Kopyalandı|{n} tane daha göster|Ara|Sonuç yok|Tümünü düzelt|Böyle kalsın|Kabul edildi|Düzeltildi|Yeniden dene|{t} sonra yeniden dene|Çevrimdışısınız. Yanıtlarınız güvende.|Yeniden çevrimiçisiniz.|Benimki kalsın|Diğerini al|İstek|Adım|Satır|Sütun|Dosya olarak kaydet|Uyarı|İpucu|Kapat|{n} / {m}|Diğer|Önce"),
    ("ru", "Проверьте эти ответы|Исправить: {n}|Осталось: {n} из {m}|Проверить: {n}|Исправить|Всё в порядке|Можно отправить ещё раз.|Отправить ещё раз|Далее|Назад|Копировать всё|Скопировано|Показать ещё {n}|Поиск|Ничего не найдено|Исправить всё|Оставить так|Оставлено|Исправлено|Повторить|Повторить через {t}|Нет сети. Ваши ответы сохранены.|Связь восстановлена.|Оставить моё|Взять чужое|Запрос|Шаг|Строка|Столбец|Сохранить файл|Внимание|Совет|Закрыть|{n} из {m}|Другое|Сначала"),
    ("hi", "कृपया ये उत्तर जाँचें|{n} ठीक करने हैं|{m} में से {n} बाकी|{n} देखने हैं|ठीक करें|सब ठीक है|अब फिर भेज सकते हैं।|फिर भेजें|आगे|पीछे|सब कॉपी करें|कॉपी हो गया|{n} और दिखाएँ|खोजें|कुछ नहीं मिला|सब ठीक करें|ऐसे ही रखें|रखा गया|ठीक हुआ|फिर कोशिश करें|{t} में फिर कोशिश करें|आप ऑफ़लाइन हैं। आपके उत्तर सुरक्षित हैं।|आप फिर ऑनलाइन हैं।|मेरा रखें|दूसरा लें|अनुरोध|चरण|पंक्ति|कॉलम|फ़ाइल सहेजें|चेतावनी|सुझाव|बंद करें|{m} में से {n}|अन्य|पहले"),
    ("ar", "يرجى مراجعة هذه الإجابات|للتصحيح: {n}|المتبقي: {n} من {m}|للمراجعة: {n}|تصحيح|كل شيء صحيح|يمكنك الإرسال مرة أخرى.|إرسال مرة أخرى|التالي|السابق|نسخ الكل|تم النسخ|عرض {n} أخرى|بحث|لا توجد نتائج|تصحيح الكل|إبقاؤه كما هو|تم القبول|تم التصحيح|إعادة المحاولة|إعادة المحاولة بعد {t}|أنت غير متصل. إجاباتك محفوظة.|عاد الاتصال.|إبقاء نسختي|أخذ النسخة الأخرى|الطلب|الخطوة|الصف|العمود|حفظ كملف|تنبيه|نصيحة|إغلاق|{n} من {m}|أخرى|أولاً"),
    ("ja", "入力内容をご確認ください|修正 {n} 件|残り {n} / {m} 件|確認 {n} 件|修正する|すべて完了です|もう一度送信できます。|もう一度送信|次へ|前へ|すべてコピー|コピーしました|さらに {n} 件表示|検索|見つかりません|すべて修正|このままにする|了承済み|修正済み|再試行|{t} 後に再試行|オフラインです。入力内容は保存されています。|オンラインに戻りました。|自分の内容を残す|相手の内容にする|リクエスト|ステップ|行|列|ファイルに保存|注意|ヒント|閉じる|{n} / {m}|その他|最初"),
    ("zh", "请检查以下内容|{n} 处需要修改|还剩 {n} / {m} 处|{n} 处需要确认|修改|全部正确|可以重新提交了。|重新提交|下一个|上一个|全部复制|已复制|再显示 {n} 条|搜索|没有结果|全部修正|保持不变|已保留|已修正|重试|{t} 后重试|您已离线，填写的内容不会丢失。|已恢复连接。|保留我的|采用对方的|请求|步骤|行|列|保存为文件|警告|提示|关闭|{n} / {m}|其他|首先"),
    ("ko", "입력한 내용을 확인해 주세요|수정할 항목 {n}개|{m}개 중 {n}개 남음|확인할 항목 {n}개|수정|모두 완료|다시 보낼 수 있습니다.|다시 보내기|다음|이전|모두 복사|복사됨|{n}개 더 보기|검색|결과 없음|모두 수정|그대로 두기|유지함|수정됨|다시 시도|{t} 후 다시 시도|오프라인입니다. 입력한 내용은 안전합니다.|다시 연결되었습니다.|내 것 유지|상대 것 사용|요청|단계|행|열|파일로 저장|주의|도움말|닫기|{n} / {m}|기타|먼저"),
];

const SERVER: [&str; 14] = [
    "The server did not answer as it should.",
    "El servidor no respondió como debía.",
    "Le serveur n’a pas répondu correctement.",
    "Der Server hat nicht richtig geantwortet.",
    "Il server non ha risposto correttamente.",
    "O servidor não respondeu como devia.",
    "De server gaf geen goed antwoord.",
    "Sunucu doğru yanıt vermedi.",
    "Сервер ответил неправильно.",
    "सर्वर ने सही उत्तर नहीं दिया।",
    "لم يستجب الخادم كما ينبغي.",
    "サーバーから正しい応答がありませんでした。",
    "服务器没有正确响应。",
    "서버가 올바르게 응답하지 않았습니다.",
];

const HEADS: [&str; 14] = [
    "Value|Problem",
    "Valor|Problema",
    "Valeur|Problème",
    "Wert|Problem",
    "Valore|Problema",
    "Valor|Problema",
    "Waarde|Probleem",
    "Değer|Sorun",
    "Значение|Проблема",
    "मान|समस्या",
    "القيمة|المشكلة",
    "値|問題",
    "值|问题",
    "값|문제",
];

#[derive(Clone, Default)]
pub struct Says {
    pub lang: Option<String>,
    pub own: Vec<(String, String)>,
}

impl Says {
    fn tongue(&self) -> usize {
        let find = |code: &str| TONGUES.iter().position(|(known, _)| *known == code);
        let code = self.lang.as_deref().unwrap_or("en").trim().to_lowercase();
        find(&code).or_else(|| find(code.split(['-', '_']).next().unwrap_or_default())).unwrap_or(0)
    }

    pub fn say(&self, key: &str) -> String {
        if let Some((_, own)) = self.own.iter().find(|(known, _)| known == key) {
            return own.clone();
        }
        match KEYS.split('|').position(|known| known == key) {
            Some(at) => TONGUES[self.tongue()].1.split('|').nth(at).unwrap_or_default().into(),
            None => SERVER[self.tongue()].into(),
        }
    }

    pub fn count(&self, key: &str, n: usize, m: usize) -> String {
        self.say(key).replace("{n}", &n.to_string()).replace("{m}", &m.to_string())
    }

    pub fn heads(&self) -> [String; 2] {
        let mut usual = HEADS[self.tongue()].split('|');
        ["value", "problem"].map(|key| {
            let usual = usual.next().unwrap_or_default();
            self.own.iter().find(|(known, _)| known == key).map_or_else(|| usual.into(), |(_, own)| own.clone())
        })
    }

    pub fn after(&self, seconds: u32) -> String {
        self.say("wait").replace("{t}", &clock(seconds))
    }

    pub fn dir(&self) -> Option<&'static str> {
        self.lang.as_deref().map(|lang| if lang.trim().to_lowercase().starts_with("ar") { "rtl" } else { "ltr" })
    }
}

pub fn clock(seconds: u32) -> String {
    let (hours, minutes, rest) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{rest:02}")
    } else {
        format!("{minutes}:{rest:02}")
    }
}
