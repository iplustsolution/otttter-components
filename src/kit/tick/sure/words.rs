use std::rc::Rc;

use crate::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Yes,
    No,
    Close,
    Sure,
    Type,
    Differs,
    ByHand,
    Hold,
    Holding,
    Slide,
    ToTheEnd,
    Twice,
    Again,
    Busy,
    Done,
    Retry,
    Undo,
    Needs,
    Approved,
    Request,
    Asked,
    Lost,
    Kept,
    Effects,
    More,
    Password,
    Code,
    Ticks,
    Fill,
    Wait,
    Ends,
    Risk,
    Low,
    Middle,
    High,
    Total,
    Before,
    After,
    NoEnter,
    YesShort,
    NoShort,
    Digits,
}

pub const NAMES: [&str; 42] = [
    "yes", "no", "close", "sure", "type", "differs", "by_hand", "hold", "holding", "slide", "to_the_end", "twice", "again", "busy", "done", "retry", "undo", "needs", "approved", "request", "asked", "lost", "kept", "effects",
    "more", "password", "code", "ticks", "fill", "wait", "ends", "risk", "low", "middle", "high", "total", "before", "after", "no_enter", "yes_short", "no_short", "digits",
];

pub const TONGUES: [(&str, &str); 14] = [
    ("en", "Confirm|Cancel|Close|Are you sure?|Type {word} to go on|That does not match yet|Please type it by hand|Hold to confirm|Keep holding|Slide to confirm|Slide it to the end|Press again to confirm|Do not ask again|Working…|Done|Try again|Undo|Needs approval by {name}|Approved by {name}|Ask {name}|Waiting for {name}|Will be gone|Stays|What happens|and {n} more|Your password|Code from your app|Tick every box first|Fill this in first|Ready in {n} s|Closes in {n} s|Risk|Low|Medium|High|Total|Before|After|Press Space or click. Enter is off here.|Yes|No|Digits only"),
    ("es", "Confirmar|Cancelar|Cerrar|¿Seguro?|Escribe {word} para seguir|Todavía no coincide|Escríbelo a mano|Mantén pulsado|Sigue pulsando|Desliza para confirmar|Desliza hasta el final|Pulsa otra vez para confirmar|No volver a preguntar|Trabajando…|Listo|Reintentar|Deshacer|Necesita el visto bueno de {name}|Aprobado por {name}|Pedir a {name}|Esperando a {name}|Se perderá|Se queda|Qué pasará|y {n} más|Tu contraseña|Código de tu app|Marca primero todas las casillas|Rellena esto primero|Listo en {n} s|Se cierra en {n} s|Riesgo|Bajo|Medio|Alto|Total|Antes|Después|Pulsa Espacio o haz clic. Intro no sirve aquí.|Sí|No|Solo números"),
    ("fr", "Confirmer|Annuler|Fermer|Vous êtes sûr ?|Tapez {word} pour continuer|Ce n’est pas encore exact|Tapez-le à la main|Maintenir pour confirmer|Maintenez encore|Glisser pour confirmer|Glissez jusqu’au bout|Appuyez encore pour confirmer|Ne plus demander|En cours…|Terminé|Réessayer|Annuler|Accord de {name} requis|Approuvé par {name}|Demander à {name}|En attente de {name}|Sera perdu|Est conservé|Ce qui va se passer|et {n} de plus|Votre mot de passe|Code de votre appli|Cochez d’abord toutes les cases|À remplir d’abord|Prêt dans {n} s|Se ferme dans {n} s|Risque|Faible|Moyen|Élevé|Total|Avant|Après|Appuyez sur Espace ou cliquez. Entrée est désactivée ici.|Oui|Non|Chiffres uniquement"),
    ("de", "Bestätigen|Abbrechen|Schließen|Sicher?|{word} eintippen, um fortzufahren|Das stimmt noch nicht|Bitte von Hand eintippen|Zum Bestätigen halten|Weiter halten|Zum Bestätigen schieben|Bis zum Ende schieben|Zum Bestätigen noch einmal drücken|Nicht mehr fragen|Läuft…|Fertig|Erneut versuchen|Rückgängig|Braucht die Freigabe von {name}|Freigegeben von {name}|{name} fragen|Warten auf {name}|Geht verloren|Bleibt|Was passiert|und {n} weitere|Dein Passwort|Code aus deiner App|Erst alle Kästchen ankreuzen|Bitte zuerst ausfüllen|Bereit in {n} s|Schließt in {n} s|Risiko|Niedrig|Mittel|Hoch|Gesamt|Vorher|Nachher|Leertaste oder Klick. Enter ist hier aus.|Ja|Nein|Nur Ziffern"),
    ("it", "Conferma|Annulla|Chiudi|Sicuro?|Scrivi {word} per continuare|Non corrisponde ancora|Scrivilo a mano|Tieni premuto|Continua a premere|Scorri per confermare|Scorri fino in fondo|Premi di nuovo per confermare|Non chiedere più|In corso…|Fatto|Riprova|Annulla|Serve l’ok di {name}|Approvato da {name}|Chiedi a {name}|In attesa di {name}|Andrà perso|Resta|Cosa succede|e altri {n}|La tua password|Codice dalla tua app|Prima spunta tutte le caselle|Compila prima questo|Pronto tra {n} s|Si chiude tra {n} s|Rischio|Basso|Medio|Alto|Totale|Prima|Dopo|Premi Spazio o fai clic. Qui Invio è spento.|Sì|No|Solo cifre"),
    ("pt", "Confirmar|Cancelar|Fechar|Tem certeza?|Digite {word} para continuar|Ainda não confere|Digite à mão|Segure para confirmar|Continue segurando|Deslize para confirmar|Deslize até o fim|Pressione de novo para confirmar|Não perguntar de novo|Trabalhando…|Pronto|Tentar de novo|Desfazer|Precisa da aprovação de {name}|Aprovado por {name}|Pedir a {name}|Aguardando {name}|Será perdido|Fica|O que acontece|e mais {n}|Sua senha|Código do seu app|Marque todas as caixas primeiro|Preencha isto primeiro|Pronto em {n} s|Fecha em {n} s|Risco|Baixo|Médio|Alto|Total|Antes|Depois|Pressione Espaço ou clique. Enter não vale aqui.|Sim|Não|Só números"),
    ("nl", "Bevestigen|Annuleren|Sluiten|Zeker weten?|Typ {word} om door te gaan|Dat klopt nog niet|Typ het met de hand|Ingedrukt houden|Blijf vasthouden|Schuif om te bevestigen|Schuif tot het einde|Druk nog eens om te bevestigen|Niet meer vragen|Bezig…|Klaar|Opnieuw|Ongedaan maken|Heeft akkoord van {name} nodig|Akkoord van {name}|Vraag {name}|Wachten op {name}|Gaat verloren|Blijft|Wat er gebeurt|en nog {n}|Je wachtwoord|Code uit je app|Vink eerst alles aan|Vul dit eerst in|Klaar over {n} s|Sluit over {n} s|Risico|Laag|Middel|Hoog|Totaal|Eerst|Daarna|Druk op spatie of klik. Enter doet hier niets.|Ja|Nee|Alleen cijfers"),
    ("tr", "Onayla|Vazgeç|Kapat|Emin misiniz?|Devam için {word} yazın|Henüz eşleşmiyor|Lütfen elle yazın|Onaylamak için basılı tutun|Basılı tutmaya devam edin|Onaylamak için kaydırın|Sonuna kadar kaydırın|Onaylamak için tekrar basın|Bir daha sorma|Çalışıyor…|Tamam|Tekrar dene|Geri al|{name} onayı gerekiyor|{name} onayladı|{name} kişisine sor|{name} bekleniyor|Silinecek|Kalacak|Ne olacak|ve {n} tane daha|Parolanız|Uygulamanızdaki kod|Önce tüm kutuları işaretleyin|Önce burayı doldurun|{n} sn sonra hazır|{n} sn sonra kapanır|Risk|Düşük|Orta|Yüksek|Toplam|Önce|Sonra|Boşluk tuşuna basın ya da tıklayın. Enter burada kapalı.|Evet|Hayır|Yalnızca rakam"),
    ("ru", "Подтвердить|Отмена|Закрыть|Вы уверены?|Введите {word}, чтобы продолжить|Пока не совпадает|Введите вручную|Удерживайте для подтверждения|Держите дальше|Сдвиньте для подтверждения|Сдвиньте до конца|Нажмите ещё раз для подтверждения|Больше не спрашивать|Выполняется…|Готово|Повторить|Вернуть|Нужно согласие: {name}|Одобрено: {name}|Спросить: {name}|Ждём ответа: {name}|Будет потеряно|Останется|Что произойдёт|и ещё {n}|Ваш пароль|Код из приложения|Сначала отметьте все пункты|Сначала заполните это|Готово через {n} с|Закроется через {n} с|Риск|Низкий|Средний|Высокий|Итого|Было|Станет|Нажмите пробел или кнопку мыши. Enter здесь отключён.|Да|Нет|Только цифры"),
    ("hi", "पुष्टि करें|रद्द करें|बंद करें|क्या आप पक्के हैं?|आगे बढ़ने के लिए {word} लिखें|अभी मेल नहीं खाता|कृपया हाथ से लिखें|पुष्टि के लिए दबाए रखें|दबाए रखें|पुष्टि के लिए खिसकाएँ|अंत तक खिसकाएँ|पुष्टि के लिए फिर दबाएँ|फिर न पूछें|काम जारी है…|हो गया|फिर कोशिश करें|वापस लें|{name} की मंज़ूरी चाहिए|{name} ने मंज़ूरी दी|{name} से पूछें|{name} का इंतज़ार|मिट जाएगा|बना रहेगा|क्या होगा|और {n}|आपका पासवर्ड|आपके ऐप का कोड|पहले सभी खाने चुनें|पहले यह भरें|{n} से. में तैयार|{n} से. में बंद होगा|जोखिम|कम|मध्यम|ज़्यादा|कुल|पहले|बाद में|स्पेस दबाएँ या क्लिक करें. यहाँ Enter बंद है.|हाँ|नहीं|केवल अंक"),
    ("ar", "تأكيد|إلغاء|إغلاق|هل أنت متأكد؟|اكتب {word} للمتابعة|غير مطابق بعد|اكتبه بيدك من فضلك|اضغط مطولاً للتأكيد|واصل الضغط|اسحب للتأكيد|اسحب حتى النهاية|اضغط مرة أخرى للتأكيد|لا تسأل مجدداً|جارٍ العمل…|تم|حاول مجدداً|تراجع|يحتاج موافقة {name}|وافق {name}|اسأل {name}|بانتظار {name}|سيُفقد|يبقى|ماذا سيحدث|و{n} أخرى|كلمة مرورك|الرمز من تطبيقك|ضع علامة على كل المربعات أولاً|املأ هذا أولاً|جاهز خلال {n} ث|يُغلق خلال {n} ث|الخطر|منخفض|متوسط|مرتفع|المجموع|قبل|بعد|اضغط المسافة أو انقر. زر الإدخال معطل هنا.|نعم|لا|أرقام فقط"),
    ("ja", "確認|キャンセル|閉じる|よろしいですか?|続けるには {word} と入力|まだ一致していません|手で入力してください|長押しで確認|そのまま押し続けてください|スライドで確認|最後までスライドしてください|もう一度押すと確定します|次回から表示しない|処理中…|完了|もう一度試す|元に戻す|{name} さんの承認が必要です|{name} さんが承認しました|{name} さんに依頼|{name} さんを待っています|失われるもの|残るもの|起きること|他 {n} 件|パスワード|アプリのコード|先にすべてにチェックを入れてください|先に入力してください|あと {n} 秒|{n} 秒後に閉じます|リスク|低|中|高|合計|変更前|変更後|スペースキーかクリックで確定します。Enter は使えません。|はい|いいえ|数字だけです"),
    ("zh", "确认|取消|关闭|确定吗？|输入 {word} 以继续|还不匹配|请手动输入|按住以确认|继续按住|滑动以确认|请滑到最右端|再按一次以确认|不再询问|处理中…|完成|重试|撤销|需要 {name} 批准|{name} 已批准|请求 {name}|正在等待 {name}|将会丢失|会保留|会发生什么|还有 {n} 个|你的密码|应用中的验证码|请先勾选所有选项|请先填写这里|{n} 秒后可用|{n} 秒后关闭|风险|低|中|高|合计|之前|之后|请按空格键或点击，此处回车键无效。|是|否|只能输入数字"),
    ("ko", "확인|취소|닫기|정말 진행할까요?|계속하려면 {word} 입력|아직 일치하지 않습니다|직접 입력해 주세요|길게 눌러 확인|계속 누르세요|밀어서 확인|끝까지 밀어 주세요|한 번 더 누르면 확정됩니다|다시 묻지 않기|처리 중…|완료|다시 시도|실행 취소|{name} 님의 승인이 필요합니다|{name} 님이 승인했습니다|{name} 님에게 요청|{name} 님을 기다리는 중|사라지는 것|남는 것|일어나는 일|외 {n}개|비밀번호|앱의 코드|먼저 모두 선택하세요|먼저 입력하세요|{n}초 후 가능|{n}초 후 닫힘|위험도|낮음|보통|높음|합계|이전|이후|스페이스 키나 클릭으로 확정하세요. 여기서는 Enter가 꺼져 있습니다.|예|아니요|숫자만 입력하세요"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Info,
    Ask,
    Warn,
    Danger,
    Critical,
}

pub const LEVELS: [(&str, Level); 5] = [("info", Level::Info), ("ask", Level::Ask), ("warn", Level::Warn), ("danger", Level::Danger), ("critical", Level::Critical)];

impl Level {
    pub fn name(self) -> &'static str {
        LEVELS.iter().find(|(_, level)| *level == self).map_or("ask", |(name, _)| name)
    }

    pub fn named(name: &str) -> Option<Level> {
        let name = name.trim().to_lowercase();
        let name = match name.as_str() {
            "warning" => "warn",
            "error" => "danger",
            "question" => "ask",
            other => other,
        };
        LEVELS.iter().find(|(known, _)| *known == name).map(|(_, level)| *level)
    }

    pub fn of(color: Color) -> Level {
        match color {
            Color::Danger | Color::Red | Color::Rose => Level::Danger,
            Color::Warning | Color::Amber | Color::Yellow => Level::Warn,
            Color::Info | Color::Sky | Color::Blue => Level::Info,
            _ => Level::Ask,
        }
    }

    pub fn color(self) -> Color {
        match self {
            Level::Info => Color::Info,
            Level::Ask => Color::Primary,
            Level::Warn => Color::Warning,
            Level::Danger | Level::Critical => Color::Danger,
        }
    }

    pub fn grave(self) -> bool {
        matches!(self, Level::Danger | Level::Critical)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kind {
    pub name: &'static str,
    pub level: Level,
    at: usize,
}

pub const KINDS: [(&str, Level); 17] = [
    ("delete", Level::Danger),
    ("delete many", Level::Danger),
    ("leave", Level::Warn),
    ("sign out", Level::Ask),
    ("sign out everywhere", Level::Warn),
    ("remove member", Level::Danger),
    ("transfer", Level::Danger),
    ("revoke", Level::Danger),
    ("reset", Level::Danger),
    ("publish", Level::Ask),
    ("send", Level::Ask),
    ("pay", Level::Ask),
    ("cancel plan", Level::Warn),
    ("overwrite", Level::Warn),
    ("discard", Level::Warn),
    ("restart", Level::Warn),
    ("permission", Level::Info),
];

impl Kind {
    pub fn named(name: &str) -> Option<Kind> {
        let name = name.trim().to_lowercase().replace(['_', '-'], " ");
        let name = match name.as_str() {
            "remove" => "remove member",
            "unsaved" => "leave",
            "revoke key" => "revoke",
            "transfer owner" => "transfer",
            "allow" => "permission",
            other => other,
        };
        KINDS.iter().enumerate().find(|(_, (known, _))| *known == name).map(|(at, (name, level))| Kind { name, level: *level, at })
    }
}

const SAYINGS: [(&str, [&str; 17]); 14] = [
    ("en", [
        "Delete this?|Delete {name}?|It is gone for good. There is no way back.|Delete|",
        "Delete {n} items?||They are gone for good. There is no way back.|Delete {n}|",
        "Leave without saving?||Your last changes are not saved yet.|Leave|Stay",
        "Sign out?||You can sign in again at any time.|Sign out|",
        "Sign out everywhere?||Every other phone and computer has to sign in again.|Sign out everywhere|",
        "Remove this member?|Remove {name}?|They lose access right away.|Remove|",
        "Give away ownership?|Make {name} the owner?|Only the new owner can give it back.|Transfer|",
        "Revoke this key?|Revoke {name}?|Everything that still uses it stops working at once.|Revoke|",
        "Reset everything?|Reset {name}?|All settings go back to how they were on the first day.|Reset|",
        "Publish now?|Publish {name}?|Everyone can see it from this moment.|Publish|Not yet",
        "Send to {n} people?||A message that is out cannot be called back.|Send to {n}|Not yet",
        "Pay now?|Pay {name}?|Your card is charged right away.|Pay|",
        "End your plan?|End {name}?|It keeps working until the paid time is over.|End plan|Keep plan",
        "Replace the old version?|Replace {name}?|The version that is there now is overwritten.|Replace|",
        "Throw away your changes?||Everything since your last save is lost.|Discard|Keep editing",
        "Restart now?|Restart {name}?|It is out of reach for a short moment.|Restart|Later",
        "Allow access?|Allow {name}?|You can take this back in the settings at any time.|Allow|Do not allow",
    ]),
    ("es", [
        "¿Eliminar esto?|¿Eliminar {name}?|Se borra para siempre. No hay vuelta atrás.|Eliminar|",
        "¿Eliminar {n} elementos?||Se borran para siempre. No hay vuelta atrás.|Eliminar {n}|",
        "¿Salir sin guardar?||Tus últimos cambios aún no están guardados.|Salir|Quedarme",
        "¿Cerrar sesión?||Puedes volver a entrar cuando quieras.|Cerrar sesión|",
        "¿Cerrar sesión en todas partes?||Los demás teléfonos y ordenadores tendrán que entrar de nuevo.|Cerrar en todas partes|",
        "¿Quitar a esta persona?|¿Quitar a {name}?|Pierde el acceso de inmediato.|Quitar|",
        "¿Ceder la propiedad?|¿Hacer propietario a {name}?|Solo el nuevo propietario puede devolverla.|Ceder|",
        "¿Revocar esta clave?|¿Revocar {name}?|Todo lo que aún la usa deja de funcionar al instante.|Revocar|",
        "¿Restablecer todo?|¿Restablecer {name}?|Todos los ajustes vuelven al primer día.|Restablecer|",
        "¿Publicar ahora?|¿Publicar {name}?|Todo el mundo lo verá desde este momento.|Publicar|Todavía no",
        "¿Enviar a {n} personas?||Un mensaje enviado no se puede recuperar.|Enviar a {n}|Todavía no",
        "¿Pagar ahora?|¿Pagar {name}?|Se cobra en tu tarjeta de inmediato.|Pagar|",
        "¿Terminar tu plan?|¿Terminar {name}?|Sigue funcionando hasta que acabe el tiempo pagado.|Terminar plan|Conservar plan",
        "¿Reemplazar la versión anterior?|¿Reemplazar {name}?|La versión actual se sobrescribe.|Reemplazar|",
        "¿Descartar los cambios?||Se pierde todo desde la última vez que guardaste.|Descartar|Seguir editando",
        "¿Reiniciar ahora?|¿Reiniciar {name}?|No estará disponible un momento.|Reiniciar|Más tarde",
        "¿Permitir el acceso?|¿Permitir {name}?|Puedes retirarlo en los ajustes cuando quieras.|Permitir|No permitir",
    ]),
    ("fr", [
        "Supprimer ceci ?|Supprimer {name} ?|C’est définitif. Aucun retour possible.|Supprimer|",
        "Supprimer {n} éléments ?||C’est définitif. Aucun retour possible.|Supprimer {n}|",
        "Quitter sans enregistrer ?||Vos dernières modifications ne sont pas enregistrées.|Quitter|Rester",
        "Se déconnecter ?||Vous pourrez vous reconnecter à tout moment.|Se déconnecter|",
        "Se déconnecter partout ?||Les autres téléphones et ordinateurs devront se reconnecter.|Déconnecter partout|",
        "Retirer cette personne ?|Retirer {name} ?|L’accès est perdu immédiatement.|Retirer|",
        "Céder la propriété ?|Rendre {name} propriétaire ?|Seul le nouveau propriétaire pourra la rendre.|Transférer|",
        "Révoquer cette clé ?|Révoquer {name} ?|Tout ce qui l’utilise encore s’arrête aussitôt.|Révoquer|",
        "Tout réinitialiser ?|Réinitialiser {name} ?|Tous les réglages reviennent au premier jour.|Réinitialiser|",
        "Publier maintenant ?|Publier {name} ?|Tout le monde le verra dès maintenant.|Publier|Pas encore",
        "Envoyer à {n} personnes ?||Un message parti ne peut pas être rappelé.|Envoyer à {n}|Pas encore",
        "Payer maintenant ?|Payer {name} ?|Votre carte est débitée tout de suite.|Payer|",
        "Arrêter votre offre ?|Arrêter {name} ?|Elle marche jusqu’à la fin de la période payée.|Arrêter l’offre|Garder l’offre",
        "Remplacer l’ancienne version ?|Remplacer {name} ?|La version actuelle est écrasée.|Remplacer|",
        "Abandonner vos modifications ?||Tout ce qui suit le dernier enregistrement est perdu.|Abandonner|Continuer",
        "Redémarrer maintenant ?|Redémarrer {name} ?|Le service sera coupé un court instant.|Redémarrer|Plus tard",
        "Autoriser l’accès ?|Autoriser {name} ?|Vous pouvez le retirer dans les réglages à tout moment.|Autoriser|Refuser",
    ]),
    ("de", [
        "Das löschen?|{name} löschen?|Es ist endgültig weg. Es gibt kein Zurück.|Löschen|",
        "{n} Einträge löschen?||Sie sind endgültig weg. Es gibt kein Zurück.|{n} löschen|",
        "Ohne Speichern gehen?||Deine letzten Änderungen sind noch nicht gespeichert.|Gehen|Bleiben",
        "Abmelden?||Du kannst dich jederzeit wieder anmelden.|Abmelden|",
        "Überall abmelden?||Alle anderen Handys und Computer müssen sich neu anmelden.|Überall abmelden|",
        "Dieses Mitglied entfernen?|{name} entfernen?|Der Zugang ist sofort weg.|Entfernen|",
        "Eigentum abgeben?|{name} zum Eigentümer machen?|Nur der neue Eigentümer kann es zurückgeben.|Übertragen|",
        "Diesen Schlüssel sperren?|{name} sperren?|Alles, was ihn noch nutzt, steht sofort still.|Sperren|",
        "Alles zurücksetzen?|{name} zurücksetzen?|Alle Einstellungen sind wieder wie am ersten Tag.|Zurücksetzen|",
        "Jetzt veröffentlichen?|{name} veröffentlichen?|Ab diesem Moment kann es jeder sehen.|Veröffentlichen|Noch nicht",
        "An {n} Personen senden?||Was gesendet ist, lässt sich nicht zurückholen.|An {n} senden|Noch nicht",
        "Jetzt bezahlen?|{name} bezahlen?|Deine Karte wird sofort belastet.|Bezahlen|",
        "Tarif beenden?|{name} beenden?|Er läuft bis zum Ende der bezahlten Zeit.|Tarif beenden|Tarif behalten",
        "Alte Version ersetzen?|{name} ersetzen?|Die jetzige Version wird überschrieben.|Ersetzen|",
        "Änderungen verwerfen?||Alles seit dem letzten Speichern geht verloren.|Verwerfen|Weiter bearbeiten",
        "Jetzt neu starten?|{name} neu starten?|Für einen kurzen Moment nicht erreichbar.|Neu starten|Später",
        "Zugriff erlauben?|{name} erlauben?|Du kannst es in den Einstellungen jederzeit zurücknehmen.|Erlauben|Nicht erlauben",
    ]),
    ("it", [
        "Eliminare?|Eliminare {name}?|Sparisce per sempre. Non si torna indietro.|Elimina|",
        "Eliminare {n} elementi?||Spariscono per sempre. Non si torna indietro.|Elimina {n}|",
        "Uscire senza salvare?||Le ultime modifiche non sono ancora salvate.|Esci|Resta",
        "Uscire dall’account?||Puoi accedere di nuovo quando vuoi.|Esci|",
        "Uscire ovunque?||Tutti gli altri telefoni e computer dovranno accedere di nuovo.|Esci ovunque|",
        "Rimuovere questa persona?|Rimuovere {name}?|Perde subito l’accesso.|Rimuovi|",
        "Cedere la proprietà?|Rendere {name} proprietario?|Solo il nuovo proprietario può restituirla.|Trasferisci|",
        "Revocare questa chiave?|Revocare {name}?|Tutto ciò che la usa ancora si ferma subito.|Revoca|",
        "Ripristinare tutto?|Ripristinare {name}?|Tutte le impostazioni tornano al primo giorno.|Ripristina|",
        "Pubblicare ora?|Pubblicare {name}?|Da questo momento lo vedono tutti.|Pubblica|Non ancora",
        "Inviare a {n} persone?||Un messaggio partito non si può richiamare.|Invia a {n}|Non ancora",
        "Pagare ora?|Pagare {name}?|La carta viene addebitata subito.|Paga|",
        "Chiudere il piano?|Chiudere {name}?|Funziona fino alla fine del periodo pagato.|Chiudi piano|Tieni il piano",
        "Sostituire la versione precedente?|Sostituire {name}?|La versione attuale viene sovrascritta.|Sostituisci|",
        "Scartare le modifiche?||Si perde tutto dall’ultimo salvataggio.|Scarta|Continua a modificare",
        "Riavviare ora?|Riavviare {name}?|Non sarà raggiungibile per un attimo.|Riavvia|Più tardi",
        "Consentire l’accesso?|Consentire {name}?|Puoi revocarlo nelle impostazioni quando vuoi.|Consenti|Non consentire",
    ]),
    ("pt", [
        "Excluir isto?|Excluir {name}?|Some para sempre. Não dá para voltar.|Excluir|",
        "Excluir {n} itens?||Somem para sempre. Não dá para voltar.|Excluir {n}|",
        "Sair sem salvar?||Suas últimas mudanças ainda não foram salvas.|Sair|Ficar",
        "Sair da conta?||Você pode entrar de novo quando quiser.|Sair|",
        "Sair de todos os aparelhos?||Os outros celulares e computadores terão de entrar de novo.|Sair de todos|",
        "Remover esta pessoa?|Remover {name}?|Ela perde o acesso na hora.|Remover|",
        "Passar a propriedade?|Tornar {name} dono?|Só o novo dono pode devolver.|Transferir|",
        "Revogar esta chave?|Revogar {name}?|Tudo o que ainda a usa para na hora.|Revogar|",
        "Redefinir tudo?|Redefinir {name}?|Todas as opções voltam ao primeiro dia.|Redefinir|",
        "Publicar agora?|Publicar {name}?|Todos podem ver a partir deste momento.|Publicar|Ainda não",
        "Enviar para {n} pessoas?||Uma mensagem enviada não volta.|Enviar para {n}|Ainda não",
        "Pagar agora?|Pagar {name}?|Seu cartão é cobrado na hora.|Pagar|",
        "Encerrar seu plano?|Encerrar {name}?|Ele funciona até o fim do período pago.|Encerrar plano|Manter plano",
        "Substituir a versão antiga?|Substituir {name}?|A versão atual é sobrescrita.|Substituir|",
        "Descartar suas mudanças?||Perde-se tudo desde a última vez que salvou.|Descartar|Continuar editando",
        "Reiniciar agora?|Reiniciar {name}?|Fica fora do ar por um instante.|Reiniciar|Depois",
        "Permitir acesso?|Permitir {name}?|Você pode retirar isso nas configurações quando quiser.|Permitir|Não permitir",
    ]),
    ("nl", [
        "Dit verwijderen?|{name} verwijderen?|Het is voorgoed weg. Er is geen weg terug.|Verwijderen|",
        "{n} items verwijderen?||Ze zijn voorgoed weg. Er is geen weg terug.|{n} verwijderen|",
        "Weggaan zonder opslaan?||Je laatste wijzigingen zijn nog niet opgeslagen.|Weggaan|Blijven",
        "Uitloggen?||Je kunt altijd weer inloggen.|Uitloggen|",
        "Overal uitloggen?||Alle andere telefoons en computers moeten opnieuw inloggen.|Overal uitloggen|",
        "Dit lid verwijderen?|{name} verwijderen?|De toegang is meteen weg.|Verwijderen|",
        "Eigendom overdragen?|{name} eigenaar maken?|Alleen de nieuwe eigenaar kan het teruggeven.|Overdragen|",
        "Deze sleutel intrekken?|{name} intrekken?|Alles wat hem nog gebruikt, stopt meteen.|Intrekken|",
        "Alles terugzetten?|{name} terugzetten?|Alle instellingen worden weer als op de eerste dag.|Terugzetten|",
        "Nu publiceren?|{name} publiceren?|Vanaf dit moment kan iedereen het zien.|Publiceren|Nog niet",
        "Naar {n} mensen sturen?||Een verstuurd bericht haal je niet terug.|Naar {n} sturen|Nog niet",
        "Nu betalen?|{name} betalen?|Je kaart wordt meteen belast.|Betalen|",
        "Abonnement stoppen?|{name} stoppen?|Het werkt tot het einde van de betaalde tijd.|Stoppen|Houden",
        "Oude versie vervangen?|{name} vervangen?|De huidige versie wordt overschreven.|Vervangen|",
        "Wijzigingen weggooien?||Alles sinds je laatst opsloeg gaat verloren.|Weggooien|Verder bewerken",
        "Nu herstarten?|{name} herstarten?|Het is heel even niet bereikbaar.|Herstarten|Later",
        "Toegang geven?|{name} toestaan?|Je kunt dit altijd intrekken bij de instellingen.|Toestaan|Niet toestaan",
    ]),
    ("tr", [
        "Bu silinsin mi?|{name} silinsin mi?|Tamamen silinir. Geri dönüşü yok.|Sil|",
        "{n} öğe silinsin mi?||Tamamen silinir. Geri dönüşü yok.|{n} öğeyi sil|",
        "Kaydetmeden çıkılsın mı?||Son değişiklikleriniz henüz kaydedilmedi.|Çık|Kal",
        "Oturum kapatılsın mı?||İstediğiniz zaman yeniden giriş yapabilirsiniz.|Oturumu kapat|",
        "Her yerde oturum kapatılsın mı?||Diğer tüm telefon ve bilgisayarlar yeniden giriş yapmalı.|Her yerde kapat|",
        "Bu üye çıkarılsın mı?|{name} çıkarılsın mı?|Erişimi hemen sona erer.|Çıkar|",
        "Sahiplik devredilsin mi?|{name} sahip yapılsın mı?|Yalnızca yeni sahip geri verebilir.|Devret|",
        "Bu anahtar iptal edilsin mi?|{name} iptal edilsin mi?|Onu kullanan her şey hemen durur.|İptal et|Vazgeç",
        "Her şey sıfırlansın mı?|{name} sıfırlansın mı?|Tüm ayarlar ilk günkü hâline döner.|Sıfırla|",
        "Şimdi yayımlansın mı?|{name} yayımlansın mı?|Bu andan itibaren herkes görebilir.|Yayımla|Henüz değil",
        "{n} kişiye gönderilsin mi?||Giden mesaj geri alınamaz.|{n} kişiye gönder|Henüz değil",
        "Şimdi ödensin mi?|{name} ödensin mi?|Kartınızdan hemen çekilir.|Öde|",
        "Planınız sonlansın mı?|{name} sonlansın mı?|Ödenen süre bitene kadar çalışır.|Planı bitir|Planı koru",
        "Eski sürüm değiştirilsin mi?|{name} değiştirilsin mi?|Şu anki sürümün üzerine yazılır.|Değiştir|",
        "Değişiklikler atılsın mı?||Son kayıttan sonraki her şey kaybolur.|At|Düzenlemeye dön",
        "Şimdi yeniden başlatılsın mı?|{name} yeniden başlatılsın mı?|Kısa bir süre erişilemez.|Yeniden başlat|Sonra",
        "Erişime izin verilsin mi?|{name} için izin verilsin mi?|İstediğiniz zaman ayarlardan geri alabilirsiniz.|İzin ver|İzin verme",
    ]),
    ("ru", [
        "Удалить?|Удалить {name}?|Это навсегда. Вернуть будет нельзя.|Удалить|",
        "Удалить элементы: {n}?||Это навсегда. Вернуть будет нельзя.|Удалить {n}|",
        "Уйти без сохранения?||Последние изменения ещё не сохранены.|Уйти|Остаться",
        "Выйти?||Вы сможете войти снова в любое время.|Выйти|",
        "Выйти везде?||На всех других устройствах придётся войти заново.|Выйти везде|",
        "Удалить участника?|Удалить участника {name}?|Доступ пропадёт сразу.|Удалить|",
        "Передать права владельца?|Сделать владельцем: {name}?|Вернуть их сможет только новый владелец.|Передать|",
        "Отозвать ключ?|Отозвать {name}?|Всё, что ещё его использует, сразу остановится.|Отозвать|",
        "Сбросить всё?|Сбросить {name}?|Все настройки станут как в первый день.|Сбросить|",
        "Опубликовать сейчас?|Опубликовать {name}?|С этого момента это увидят все.|Опубликовать|Не сейчас",
        "Отправить? Получателей: {n}||Отправленное сообщение не вернуть.|Отправить|Не сейчас",
        "Оплатить сейчас?|Оплатить {name}?|Деньги спишутся с карты сразу.|Оплатить|",
        "Отключить тариф?|Отключить {name}?|Он работает до конца оплаченного срока.|Отключить|Оставить",
        "Заменить старую версию?|Заменить {name}?|Нынешняя версия будет перезаписана.|Заменить|",
        "Отбросить изменения?||Всё после последнего сохранения пропадёт.|Отбросить|Продолжить",
        "Перезапустить сейчас?|Перезапустить {name}?|Недолго не будет доступа.|Перезапустить|Позже",
        "Разрешить доступ?|Разрешить {name}?|Это можно отменить в настройках в любое время.|Разрешить|Не разрешать",
    ]),
    ("hi", [
        "इसे हटाएँ?|{name} हटाएँ?|यह हमेशा के लिए मिट जाएगा. वापस नहीं आ सकता.|हटाएँ|",
        "{n} चीज़ें हटाएँ?||ये हमेशा के लिए मिट जाएँगी. वापस नहीं आ सकतीं.|{n} हटाएँ|",
        "बिना सेव किए जाएँ?||आपके नए बदलाव अभी सेव नहीं हुए हैं.|जाएँ|रुकें",
        "साइन आउट करें?||आप कभी भी फिर साइन इन कर सकते हैं.|साइन आउट|",
        "हर जगह साइन आउट करें?||बाकी सभी फ़ोन और कंप्यूटर को फिर साइन इन करना होगा.|हर जगह साइन आउट|",
        "इस सदस्य को हटाएँ?|{name} को हटाएँ?|उनकी पहुँच तुरंत बंद हो जाएगी.|हटाएँ|",
        "मालिकाना हक दें?|{name} को मालिक बनाएँ?|केवल नया मालिक इसे लौटा सकता है.|सौंपें|",
        "यह की रद्द करें?|{name} रद्द करें?|इसे इस्तेमाल करने वाली हर चीज़ तुरंत रुक जाएगी.|की रद्द करें|रहने दें",
        "सब रीसेट करें?|{name} रीसेट करें?|सभी सेटिंग पहले दिन जैसी हो जाएँगी.|रीसेट करें|",
        "अभी प्रकाशित करें?|{name} प्रकाशित करें?|इसी पल से सब इसे देख सकेंगे.|प्रकाशित करें|अभी नहीं",
        "{n} लोगों को भेजें?||भेजा गया संदेश वापस नहीं लिया जा सकता.|{n} को भेजें|अभी नहीं",
        "अभी भुगतान करें?|{name} का भुगतान करें?|आपके कार्ड से तुरंत पैसे कटेंगे.|भुगतान करें|",
        "अपना प्लान बंद करें?|{name} बंद करें?|भुगतान किए समय तक यह चलता रहेगा.|प्लान बंद करें|प्लान रखें",
        "पुराना संस्करण बदलें?|{name} बदलें?|अभी वाला संस्करण मिट जाएगा.|बदलें|",
        "बदलाव छोड़ दें?||पिछली बार सेव करने के बाद का सब मिट जाएगा.|छोड़ दें|संपादन जारी रखें",
        "अभी रीस्टार्ट करें?|{name} रीस्टार्ट करें?|थोड़ी देर के लिए यह उपलब्ध नहीं होगा.|रीस्टार्ट करें|बाद में",
        "अनुमति दें?|{name} की अनुमति दें?|आप इसे सेटिंग में कभी भी वापस ले सकते हैं.|अनुमति दें|अनुमति न दें",
    ]),
    ("ar", [
        "حذف هذا؟|حذف {name}؟|سيختفي نهائياً ولا يمكن التراجع.|حذف|",
        "حذف {n} عناصر؟||ستختفي نهائياً ولا يمكن التراجع.|حذف {n}|",
        "المغادرة دون حفظ؟||آخر تغييراتك لم تُحفظ بعد.|مغادرة|بقاء",
        "تسجيل الخروج؟||يمكنك الدخول مجدداً في أي وقت.|تسجيل الخروج|",
        "تسجيل الخروج من كل مكان؟||ستحتاج بقية الأجهزة إلى الدخول من جديد.|خروج من كل مكان|",
        "إزالة هذا العضو؟|إزالة {name}؟|يفقد الوصول فوراً.|إزالة|",
        "نقل الملكية؟|جعل {name} المالك؟|وحده المالك الجديد يستطيع إعادتها.|نقل|",
        "إبطال هذا المفتاح؟|إبطال {name}؟|كل ما يستخدمه يتوقف فوراً.|إبطال|",
        "إعادة ضبط كل شيء؟|إعادة ضبط {name}؟|تعود كل الإعدادات كما كانت في اليوم الأول.|إعادة ضبط|",
        "النشر الآن؟|نشر {name}؟|سيراه الجميع من هذه اللحظة.|نشر|ليس بعد",
        "الإرسال إلى {n} أشخاص؟||الرسالة المرسلة لا يمكن استرجاعها.|إرسال إلى {n}|ليس بعد",
        "الدفع الآن؟|دفع {name}؟|يُخصم المبلغ من بطاقتك فوراً.|دفع|",
        "إنهاء خطتك؟|إنهاء {name}؟|تبقى تعمل حتى نهاية المدة المدفوعة.|إنهاء الخطة|الاحتفاظ بالخطة",
        "استبدال النسخة القديمة؟|استبدال {name}؟|ستُكتب فوق النسخة الحالية.|استبدال|",
        "تجاهل تغييراتك؟||سيُفقد كل شيء منذ آخر حفظ.|تجاهل|متابعة التحرير",
        "إعادة التشغيل الآن؟|إعادة تشغيل {name}؟|لن يكون متاحاً لبرهة قصيرة.|إعادة التشغيل|لاحقاً",
        "السماح بالوصول؟|السماح لـ {name}؟|يمكنك سحب ذلك من الإعدادات في أي وقت.|سماح|عدم السماح",
    ]),
    ("ja", [
        "削除しますか?|{name} を削除しますか?|完全に消えます。元に戻せません。|削除|",
        "{n} 件を削除しますか?||完全に消えます。元に戻せません。|{n} 件を削除|",
        "保存せずに移動しますか?||最後の変更はまだ保存されていません。|移動する|とどまる",
        "ログアウトしますか?||いつでもログインし直せます。|ログアウト|",
        "すべての端末からログアウトしますか?||ほかの端末では、もう一度ログインが必要です。|すべてログアウト|",
        "このメンバーを外しますか?|{name} さんを外しますか?|すぐにアクセスできなくなります。|外す|",
        "所有権を譲りますか?|{name} さんを所有者にしますか?|戻せるのは新しい所有者だけです。|譲る|",
        "このキーを無効にしますか?|{name} を無効にしますか?|使用中のものはすべてすぐに止まります。|無効にする|",
        "すべてリセットしますか?|{name} をリセットしますか?|すべての設定が最初の状態に戻ります。|リセット|",
        "今すぐ公開しますか?|{name} を公開しますか?|この瞬間から全員が見られます。|公開|まだしない",
        "{n} 人に送信しますか?||送信したメッセージは取り消せません。|{n} 人に送信|まだしない",
        "今すぐ支払いますか?|{name} を支払いますか?|カードにすぐ請求されます。|支払う|",
        "プランを終了しますか?|{name} を終了しますか?|支払い済みの期間が終わるまで使えます。|プランを終了|プランを続ける",
        "古い版を置き換えますか?|{name} を置き換えますか?|今の版は上書きされます。|置き換える|",
        "変更を破棄しますか?||最後に保存した後の内容はすべて失われます。|破棄|編集を続ける",
        "今すぐ再起動しますか?|{name} を再起動しますか?|少しのあいだ使えなくなります。|再起動|あとで",
        "アクセスを許可しますか?|{name} を許可しますか?|設定からいつでも取り消せます。|許可|許可しない",
    ]),
    ("zh", [
        "删除吗？|删除 {name}？|将永久删除，无法恢复。|删除|",
        "删除 {n} 项？||将永久删除，无法恢复。|删除 {n} 项|",
        "不保存就离开？||你最近的更改还没有保存。|离开|留下",
        "退出登录？||你可以随时重新登录。|退出登录|",
        "在所有设备上退出？||其他手机和电脑都需要重新登录。|全部退出|",
        "移除这位成员？|移除 {name}？|对方会立即失去访问权限。|移除|",
        "转让所有权？|让 {name} 成为所有者？|只有新的所有者才能还回来。|转让|",
        "吊销这个密钥？|吊销 {name}？|仍在使用它的一切会立即停止。|吊销|",
        "全部重置？|重置 {name}？|所有设置都会回到第一天的样子。|重置|",
        "现在发布？|发布 {name}？|从这一刻起所有人都能看到。|发布|暂不",
        "发送给 {n} 人？||消息发出后无法撤回。|发送给 {n} 人|暂不",
        "现在付款？|支付 {name}？|会立即从你的卡中扣款。|付款|",
        "结束你的套餐？|结束 {name}？|在已付费的时间结束前仍可使用。|结束套餐|保留套餐",
        "替换旧版本？|替换 {name}？|当前版本会被覆盖。|替换|",
        "放弃更改？||上次保存之后的内容都会丢失。|放弃|继续编辑",
        "现在重启？|重启 {name}？|会有短暂的时间无法访问。|重启|稍后",
        "允许访问？|允许 {name}？|你可以随时在设置中收回。|允许|不允许",
    ]),
    ("ko", [
        "삭제할까요?|{name} 삭제할까요?|완전히 사라지며 되돌릴 수 없습니다.|삭제|",
        "{n}개 항목을 삭제할까요?||완전히 사라지며 되돌릴 수 없습니다.|{n}개 삭제|",
        "저장하지 않고 나갈까요?||마지막 변경 내용이 아직 저장되지 않았습니다.|나가기|머무르기",
        "로그아웃할까요?||언제든지 다시 로그인할 수 있습니다.|로그아웃|",
        "모든 기기에서 로그아웃할까요?||다른 휴대폰과 컴퓨터는 다시 로그인해야 합니다.|모두 로그아웃|",
        "이 멤버를 내보낼까요?|{name} 님을 내보낼까요?|즉시 접근할 수 없게 됩니다.|내보내기|",
        "소유권을 넘길까요?|{name} 님을 소유자로 지정할까요?|새 소유자만 되돌려줄 수 있습니다.|넘기기|",
        "이 키를 폐기할까요?|{name} 폐기할까요?|아직 사용하는 모든 것이 즉시 멈춥니다.|폐기|",
        "모두 초기화할까요?|{name} 초기화할까요?|모든 설정이 첫날 상태로 돌아갑니다.|초기화|",
        "지금 게시할까요?|{name} 게시할까요?|지금부터 모두가 볼 수 있습니다.|게시|나중에",
        "{n}명에게 보낼까요?||보낸 메시지는 되돌릴 수 없습니다.|{n}명에게 보내기|나중에",
        "지금 결제할까요?|{name} 결제할까요?|카드에서 바로 결제됩니다.|결제|",
        "요금제를 끝낼까요?|{name} 끝낼까요?|결제한 기간이 끝날 때까지 쓸 수 있습니다.|요금제 끝내기|요금제 유지",
        "이전 버전을 바꿀까요?|{name} 바꿀까요?|현재 버전을 덮어씁니다.|바꾸기|",
        "변경 내용을 버릴까요?||마지막 저장 이후의 내용이 모두 사라집니다.|버리기|계속 편집",
        "지금 다시 시작할까요?|{name} 다시 시작할까요?|잠시 동안 사용할 수 없습니다.|다시 시작|나중에",
        "접근을 허용할까요?|{name} 허용할까요?|설정에서 언제든지 취소할 수 있습니다.|허용|허용 안 함",
    ]),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SureWords(pub Rc<Vec<(String, String)>>);

impl<A: Into<String>, B: Into<String>, const N: usize> From<[(A, B); N]> for SureWords {
    fn from(words: [(A, B); N]) -> SureWords {
        SureWords(Rc::new(words.into_iter().map(|(name, word)| (name.into(), word.into())).collect()))
    }
}

impl<A: Into<String>, B: Into<String>> From<Vec<(A, B)>> for SureWords {
    fn from(words: Vec<(A, B)>) -> SureWords {
        SureWords(Rc::new(words.into_iter().map(|(name, word)| (name.into(), word.into())).collect()))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Voice {
    pub lang: Option<String>,
    pub own: SureWords,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Said {
    pub title: String,
    pub text: String,
    pub yes: String,
    pub no: String,
}

impl Voice {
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
        TONGUES.iter().find(|(known, _)| *known == code).and_then(|(_, words)| words.split('|').nth(word as usize)).unwrap_or_default().to_string()
    }

    pub fn count(&self, word: Word, number: u32) -> String {
        self.say(word).replace("{n}", &number.to_string())
    }

    pub fn person(&self, word: Word, name: &str) -> String {
        self.say(word).replace("{name}", name)
    }

    pub fn kind(&self, kind: Kind, name: Option<&str>, count: u64) -> Said {
        let code = self.code();
        let all = SAYINGS.iter().find(|(known, _)| *known == code).map_or(SAYINGS[0].1[kind.at], |(_, all)| all[kind.at]);
        let mut parts = all.split('|');
        let mut next = || parts.next().unwrap_or_default();
        let (plain, named, text, yes, no) = (next(), next(), next(), next(), next());
        let number = crate::kit::grouped(count as f64);
        let fill = |text: &str| text.replace("{n}", &number);
        let title = match name {
            Some(name) if !named.is_empty() => named.replace("{name}", name),
            _ => fill(plain),
        };
        Said { title, text: fill(text), yes: fill(yes), no: if no.is_empty() { self.say(Word::No) } else { no.into() } }
    }
}
