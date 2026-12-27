#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Name,
    Close,
    Back,
    Previous,
    Next,
    Larger,
    Resize,
    Height,
    Ask,
    Lost,
    Keep,
    Discard,
    Loading,
    Fold,
}

const NAMES: [&str; 14] = ["name", "close", "back", "previous", "next", "larger", "resize", "height", "ask", "lost", "keep", "discard", "loading", "fold"];

const TONGUES: [(&str, &str); 15] = [
    ("en", "Panel|Close|Back|Previous|Next|Full size|Change the width|Change the height|Discard your changes?|What you changed here is not saved.|Keep editing|Discard|Loading|Fold the panel"),
    ("es", "Panel|Cerrar|Atrás|Anterior|Siguiente|Tamaño completo|Cambiar el ancho|Cambiar la altura|¿Descartar los cambios?|Lo que has cambiado no se ha guardado.|Seguir editando|Descartar|Cargando|Plegar el panel"),
    ("fr", "Panneau|Fermer|Retour|Précédent|Suivant|Pleine taille|Changer la largeur|Changer la hauteur|Abandonner les modifications ?|Vos modifications ne sont pas enregistrées.|Continuer|Abandonner|Chargement|Replier le panneau"),
    ("de", "Bereich|Schließen|Zurück|Vorheriges|Nächstes|Volle Größe|Breite ändern|Höhe ändern|Änderungen verwerfen?|Deine Änderungen sind nicht gespeichert.|Weiter bearbeiten|Verwerfen|Lädt|Bereich einklappen"),
    ("it", "Pannello|Chiudi|Indietro|Precedente|Successivo|Dimensione intera|Cambia larghezza|Cambia altezza|Annullare le modifiche?|Le modifiche non sono state salvate.|Continua|Annulla modifiche|Caricamento|Riduci il pannello"),
    ("pt", "Painel|Fechar|Voltar|Anterior|Próximo|Tamanho total|Mudar a largura|Mudar a altura|Descartar as alterações?|O que você mudou não foi salvo.|Continuar editando|Descartar|Carregando|Recolher o painel"),
    ("nl", "Paneel|Sluiten|Terug|Vorige|Volgende|Volledig formaat|Breedte wijzigen|Hoogte wijzigen|Wijzigingen weggooien?|Je wijzigingen zijn niet opgeslagen.|Verder bewerken|Weggooien|Laden|Paneel inklappen"),
    ("pl", "Panel|Zamknij|Wstecz|Poprzedni|Następny|Pełny rozmiar|Zmień szerokość|Zmień wysokość|Odrzucić zmiany?|Zmiany nie zostały zapisane.|Edytuj dalej|Odrzuć|Wczytywanie|Zwiń panel"),
    ("tr", "Panel|Kapat|Geri|Önceki|Sonraki|Tam boyut|Genişliği değiştir|Yüksekliği değiştir|Değişiklikler silinsin mi?|Değişiklikleriniz kaydedilmedi.|Düzenlemeye devam et|Sil|Yükleniyor|Paneli daralt"),
    ("ru", "Панель|Закрыть|Назад|Предыдущее|Следующее|Во весь размер|Изменить ширину|Изменить высоту|Отменить изменения?|Изменения не сохранены.|Продолжить|Отменить изменения|Загрузка|Свернуть панель"),
    ("hi", "पैनल|बंद करें|वापस|पिछला|अगला|पूरा आकार|चौड़ाई बदलें|ऊँचाई बदलें|बदलाव हटाएँ?|आपके बदलाव सहेजे नहीं गए हैं।|संपादन जारी रखें|हटाएँ|लोड हो रहा है|पैनल समेटें"),
    ("ar", "لوحة|إغلاق|رجوع|السابق|التالي|الحجم الكامل|تغيير العرض|تغيير الارتفاع|تجاهل التغييرات؟|لم يتم حفظ تغييراتك.|متابعة التحرير|تجاهل|جارٍ التحميل|طي اللوحة"),
    ("ja", "パネル|閉じる|戻る|前へ|次へ|全体表示|幅を変更|高さを変更|変更を破棄しますか？|変更はまだ保存されていません。|編集を続ける|破棄|読み込み中|パネルをたたむ"),
    ("zh", "面板|关闭|返回|上一个|下一个|全尺寸|调整宽度|调整高度|放弃更改？|您的更改尚未保存。|继续编辑|放弃|加载中|收起面板"),
    ("ko", "패널|닫기|뒤로|이전|다음|전체 크기|너비 변경|높이 변경|변경 사항을 버릴까요?|변경 사항이 저장되지 않았습니다.|계속 편집|버리기|불러오는 중|패널 접기"),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawerWords(pub Vec<(String, String)>);

impl<A: Into<String>, B: Into<String>, const N: usize> From<[(A, B); N]> for DrawerWords {
    fn from(words: [(A, B); N]) -> DrawerWords {
        DrawerWords(words.into_iter().map(|(name, word)| (name.into(), word.into())).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Speech {
    pub lang: Option<String>,
    pub own: DrawerWords,
}

impl Speech {
    pub fn say(&self, word: Word) -> String {
        if let Some((_, own)) = self.own.0.iter().find(|(name, _)| name == NAMES[word as usize]) {
            return own.clone();
        }
        let wanted = self.lang.as_deref().unwrap_or("en").trim().to_lowercase();
        let short = wanted.split(['-', '_']).next().unwrap_or_default();
        let (_, words) = TONGUES.iter().find(|(code, _)| *code == short).unwrap_or(&TONGUES[0]);
        words.split('|').nth(word as usize).unwrap_or_default().to_string()
    }
}
