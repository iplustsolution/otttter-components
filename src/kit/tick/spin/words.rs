use crate::kit::when::tongue;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Say {
    Loading,
    Done,
    Failed,
    Paused,
    Waiting,
    Still,
    Late,
    Again,
    Cancel,
    Offline,
    Of,
    Left,
    Thinking,
    Place,
    Pull,
    Release,
    Keep,
}

impl Say {
    pub const ALL: [Say; 17] = [
        Say::Loading,
        Say::Done,
        Say::Failed,
        Say::Paused,
        Say::Waiting,
        Say::Still,
        Say::Late,
        Say::Again,
        Say::Cancel,
        Say::Offline,
        Say::Of,
        Say::Left,
        Say::Thinking,
        Say::Place,
        Say::Pull,
        Say::Release,
        Say::Keep,
    ];
}

const SAID: [(&str, &str); 14] = [
    ("en", "Loading|Done|Failed|Paused|Waiting|Still working…|This is taking longer than usual.|Try again|Cancel|You are offline. We go on as soon as you are back.|{} of {}|{} left|Thinking|Your place in the line|Pull to refresh|Let go to refresh|Please keep this page open."),
    ("es", "Cargando|Listo|Error|En pausa|En espera|Seguimos trabajando…|Está tardando más de lo normal.|Reintentar|Cancelar|Sin conexión. Seguimos en cuanto vuelvas.|{} de {}|Quedan {}|Pensando|Tu puesto en la cola|Desliza para actualizar|Suelta para actualizar|No cierres esta página."),
    ("fr", "Chargement|Terminé|Échec|En pause|En attente|Toujours en cours…|Cela prend plus de temps que d’habitude.|Réessayer|Annuler|Hors ligne. Nous reprendrons dès votre retour.|{} sur {}|Encore {}|Réflexion|Votre place dans la file|Tirer pour actualiser|Relâcher pour actualiser|Gardez cette page ouverte."),
    ("de", "Wird geladen|Fertig|Fehlgeschlagen|Pausiert|Wartet|Läuft noch…|Das dauert länger als sonst.|Erneut versuchen|Abbrechen|Du bist offline. Es geht weiter, sobald du zurück bist.|{} von {}|Noch {}|Denkt nach|Dein Platz in der Schlange|Zum Aktualisieren ziehen|Zum Aktualisieren loslassen|Bitte lass diese Seite offen."),
    ("it", "Caricamento|Fatto|Non riuscito|In pausa|In attesa|Ancora al lavoro…|Ci vuole più del solito.|Riprova|Annulla|Sei offline. Riprendiamo appena torni.|{} di {}|Mancano {}|Sto pensando|Il tuo posto in fila|Trascina per aggiornare|Rilascia per aggiornare|Tieni aperta questa pagina."),
    ("pt", "Carregando|Pronto|Falhou|Pausado|Em espera|Ainda trabalhando…|Está demorando mais que o normal.|Tentar de novo|Cancelar|Você está offline. Continuamos assim que você voltar.|{} de {}|Faltam {}|Pensando|Seu lugar na fila|Puxe para atualizar|Solte para atualizar|Mantenha esta página aberta."),
    ("nl", "Laden|Klaar|Mislukt|Gepauzeerd|Wacht|Nog bezig…|Dit duurt langer dan normaal.|Opnieuw proberen|Annuleren|Je bent offline. We gaan verder zodra je terug bent.|{} van {}|Nog {}|Denkt na|Je plek in de rij|Trek om te vernieuwen|Laat los om te vernieuwen|Houd deze pagina open."),
    ("tr", "Yükleniyor|Tamam|Başarısız|Duraklatıldı|Bekliyor|Hâlâ çalışıyor…|Bu, normalden uzun sürüyor.|Yeniden dene|İptal|Çevrimdışısın. Döndüğünde devam edeceğiz.|{} / {}|{} kaldı|Düşünüyor|Sıradaki yerin|Yenilemek için çek|Yenilemek için bırak|Lütfen bu sayfayı açık tut."),
    ("ru", "Загрузка|Готово|Ошибка|Пауза|Ожидание|Всё ещё работаем…|Это занимает больше времени, чем обычно.|Повторить|Отмена|Нет сети. Продолжим, когда вы вернётесь.|{} из {}|Осталось {}|Думаю|Ваше место в очереди|Потяните, чтобы обновить|Отпустите, чтобы обновить|Не закрывайте эту страницу."),
    ("hi", "लोड हो रहा है|हो गया|असफल|रुका हुआ|प्रतीक्षा में|अभी भी काम जारी है…|इसमें सामान्य से अधिक समय लग रहा है।|फिर से कोशिश करें|रद्द करें|आप ऑफ़लाइन हैं। वापस आते ही हम जारी रखेंगे।|{} / {}|{} बाकी|सोच रहा है|कतार में आपका स्थान|ताज़ा करने के लिए खींचें|ताज़ा करने के लिए छोड़ें|कृपया यह पेज खुला रखें।"),
    ("ar", "جارٍ التحميل|تم|فشل|متوقف مؤقتًا|في الانتظار|ما زال العمل جاريًا…|يستغرق هذا وقتًا أطول من المعتاد.|حاول مرة أخرى|إلغاء|أنت غير متصل. سنتابع فور عودتك.|{} من {}|بقي {}|يفكر|مكانك في الصف|اسحب للتحديث|اترك للتحديث|يرجى إبقاء هذه الصفحة مفتوحة."),
    ("ja", "読み込み中|完了|失敗|一時停止中|待機中|まだ処理しています…|いつもより時間がかかっています。|もう一度試す|キャンセル|オフラインです。接続が戻り次第続けます。|{} / {}|残り {}|考え中|順番待ちの位置|引いて更新|離して更新|このページを開いたままにしてください。"),
    ("zh", "正在加载|完成|失败|已暂停|等待中|仍在处理…|这次比平时要久一些。|重试|取消|你已离线，恢复后会继续。|{} / {}|还剩 {}|思考中|你的排队位置|下拉刷新|松开刷新|请不要关闭此页面。"),
    ("ko", "불러오는 중|완료|실패|일시정지됨|대기 중|아직 작업 중입니다…|평소보다 오래 걸리고 있습니다.|다시 시도|취소|오프라인입니다. 연결되면 계속합니다.|{} / {}|{} 남음|생각 중|대기 순서|당겨서 새로고침|놓아서 새로고침|이 페이지를 열어 두세요."),
];

pub fn say(lang: Option<&str>, what: Say) -> &'static str {
    let code = tongue(lang).code.split('-').next().unwrap_or("en");
    let row = SAID.iter().find(|(name, _)| *name == code).map_or(SAID[0].1, |(_, row)| row);
    row.split('|').nth(what as usize).unwrap_or_default()
}
