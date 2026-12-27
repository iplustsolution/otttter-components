use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Name,
    Close,
    Clear,
    Less,
    New,
    Undo,
    Copy,
    Copied,
    Send,
    Times,
    Step,
    Good,
    Bad,
    Warn,
    Info,
    Busy,
    Accept,
    Decline,
    Many,
}

const NAMES: [&str; 19] = [
    "name", "close", "clear", "less", "new", "undo", "copy", "copied", "send", "times", "step", "good", "bad", "warn", "info", "busy", "accept", "decline", "many",
];

const TONGUES: [(&str, &str); 14] = [
    ("en", "Notifications|Close|Clear all|Show less|{n} new|Undo|Copy|Copied|Send|{n} times|Step {n} of {m}|Success|Error|Warning|Info|Loading|Accept|Decline|{n} notifications"),
    ("es", "Notificaciones|Cerrar|Borrar todo|Ver menos|{n} nuevas|Deshacer|Copiar|Copiado|Enviar|{n} veces|Paso {n} de {m}|Listo|Error|Aviso|Información|Cargando|Aceptar|Rechazar|{n} notificaciones"),
    ("fr", "Notifications|Fermer|Tout effacer|Réduire|{n} de plus|Annuler|Copier|Copié|Envoyer|{n} fois|Étape {n} sur {m}|Réussi|Erreur|Attention|Info|Chargement|Accepter|Refuser|{n} notifications"),
    ("de", "Mitteilungen|Schließen|Alle löschen|Weniger|{n} neu|Rückgängig|Kopieren|Kopiert|Senden|{n} Mal|Schritt {n} von {m}|Erledigt|Fehler|Achtung|Hinweis|Lädt|Annehmen|Ablehnen|{n} Mitteilungen"),
    ("it", "Notifiche|Chiudi|Cancella tutto|Mostra meno|{n} nuove|Annulla|Copia|Copiato|Invia|{n} volte|Passo {n} di {m}|Fatto|Errore|Attenzione|Info|Caricamento|Accetta|Rifiuta|{n} notifiche"),
    ("pt", "Notificações|Fechar|Limpar tudo|Ver menos|{n} novas|Desfazer|Copiar|Copiado|Enviar|{n} vezes|Passo {n} de {m}|Pronto|Erro|Aviso|Informação|Carregando|Aceitar|Recusar|{n} notificações"),
    ("nl", "Meldingen|Sluiten|Alles wissen|Minder|{n} nieuw|Ongedaan maken|Kopiëren|Gekopieerd|Verstuur|{n} keer|Stap {n} van {m}|Gelukt|Fout|Let op|Info|Laden|Opnemen|Weigeren|{n} meldingen"),
    ("tr", "Bildirimler|Kapat|Tümünü sil|Daha az|{n} yeni|Geri al|Kopyala|Kopyalandı|Gönder|{n} kez|Adım {n}/{m}|Tamam|Hata|Uyarı|Bilgi|Yükleniyor|Kabul et|Reddet|{n} bildirim"),
    ("ru", "Уведомления|Закрыть|Очистить всё|Свернуть|Новых: {n}|Отменить|Копировать|Скопировано|Отправить|{n} раз|Шаг {n} из {m}|Готово|Ошибка|Внимание|Инфо|Загрузка|Принять|Отклонить|Уведомлений: {n}"),
    ("hi", "सूचनाएँ|बंद करें|सब हटाएँ|कम दिखाएँ|{n} नई|वापस लें|कॉपी करें|कॉपी हुआ|भेजें|{n} बार|चरण {n}/{m}|सफल|त्रुटि|चेतावनी|जानकारी|लोड हो रहा है|स्वीकारें|मना करें|{n} सूचनाएँ"),
    ("ar", "الإشعارات|إغلاق|مسح الكل|عرض أقل|{n} جديد|تراجع|نسخ|تم النسخ|إرسال|{n} مرات|الخطوة {n} من {m}|تم|خطأ|تنبيه|معلومة|جارٍ التحميل|قبول|رفض|{n} إشعارات"),
    ("ja", "通知|閉じる|すべて消去|折りたたむ|新着 {n} 件|元に戻す|コピー|コピーしました|送信|{n} 回|{m} 中 {n}|完了|エラー|警告|お知らせ|読み込み中|応答|拒否|通知 {n} 件"),
    ("zh", "通知|关闭|全部清除|收起|{n} 条新通知|撤销|复制|已复制|发送|{n} 次|第 {n} 步，共 {m} 步|成功|错误|警告|信息|加载中|接听|拒绝|{n} 条通知"),
    ("ko", "알림|닫기|모두 지우기|접기|새 알림 {n}개|실행 취소|복사|복사됨|보내기|{n}번|{m}단계 중 {n}단계|완료|오류|주의|안내|불러오는 중|수락|거절|알림 {n}개"),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToastPairs(pub Rc<Vec<(String, String)>>);

impl<A: Into<String>, B: Into<String>, const N: usize> From<[(A, B); N]> for ToastPairs {
    fn from(words: [(A, B); N]) -> ToastPairs {
        ToastPairs(Rc::new(words.into_iter().map(|(name, word)| (name.into(), word.into())).collect()))
    }
}

impl<A: Into<String>, B: Into<String>> From<Vec<(A, B)>> for ToastPairs {
    fn from(words: Vec<(A, B)>) -> ToastPairs {
        ToastPairs(Rc::new(words.into_iter().map(|(name, word)| (name.into(), word.into())).collect()))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Speech {
    pub lang: Option<String>,
    pub own: ToastPairs,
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

    pub fn count(&self, word: Word, number: usize) -> String {
        self.say(word).replace("{n}", &number.to_string())
    }

    pub fn kind(&self, kind: &str) -> Option<String> {
        let word = match kind {
            "good" | "success" => Word::Good,
            "bad" | "danger" | "error" => Word::Bad,
            "warn" | "warning" | "caution" => Word::Warn,
            "info" => Word::Info,
            "busy" => Word::Busy,
            _ => return None,
        };
        Some(self.say(word))
    }
}
