#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FoldWord {
    Search,
    Clear,
    Found,
    Nothing,
    Expand,
    Collapse,
    More,
    Mark,
    Unmark,
    Done,
    Tally,
    Helpful,
    Yes,
    No,
    Thanks,
    Link,
    Loading,
}

const TONGUES: [(&str, &str); 15] = [
    ("en", "Search|Clear search|{n} found|Nothing found|Expand all|Collapse all|Show all {n}|Mark as done|Mark as not done|Done|{n} of {m} done|Was this helpful?|Yes|No|Thanks for telling us|Link to this section|Loading"),
    ("es", "Buscar|Borrar búsqueda|{n} encontrados|Sin resultados|Abrir todo|Cerrar todo|Ver los {n}|Marcar como hecho|Marcar como pendiente|Hecho|{n} de {m} hechos|¿Te ha servido?|Sí|No|Gracias por decírnoslo|Enlace a esta sección|Cargando"),
    ("fr", "Rechercher|Effacer la recherche|{n} trouvés|Aucun résultat|Tout ouvrir|Tout fermer|Tout afficher ({n})|Marquer comme fait|Marquer comme non fait|Fait|{n} sur {m} faits|Cela vous a aidé ?|Oui|Non|Merci de votre avis|Lien vers cette section|Chargement"),
    ("de", "Suchen|Suche löschen|{n} gefunden|Nichts gefunden|Alle öffnen|Alle schließen|Alle {n} zeigen|Als erledigt markieren|Als offen markieren|Erledigt|{n} von {m} erledigt|War das hilfreich?|Ja|Nein|Danke für die Rückmeldung|Link zu diesem Abschnitt|Wird geladen"),
    ("it", "Cerca|Cancella ricerca|{n} trovati|Nessun risultato|Apri tutto|Chiudi tutto|Mostra tutti ({n})|Segna come fatto|Segna come da fare|Fatto|{n} di {m} fatti|È stato utile?|Sì|No|Grazie per avercelo detto|Link a questa sezione|Caricamento"),
    ("pt", "Buscar|Limpar busca|{n} encontrados|Nada encontrado|Abrir tudo|Fechar tudo|Mostrar todos ({n})|Marcar como feito|Marcar como não feito|Feito|{n} de {m} feitos|Isto ajudou?|Sim|Não|Obrigado por nos dizer|Link para esta seção|Carregando"),
    ("nl", "Zoeken|Zoekopdracht wissen|{n} gevonden|Niets gevonden|Alles openen|Alles sluiten|Toon alle {n}|Markeer als klaar|Markeer als niet klaar|Klaar|{n} van {m} klaar|Heeft dit geholpen?|Ja|Nee|Bedankt voor je reactie|Link naar dit onderdeel|Laden"),
    ("pl", "Szukaj|Wyczyść wyszukiwanie|Znaleziono: {n}|Brak wyników|Rozwiń wszystko|Zwiń wszystko|Pokaż wszystkie ({n})|Oznacz jako gotowe|Oznacz jako niegotowe|Gotowe|Gotowe: {n} z {m}|Czy to pomogło?|Tak|Nie|Dziękujemy za opinię|Link do tej sekcji|Ładowanie"),
    ("tr", "Ara|Aramayı temizle|{n} bulundu|Sonuç yok|Tümünü aç|Tümünü kapat|{n} öğeyi göster|Tamamlandı işaretle|Tamamlanmadı işaretle|Tamamlandı|{m} adımdan {n} tamam|Bu yardımcı oldu mu?|Evet|Hayır|Bildirdiğiniz için teşekkürler|Bu bölümün bağlantısı|Yükleniyor"),
    ("ru", "Поиск|Очистить поиск|Найдено: {n}|Ничего не найдено|Развернуть всё|Свернуть всё|Показать все ({n})|Отметить как готовое|Снять отметку|Готово|Готово {n} из {m}|Это помогло?|Да|Нет|Спасибо за ответ|Ссылка на этот раздел|Загрузка"),
    ("hi", "खोजें|खोज साफ़ करें|{n} मिले|कुछ नहीं मिला|सब खोलें|सब बंद करें|सभी {n} दिखाएँ|पूरा हुआ चिह्नित करें|अधूरा चिह्नित करें|पूरा|{m} में से {n} पूरे|क्या इससे मदद मिली?|हाँ|नहीं|बताने के लिए धन्यवाद|इस भाग का लिंक|लोड हो रहा है"),
    ("ar", "بحث|مسح البحث|تم العثور على {n}|لا توجد نتائج|فتح الكل|إغلاق الكل|عرض الكل ({n})|وضع علامة مكتمل|إزالة علامة مكتمل|مكتمل|اكتمل {n} من {m}|هل كان هذا مفيدا؟|نعم|لا|شكرا لإخبارنا|رابط هذا القسم|جار التحميل"),
    ("ja", "検索|検索を消去|{n} 件見つかりました|見つかりません|すべて開く|すべて閉じる|{n} 件すべて表示|完了にする|未完了に戻す|完了|{m} 件中 {n} 件完了|役に立ちましたか?|はい|いいえ|ご回答ありがとうございます|この項目へのリンク|読み込み中"),
    ("zh", "搜索|清除搜索|找到 {n} 项|没有结果|全部展开|全部收起|显示全部 {n} 项|标记为完成|标记为未完成|已完成|已完成 {n}/{m}|这有帮助吗?|有|没有|感谢您的反馈|本节链接|正在加载"),
    ("ko", "검색|검색 지우기|{n}개 찾음|결과 없음|모두 펼치기|모두 접기|{n}개 모두 보기|완료로 표시|미완료로 표시|완료|{m}개 중 {n}개 완료|도움이 되었나요?|예|아니요|알려 주셔서 감사합니다|이 항목 링크|불러오는 중"),
];

pub fn say(lang: Option<&str>, which: FoldWord) -> &'static str {
    let code = lang.unwrap_or("en").trim().to_lowercase();
    let short = code.split(['-', '_']).next().unwrap_or_default();
    let (_, all) = TONGUES.iter().find(|(known, _)| *known == short).unwrap_or(&TONGUES[0]);
    all.split('|').nth(which as usize).unwrap_or_default()
}

pub fn told(lang: Option<&str>, which: FoldWord, n: usize, m: usize) -> String {
    say(lang, which).replace("{n}", &n.to_string()).replace("{m}", &m.to_string())
}
