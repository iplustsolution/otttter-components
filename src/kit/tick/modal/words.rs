const KEYS: &str = "close|back|next|finish|step|ask|lost|stay|leave|hush|loading|grow|shrink|read|dialog|left|saved|drag";

const TONGUES: [(&str, &str); 15] = [
    ("en", "Close|Back|Next|Done|Step {n} of {all}|Discard your changes?|What you typed here will be lost.|Keep editing|Discard|Do not show this again|Loading|Make it bigger|Make it smaller|Scroll to the end to continue|Dialog|{left} left|Done|Pull down to close"),
    ("es", "Cerrar|Atrás|Siguiente|Listo|Paso {n} de {all}|¿Descartar los cambios?|Se perderá lo que has escrito.|Seguir editando|Descartar|No volver a mostrar|Cargando|Ampliar|Reducir|Baja hasta el final para continuar|Ventana|Quedan {left}|Hecho|Arrastra hacia abajo para cerrar"),
    ("fr", "Fermer|Retour|Suivant|Terminer|Étape {n} sur {all}|Abandonner les modifications ?|Ce que vous avez saisi sera perdu.|Continuer la saisie|Abandonner|Ne plus afficher|Chargement|Agrandir|Réduire|Faites défiler jusqu’à la fin pour continuer|Fenêtre|Encore {left}|Terminé|Tirez vers le bas pour fermer"),
    ("de", "Schließen|Zurück|Weiter|Fertig|Schritt {n} von {all}|Änderungen verwerfen?|Deine Eingaben gehen verloren.|Weiter bearbeiten|Verwerfen|Nicht mehr anzeigen|Wird geladen|Vergrößern|Verkleinern|Zum Fortfahren bis ans Ende scrollen|Dialog|Noch {left}|Fertig|Zum Schließen nach unten ziehen"),
    ("it", "Chiudi|Indietro|Avanti|Fine|Passo {n} di {all}|Scartare le modifiche?|Quello che hai scritto andrà perso.|Continua a modificare|Scarta|Non mostrare più|Caricamento|Ingrandisci|Riduci|Scorri fino alla fine per continuare|Finestra|Mancano {left}|Fatto|Trascina in basso per chiudere"),
    ("pt", "Fechar|Voltar|Avançar|Concluir|Etapa {n} de {all}|Descartar as alterações?|O que você digitou será perdido.|Continuar editando|Descartar|Não mostrar de novo|Carregando|Aumentar|Diminuir|Role até o fim para continuar|Janela|Faltam {left}|Pronto|Puxe para baixo para fechar"),
    ("nl", "Sluiten|Terug|Volgende|Klaar|Stap {n} van {all}|Wijzigingen weggooien?|Wat je hebt getypt gaat verloren.|Verder bewerken|Weggooien|Niet meer tonen|Laden|Vergroten|Verkleinen|Scrol naar het einde om verder te gaan|Venster|Nog {left}|Klaar|Trek omlaag om te sluiten"),
    ("tr", "Kapat|Geri|İleri|Bitti|Adım {n} / {all}|Değişiklikler silinsin mi?|Yazdıkların kaybolacak.|Düzenlemeye devam et|Sil|Bir daha gösterme|Yükleniyor|Büyüt|Küçült|Devam etmek için sona kadar kaydır|Pencere|{left} kaldı|Tamam|Kapatmak için aşağı çek"),
    ("ru", "Закрыть|Назад|Далее|Готово|Шаг {n} из {all}|Отменить изменения?|Введённые данные пропадут.|Продолжить|Не сохранять|Больше не показывать|Загрузка|Развернуть|Свернуть|Прокрутите до конца, чтобы продолжить|Окно|Осталось {left}|Готово|Потяните вниз, чтобы закрыть"),
    ("hi", "बंद करें|वापस|आगे|पूरा|चरण {n} / {all}|बदलाव हटा दें?|आपने जो लिखा है वह मिट जाएगा।|लिखना जारी रखें|हटा दें|फिर न दिखाएँ|लोड हो रहा है|बड़ा करें|छोटा करें|आगे बढ़ने के लिए अंत तक जाएँ|संवाद|{left} बाकी|हो गया|बंद करने के लिए नीचे खींचें"),
    ("ar", "إغلاق|رجوع|التالي|تم|الخطوة {n} من {all}|هل تريد تجاهل التغييرات؟|ستفقد ما كتبته هنا.|متابعة التحرير|تجاهل|لا تظهر هذا مجددا|جار التحميل|تكبير|تصغير|مرر حتى النهاية للمتابعة|نافذة|بقي {left}|تم|اسحب للأسفل للإغلاق"),
    ("ja", "閉じる|戻る|次へ|完了|ステップ {n} / {all}|変更を破棄しますか？|入力した内容は失われます。|編集を続ける|破棄する|今後表示しない|読み込み中|大きくする|小さくする|続けるには最後まで読んでください|ダイアログ|残り {left}|完了しました|下に引いて閉じる"),
    ("zh", "关闭|返回|下一步|完成|第 {n} 步，共 {all} 步|放弃更改？|你输入的内容将会丢失。|继续编辑|放弃|不再显示|加载中|放大|缩小|请滚动到底部以继续|对话框|剩余 {left}|已完成|下拉即可关闭"),
    ("ko", "닫기|뒤로|다음|완료|{all}단계 중 {n}단계|변경 내용을 버릴까요?|입력한 내용이 사라집니다.|계속 편집|버리기|다시 보지 않기|불러오는 중|크게 보기|작게 보기|계속하려면 끝까지 스크롤하세요|대화 상자|{left} 남음|완료됨|아래로 당겨 닫기"),
    ("pl", "Zamknij|Wstecz|Dalej|Gotowe|Krok {n} z {all}|Odrzucić zmiany?|To, co wpisano, przepadnie.|Edytuj dalej|Odrzuć|Nie pokazuj ponownie|Ładowanie|Powiększ|Pomniejsz|Przewiń do końca, aby przejść dalej|Okno|Zostało {left}|Gotowe|Pociągnij w dół, aby zamknąć"),
];

pub fn say(lang: Option<&str>, key: &str) -> &'static str {
    let code = lang.unwrap_or("en").trim().to_lowercase();
    let code = code.split(['-', '_']).next().unwrap_or("en");
    let words = TONGUES.iter().find(|(known, _)| *known == code).unwrap_or(&TONGUES[0]).1;
    let at = KEYS.split('|').position(|known| known == key).unwrap_or(0);
    words.split('|').nth(at).unwrap_or_default()
}

pub fn rtl(lang: Option<&str>) -> bool {
    lang.is_some_and(|code| code.trim().to_lowercase().starts_with("ar"))
}

pub fn counts() -> Vec<(&'static str, usize)> {
    std::iter::once(("keys", KEYS)).chain(TONGUES).map(|(code, words)| (code, words.split('|').count())).collect()
}
