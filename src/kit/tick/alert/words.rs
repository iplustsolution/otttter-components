use super::sign::Sign;
use crate::kit::when::tongue;
use crate::{icons, Color, Visual};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kind {
    pub name: &'static str,
    pub color: Color,
    pub sign: Sign,
}

const fn kind(name: &'static str, color: Color, sign: Sign) -> Kind {
    Kind { name, color, sign }
}

pub const KINDS: [Kind; 24] = [
    kind("note", Color::Info, Sign::Info),
    kind("tip", Color::Success, Sign::Idea),
    kind("important", Color::Violet, Sign::Loud),
    kind("warning", Color::Warning, Sign::Careful),
    kind("caution", Color::Danger, Sign::Halt),
    kind("danger", Color::Danger, Sign::Stop),
    kind("info", Color::Info, Sign::Info),
    kind("success", Color::Success, Sign::Done),
    kind("question", Color::Blue, Sign::Ask),
    kind("example", Color::Indigo, Sign::Find),
    kind("quote", Color::Default, Sign::Info),
    kind("bug", Color::Rose, Sign::Halt),
    kind("todo", Color::Blue, Sign::Done),
    kind("experiment", Color::Fuchsia, Sign::Find),
    kind("deprecated", Color::Orange, Sign::Careful),
    kind("new", Color::Emerald, Sign::Spark),
    kind("since", Color::Teal, Sign::Info),
    kind("security", Color::Danger, Sign::Halt),
    kind("performance", Color::Orange, Sign::Info),
    kind("accessibility", Color::Blue, Sign::Info),
    kind("ai", Color::Purple, Sign::Spark),
    kind("summary", Color::Default, Sign::Info),
    kind("discovery", Color::Indigo, Sign::Find),
    kind("neutral", Color::Default, Sign::Info),
];

impl Kind {
    pub fn of(name: &str) -> Option<Kind> {
        let name = name.trim().to_lowercase();
        let name = match name.as_str() {
            "error" | "failed" | "failure" | "bad" => "danger",
            "ok" | "done" | "good" | "saved" => "success",
            "warn" => "warning",
            "hint" => "tip",
            "help" | "faq" => "question",
            "a11y" => "accessibility",
            "check" | "to-do" | "task" => "todo",
            "tldr" | "abstract" => "summary",
            "default" => "neutral",
            other => other,
        };
        KINDS.into_iter().find(|kind| kind.name == name)
    }

    pub fn icon(self) -> Visual {
        Visual::from(match self.name {
            "tip" => icons::lightbulb(),
            "important" => icons::megaphone(),
            "warning" => icons::triangle_exclamation_point(),
            "caution" => icons::octagon_exclamation_point(),
            "danger" => icons::circle_x(),
            "success" => icons::circle_check(),
            "question" => icons::circle_question_mark(),
            "example" => icons::flask_conical(),
            "quote" => icons::quote(),
            "bug" => icons::bug(),
            "todo" => icons::square_check(),
            "experiment" => icons::flask_conical(),
            "deprecated" => icons::archive(),
            "new" | "ai" => icons::sparkles(),
            "since" => icons::tag(),
            "security" => icons::shield(),
            "performance" => icons::gauge(),
            "accessibility" => icons::circle_person_arms_spread(),
            "summary" => icons::list(),
            "discovery" => icons::compass(),
            _ => icons::info(),
        })
    }
}

const KEYS: &str = "note|tip|important|warning|caution|danger|info|success|question|example|quote|bug|todo|experiment|deprecated|new|since|security|performance|accessibility|ai|summary|discovery|neutral\
|dismiss|dismiss_all|dismissed|undo|details|copy|copied|refused|retry|retrying|snooze|next|previous|position|all|less|confirm|yes|no|helpful|thanks|link|loading|do|dont|before|after|definition|formula|step|never|notices|back|see|finished";

