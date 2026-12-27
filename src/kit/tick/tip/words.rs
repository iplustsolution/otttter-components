use crate::kit::when::tongue;

pub struct Words {
    pub help: &'static str,
    pub copied: &'static str,
    pub learn: &'static str,
}

const ALL: [(&str, Words); 14] = [
    ("en", Words { help: "Help", copied: "Copied", learn: "Learn more" }),
    ("es", Words { help: "Ayuda", copied: "Copiado", learn: "Más información" }),
    ("fr", Words { help: "Aide", copied: "Copié", learn: "En savoir plus" }),
    ("de", Words { help: "Hilfe", copied: "Kopiert", learn: "Mehr erfahren" }),
    ("it", Words { help: "Aiuto", copied: "Copiato", learn: "Scopri di più" }),
    ("pt", Words { help: "Ajuda", copied: "Copiado", learn: "Saiba mais" }),
    ("nl", Words { help: "Hulp", copied: "Gekopieerd", learn: "Meer informatie" }),
    ("tr", Words { help: "Yardım", copied: "Kopyalandı", learn: "Daha fazla bilgi" }),
    ("ru", Words { help: "Справка", copied: "Скопировано", learn: "Подробнее" }),
    ("hi", Words { help: "मदद", copied: "कॉपी हो गया", learn: "और जानें" }),
    ("ar", Words { help: "مساعدة", copied: "تم النسخ", learn: "اعرف المزيد" }),
    ("ja", Words { help: "ヘルプ", copied: "コピーしました", learn: "詳しく見る" }),
    ("zh", Words { help: "帮助", copied: "已复制", learn: "了解更多" }),
    ("ko", Words { help: "도움말", copied: "복사됨", learn: "더 알아보기" }),
];

impl Words {
    pub fn of(lang: Option<&str>) -> &'static Words {
        let code = tongue(lang).code;
        &ALL.iter().find(|(name, _)| *name == code).unwrap_or(&ALL[0]).1
    }
}
