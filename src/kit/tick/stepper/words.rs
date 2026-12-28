use super::item::StepState;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StepWord {
    Progress,
    Count,
    Done,
    Now,
    Later,
    Wrong,
    Careful,
    Skipped,
    Busy,
    Back,
    Next,
    Skip,
    Finish,
    Again,
    Optional,
    All,
    First,
    Left,
    Then,
    Closed,
}

const TONGUES: [(&str, &str); 15] = [
    ("en", "Progress|Step {n} of {m}|done|current|upcoming|needs attention|please check|skipped|in progress|Back|Next|Skip|Finish|Start over|Optional|All done|Finish this step first|About {n} min left|Next: {t}|This step is closed"),
    ("es", "Progreso|Paso {n} de {m}|hecho|actual|pendiente|requiere atención|revisar|omitido|en curso|Atrás|Siguiente|Omitir|Terminar|Empezar de nuevo|Opcional|Todo listo|Termina primero este paso|Quedan unos {n} min|Siguiente: {t}|Este paso está cerrado"),
    ("fr", "Progression|Étape {n} sur {m}|terminée|en cours|à venir|à corriger|à vérifier|ignorée|en traitement|Retour|Suivant|Passer|Terminer|Recommencer|Facultatif|Tout est prêt|Terminez d'abord cette étape|Encore {n} min environ|Ensuite : {t}|Cette étape est fermée"),
    ("de", "Fortschritt|Schritt {n} von {m}|erledigt|aktuell|ausstehend|braucht Aufmerksamkeit|bitte prüfen|übersprungen|in Arbeit|Zurück|Weiter|Überspringen|Fertigstellen|Neu beginnen|Optional|Alles erledigt|Schließe zuerst diesen Schritt ab|Noch etwa {n} Min.|Als Nächstes: {t}|Dieser Schritt ist gesperrt"),
    ("it", "Avanzamento|Passo {n} di {m}|fatto|attuale|in arrivo|da correggere|da controllare|saltato|in corso|Indietro|Avanti|Salta|Fine|Ricomincia|Facoltativo|Tutto fatto|Completa prima questo passo|Circa {n} min rimanenti|Poi: {t}|Questo passo è chiuso"),
    ("pt", "Progresso|Etapa {n} de {m}|concluída|atual|a seguir|requer atenção|verificar|ignorada|em andamento|Voltar|Avançar|Pular|Concluir|Recomeçar|Opcional|Tudo pronto|Conclua esta etapa primeiro|Faltam cerca de {n} min|A seguir: {t}|Esta etapa está fechada"),
    ("nl", "Voortgang|Stap {n} van {m}|klaar|huidig|komt nog|heeft aandacht nodig|even nakijken|overgeslagen|bezig|Terug|Volgende|Overslaan|Afronden|Opnieuw beginnen|Optioneel|Alles klaar|Rond eerst deze stap af|Nog ongeveer {n} min|Hierna: {t}|Deze stap is gesloten"),
    ("pl", "Postęp|Krok {n} z {m}|gotowe|bieżący|przed nami|wymaga uwagi|do sprawdzenia|pominięty|w toku|Wstecz|Dalej|Pomiń|Zakończ|Zacznij od nowa|Opcjonalnie|Wszystko gotowe|Najpierw dokończ ten krok|Zostało około {n} min|Następnie: {t}|Ten krok jest zamknięty"),
    ("tr", "İlerleme|Adım {n} / {m}|tamamlandı|şu anki|sırada|ilgi gerekiyor|kontrol edin|atlandı|sürüyor|Geri|İleri|Atla|Bitir|Baştan başla|İsteğe bağlı|Hepsi tamam|Önce bu adımı bitirin|Yaklaşık {n} dk kaldı|Sırada: {t}|Bu adım kapalı"),
    ("ru", "Прогресс|Шаг {n} из {m}|готово|текущий|впереди|требует внимания|проверьте|пропущено|выполняется|Назад|Далее|Пропустить|Завершить|Начать заново|Необязательно|Всё готово|Сначала завершите этот шаг|Осталось около {n} мин|Далее: {t}|Этот шаг закрыт"),
    ("hi", "प्रगति|चरण {n} / {m}|पूरा|मौजूदा|आगे|ध्यान चाहिए|जाँच लें|छोड़ा गया|जारी है|वापस|आगे बढ़ें|छोड़ें|पूरा करें|फिर से शुरू करें|वैकल्पिक|सब पूरा|पहले यह चरण पूरा करें|लगभग {n} मिनट बाकी|इसके बाद: {t}|यह चरण बंद है"),
    ("ar", "التقدم|الخطوة {n} من {m}|تمت|الحالية|قادمة|تحتاج إلى انتباه|يرجى التحقق|تم تخطيها|قيد التنفيذ|رجوع|التالي|تخطٍ|إنهاء|البدء من جديد|اختياري|اكتمل كل شيء|أكمل هذه الخطوة أولاً|بقي نحو {n} دقيقة|التالي: {t}|هذه الخطوة مغلقة"),
    ("ja", "進み具合|ステップ {n} / {m}|完了|現在|これから|確認が必要|要チェック|スキップ済み|処理中|戻る|次へ|スキップ|完了する|最初からやり直す|任意|すべて完了|先にこのステップを完了してください|残り約 {n} 分|次: {t}|このステップは利用できません"),
    ("zh", "进度|第 {n} 步，共 {m} 步|已完成|当前|未开始|需要处理|请检查|已跳过|进行中|上一步|下一步|跳过|完成|重新开始|可选|全部完成|请先完成这一步|大约还需 {n} 分钟|接下来：{t}|此步骤已关闭"),
    ("ko", "진행 상황|{m}단계 중 {n}단계|완료|현재|예정|확인 필요|검토 필요|건너뜀|진행 중|뒤로|다음|건너뛰기|완료하기|처음부터 다시|선택 사항|모두 완료|이 단계를 먼저 완료하세요|약 {n}분 남음|다음: {t}|닫힌 단계입니다"),
];

pub fn word(lang: Option<&str>, which: StepWord) -> &'static str {
    let code = lang.unwrap_or("en").trim().to_lowercase();
    let short = code.split(['-', '_']).next().unwrap_or_default();
    let (_, all) = TONGUES.iter().find(|(known, _)| *known == short).unwrap_or(&TONGUES[0]);
    all.split('|').nth(which as usize).unwrap_or_default()
}

pub fn spoken(state: StepState) -> StepWord {
    match state {
        StepState::Next => StepWord::Later,
        StepState::Done => StepWord::Done,
        StepState::Now => StepWord::Now,
        StepState::Wrong => StepWord::Wrong,
        StepState::Careful => StepWord::Careful,
        StepState::Skipped => StepWord::Skipped,
        StepState::Busy => StepWord::Busy,
    }
}