const TONGUES: [(&str, &str); 14] = [
    (
        "en",
        "Note|Tip|Important|Warning|Caution|Danger|Info|Success|Question|Example|Quote|Bug|To do|Experiment|Deprecated|New|Since|Security|Performance|Accessibility|AI|Summary|Discovery|Note\
|Dismiss|Dismiss all|Dismissed|Undo|Details|Copy|Copied|Copying was blocked|Try now|Trying again in {left}|Remind me later|Next|Previous|{at} of {all}|Show all|Show less|Type {word} to go on|Yes|No|Was this helpful?|Thank you|Copy link|Loading|Do|Don’t|Before|After|Definition|Formula|Step|Don’t show this again|{all} notices|Back to the text|See also|All done",
    ),
    (
        "es",
        "Nota|Consejo|Importante|Advertencia|Precaución|Peligro|Información|Listo|Pregunta|Ejemplo|Cita|Error|Pendiente|Experimento|Obsoleto|Nuevo|Desde|Seguridad|Rendimiento|Accesibilidad|IA|Resumen|Novedad|Nota\
|Cerrar|Cerrar todo|Cerrado|Deshacer|Detalles|Copiar|Copiado|No se pudo copiar|Probar ahora|Nuevo intento en {left}|Recordármelo luego|Siguiente|Anterior|{at} de {all}|Ver todo|Ver menos|Escribe {word} para continuar|Sí|No|¿Te ha sido útil?|Gracias|Copiar enlace|Cargando|Haz|Evita|Antes|Después|Definición|Fórmula|Paso|No mostrar de nuevo|{all} avisos|Volver al texto|Ver también|Todo listo",
    ),
    (
        "fr",
        "Note|Astuce|Important|Avertissement|Attention|Danger|Info|Réussi|Question|Exemple|Citation|Bug|À faire|Expérimental|Obsolète|Nouveau|Depuis|Sécurité|Performance|Accessibilité|IA|Résumé|Découverte|Note\
|Fermer|Tout fermer|Fermé|Annuler|Détails|Copier|Copié|Copie refusée|Réessayer|Nouvel essai dans {left}|Me le rappeler plus tard|Suivant|Précédent|{at} sur {all}|Tout afficher|Réduire|Tapez {word} pour continuer|Oui|Non|Cela vous a-t-il aidé ?|Merci|Copier le lien|Chargement|À faire|À éviter|Avant|Après|Définition|Formule|Étape|Ne plus afficher|{all} avis|Retour au texte|Voir aussi|Tout est fait",
    ),
    (
        "de",
        "Hinweis|Tipp|Wichtig|Warnung|Vorsicht|Gefahr|Info|Erfolg|Frage|Beispiel|Zitat|Fehler|Zu tun|Experiment|Veraltet|Neu|Seit|Sicherheit|Leistung|Barrierefreiheit|KI|Zusammenfassung|Entdeckung|Hinweis\
|Schließen|Alle schließen|Geschlossen|Rückgängig|Details|Kopieren|Kopiert|Kopieren blockiert|Jetzt versuchen|Neuer Versuch in {left}|Später erinnern|Weiter|Zurück|{at} von {all}|Alle zeigen|Weniger zeigen|{word} eingeben, um fortzufahren|Ja|Nein|War das hilfreich?|Danke|Link kopieren|Lädt|Richtig|Falsch|Vorher|Nachher|Definition|Formel|Schritt|Nicht mehr zeigen|{all} Hinweise|Zurück zum Text|Siehe auch|Alles erledigt",
    ),
    (
        "it",
        "Nota|Consiglio|Importante|Avviso|Attenzione|Pericolo|Info|Fatto|Domanda|Esempio|Citazione|Bug|Da fare|Esperimento|Obsoleto|Nuovo|Da|Sicurezza|Prestazioni|Accessibilità|IA|Riepilogo|Scoperta|Nota\
|Chiudi|Chiudi tutto|Chiuso|Annulla|Dettagli|Copia|Copiato|Copia bloccata|Riprova ora|Nuovo tentativo tra {left}|Ricordamelo dopo|Avanti|Indietro|{at} di {all}|Mostra tutto|Mostra meno|Scrivi {word} per continuare|Sì|No|Ti è stato utile?|Grazie|Copia link|Caricamento|Sì|No|Prima|Dopo|Definizione|Formula|Passo|Non mostrare più|{all} avvisi|Torna al testo|Vedi anche|Tutto fatto",
    ),
    (
        "pt",
        "Nota|Dica|Importante|Aviso|Cuidado|Perigo|Info|Sucesso|Pergunta|Exemplo|Citação|Bug|A fazer|Experimento|Obsoleto|Novo|Desde|Segurança|Desempenho|Acessibilidade|IA|Resumo|Descoberta|Nota\
|Fechar|Fechar tudo|Fechado|Desfazer|Detalhes|Copiar|Copiado|Cópia bloqueada|Tentar agora|Nova tentativa em {left}|Lembrar depois|Próximo|Anterior|{at} de {all}|Ver tudo|Ver menos|Digite {word} para continuar|Sim|Não|Isto foi útil?|Obrigado|Copiar link|Carregando|Faça|Evite|Antes|Depois|Definição|Fórmula|Passo|Não mostrar de novo|{all} avisos|Voltar ao texto|Veja também|Tudo feito",
    ),
    (
        "nl",
        "Opmerking|Tip|Belangrijk|Waarschuwing|Let op|Gevaar|Info|Gelukt|Vraag|Voorbeeld|Citaat|Bug|Te doen|Experiment|Verouderd|Nieuw|Sinds|Beveiliging|Prestaties|Toegankelijkheid|AI|Samenvatting|Ontdekking|Opmerking\
|Sluiten|Alles sluiten|Gesloten|Ongedaan maken|Details|Kopiëren|Gekopieerd|Kopiëren geblokkeerd|Nu proberen|Nieuwe poging over {left}|Later herinneren|Volgende|Vorige|{at} van {all}|Alles tonen|Minder tonen|Typ {word} om door te gaan|Ja|Nee|Was dit nuttig?|Bedankt|Link kopiëren|Laden|Wel doen|Niet doen|Voor|Na|Definitie|Formule|Stap|Niet meer tonen|{all} meldingen|Terug naar de tekst|Zie ook|Alles klaar",
    ),
    (
        "tr",
        "Not|İpucu|Önemli|Uyarı|Dikkat|Tehlike|Bilgi|Başarılı|Soru|Örnek|Alıntı|Hata|Yapılacak|Deney|Kullanımdan kalktı|Yeni|Sürüm|Güvenlik|Performans|Erişilebilirlik|YZ|Özet|Keşif|Not\
|Kapat|Tümünü kapat|Kapatıldı|Geri al|Ayrıntılar|Kopyala|Kopyalandı|Kopyalama engellendi|Şimdi dene|{left} sonra yeniden denenecek|Sonra hatırlat|Sonraki|Önceki|{at} / {all}|Tümünü göster|Daha az göster|Devam etmek için {word} yazın|Evet|Hayır|Yararlı oldu mu?|Teşekkürler|Bağlantıyı kopyala|Yükleniyor|Yap|Yapma|Önce|Sonra|Tanım|Formül|Adım|Bir daha gösterme|{all} bildirim|Metne dön|Ayrıca bakın|Hepsi tamam",
    ),
    (
        "ru",
        "Примечание|Совет|Важно|Предупреждение|Осторожно|Опасно|Информация|Готово|Вопрос|Пример|Цитата|Ошибка|Сделать|Эксперимент|Устарело|Новое|Начиная с|Безопасность|Скорость|Доступность|ИИ|Кратко|Открытие|Примечание\
|Закрыть|Закрыть все|Закрыто|Вернуть|Подробности|Копировать|Скопировано|Копирование запрещено|Повторить сейчас|Повтор через {left}|Напомнить позже|Далее|Назад|{at} из {all}|Показать все|Свернуть|Введите {word}, чтобы продолжить|Да|Нет|Это было полезно?|Спасибо|Копировать ссылку|Загрузка|Правильно|Неправильно|До|После|Определение|Формула|Шаг|Больше не показывать|Уведомлений: {all}|Назад к тексту|См. также|Всё готово",
    ),
    (
        "hi",
        "नोट|सुझाव|ज़रूरी|चेतावनी|सावधान|ख़तरा|जानकारी|सफल|सवाल|उदाहरण|उद्धरण|बग|करना है|प्रयोग|पुराना|नया|संस्करण|सुरक्षा|रफ़्तार|सुगमता|एआई|सारांश|नई खोज|नोट\
|बंद करें|सब बंद करें|बंद किया गया|वापस लाएँ|विवरण|कॉपी करें|कॉपी हो गया|कॉपी नहीं हो सका|अभी कोशिश करें|{left} में फिर कोशिश|बाद में याद दिलाएँ|अगला|पिछला|{all} में से {at}|सब दिखाएँ|कम दिखाएँ|आगे बढ़ने के लिए {word} लिखें|हाँ|नहीं|क्या यह उपयोगी था?|धन्यवाद|लिंक कॉपी करें|लोड हो रहा है|ऐसा करें|ऐसा न करें|पहले|बाद में|परिभाषा|सूत्र|चरण|फिर न दिखाएँ|{all} सूचनाएँ|पाठ पर वापस|यह भी देखें|सब पूरा",
    ),
    (
        "ar",
        "ملاحظة|نصيحة|مهم|تحذير|انتبه|خطر|معلومة|تم بنجاح|سؤال|مثال|اقتباس|خلل|للتنفيذ|تجربة|متوقف|جديد|منذ|الأمان|الأداء|إمكانية الوصول|ذكاء اصطناعي|ملخص|اكتشاف|ملاحظة\
|إغلاق|إغلاق الكل|تم الإغلاق|تراجع|التفاصيل|نسخ|تم النسخ|تعذر النسخ|حاول الآن|محاولة جديدة خلال {left}|ذكرني لاحقا|التالي|السابق|{at} من {all}|عرض الكل|عرض أقل|اكتب {word} للمتابعة|نعم|لا|هل كان هذا مفيدا؟|شكرا|نسخ الرابط|جار التحميل|افعل|لا تفعل|قبل|بعد|تعريف|صيغة|خطوة|لا تعرض هذا مجددا|{all} إشعارات|العودة إلى النص|انظر أيضا|اكتمل الكل",
    ),
    (
        "ja",
        "メモ|ヒント|重要|警告|注意|危険|情報|完了|質問|例|引用|バグ|やること|実験|非推奨|新機能|対応版|セキュリティ|速度|アクセシビリティ|AI|要約|新発見|メモ\
|閉じる|すべて閉じる|閉じました|元に戻す|詳細|コピー|コピーしました|コピーできませんでした|今すぐ試す|{left} 後に再試行|後で通知|次へ|前へ|{at} / {all}|すべて表示|折りたたむ|続けるには {word} と入力|はい|いいえ|役に立ちましたか？|ありがとうございます|リンクをコピー|読み込み中|良い例|悪い例|変更前|変更後|定義|数式|手順|今後表示しない|{all} 件のお知らせ|本文に戻る|関連項目|すべて完了",
    ),
    (
        "zh",
        "说明|提示|重要|警告|小心|危险|信息|成功|问题|示例|引用|缺陷|待办|实验|已弃用|新增|自版本|安全|性能|无障碍|AI|摘要|发现|说明\
|关闭|全部关闭|已关闭|撤销|详情|复制|已复制|无法复制|立即重试|{left} 后重试|稍后提醒|下一条|上一条|{at} / {all}|全部显示|收起|输入 {word} 以继续|是|否|这有帮助吗？|谢谢|复制链接|加载中|推荐|避免|之前|之后|定义|公式|步骤|不再显示|{all} 条通知|返回正文|另请参阅|全部完成",
    ),
    (
        "ko",
        "참고|팁|중요|경고|주의|위험|정보|완료|질문|예시|인용|버그|할 일|실험|지원 중단|새 기능|도입 버전|보안|성능|접근성|AI|요약|발견|참고\
|닫기|모두 닫기|닫음|실행 취소|자세히|복사|복사됨|복사할 수 없음|지금 시도|{left} 후 다시 시도|나중에 알림|다음|이전|{at} / {all}|모두 보기|접기|계속하려면 {word} 입력|예|아니요|도움이 되었나요?|감사합니다|링크 복사|불러오는 중|권장|금지|이전|이후|정의|수식|단계|다시 보지 않기|알림 {all}개|본문으로 돌아가기|함께 보기|모두 완료",
    ),
];

pub fn say(lang: Option<&str>, key: &str) -> &'static str {
    let at = KEYS.split('|').position(|known| known == key).unwrap_or(0);
    let code = tongue(lang).code;
    let find = |code: &str| TONGUES.iter().find(|(known, _)| *known == code);
    let (_, words) = find(code).or_else(|| find(code.split('-').next().unwrap_or(code))).unwrap_or(&TONGUES[0]);
    words.split('|').nth(at).unwrap_or(key_of(at))
}

fn key_of(at: usize) -> &'static str {
    KEYS.split('|').nth(at).unwrap_or("note")
}

pub fn counts() -> Vec<(&'static str, usize)> {
    std::iter::once(("keys", KEYS.split('|').count())).chain(TONGUES.iter().map(|(code, words)| (*code, words.split('|').count()))).collect()
}

pub fn filled(text: &str, all: &[(&str, &str)]) -> String {
    all.iter().fold(text.to_string(), |text, (name, value)| text.replace(&format!("{{{name}}}"), value))
}
