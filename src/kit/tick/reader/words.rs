#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Name,
    Parts,
    Left,
    Done,
    Top,
    Resume,
    Next,
    Close,
}

const TONGUES: [(&str, &str); 15] = [
    ("en", "Reading progress|Chapters|{n} min left|Finished|Back to top|Continue at {n}%|Up next|Close"),
    ("es", "Progreso de lectura|Capítulos|Quedan {n} min|Terminado|Volver arriba|Continuar en el {n} %|A continuación|Cerrar"),
    ("fr", "Progression de lecture|Chapitres|Encore {n} min|Terminé|Haut de page|Reprendre à {n} %|À suivre|Fermer"),
    ("de", "Lesefortschritt|Kapitel|Noch {n} Min.|Gelesen|Nach oben|Weiter bei {n} %|Als Nächstes|Schließen"),
    ("it", "Avanzamento lettura|Capitoli|{n} min rimasti|Finito|Torna su|Continua dal {n}%|A seguire|Chiudi"),
    ("pt", "Progresso da leitura|Capítulos|Faltam {n} min|Concluído|Voltar ao topo|Continuar em {n}%|A seguir|Fechar"),
    ("nl", "Leesvoortgang|Hoofdstukken|Nog {n} min|Uitgelezen|Naar boven|Verder bij {n}%|Hierna|Sluiten"),
    ("pl", "Postęp czytania|Rozdziały|Zostało {n} min|Przeczytane|Do góry|Wróć do {n}%|Następny|Zamknij"),
    ("tr", "Okuma ilerlemesi|Bölümler|{n} dk kaldı|Bitti|Başa dön|%{n} noktasından devam et|Sırada|Kapat"),
    ("ru", "Прогресс чтения|Главы|Осталось {n} мин|Прочитано|Наверх|Продолжить с {n}%|Далее|Закрыть"),
    ("hi", "पढ़ने की प्रगति|अध्याय|{n} मिनट बाकी|पूरा हुआ|ऊपर जाएँ|{n}% से जारी रखें|आगे पढ़ें|बंद करें"),
    ("ar", "تقدم القراءة|الفصول|بقي {n} دقيقة|تمت القراءة|إلى الأعلى|تابع من {n}%|التالي|إغلاق"),
    ("ja", "読書の進み具合|章|残り {n} 分|読了|トップへ戻る|{n}% から続ける|次の記事|閉じる"),
    ("zh", "阅读进度|章节|还剩 {n} 分钟|已读完|回到顶部|从 {n}% 继续|下一篇|关闭"),
    ("ko", "읽기 진행률|목차|{n}분 남음|다 읽음|맨 위로|{n}%부터 이어 읽기|다음 글|닫기"),
];

pub const CODES: usize = TONGUES.len();

pub fn code(at: usize) -> &'static str {
    TONGUES[at % CODES].0
}

pub fn say(lang: Option<&str>, word: Word) -> &'static str {
    let wanted = lang.unwrap_or("en").trim().to_lowercase();
    let short = wanted.split(['-', '_']).next().unwrap_or_default();
    let words = TONGUES.iter().find(|(code, _)| *code == short).unwrap_or(&TONGUES[0]).1;
    words.split('|').nth(word as usize).unwrap_or_default()
}

pub fn around(text: &str) -> (&str, &str) {
    text.split_once("{n}").unwrap_or((text, ""))
}
