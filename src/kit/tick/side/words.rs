#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SideWord {
    Sidebar,
    Menu,
    Collapse,
    Search,
    Clear,
    Nothing,
    Found,
    Favourites,
    Recent,
    Keep,
    Drop,
    More,
    Less,
    Resize,
    New,
    Outside,
    Inside,
    Spaces,
    Account,
    Sections,
}

const TONGUES: [(&str, &str); 15] = [
    ("en", "Sidebar|Menu|Small sidebar|Search|Clear|Nothing found|{n} found|Favourites|Recent|Add {name} to favourites|Remove {name} from favourites|Show {n} more|Show less|Width of the sidebar|New|opens in a new tab|More in {name}|Switch workspace|Account|Sections"),
    ("es", "Barra lateral|Menú|Barra lateral pequeña|Buscar|Borrar|Sin resultados|{n} resultados|Favoritos|Recientes|Añadir {name} a favoritos|Quitar {name} de favoritos|Mostrar {n} más|Mostrar menos|Ancho de la barra lateral|Nuevo|se abre en otra pestaña|Más en {name}|Cambiar de espacio|Cuenta|Secciones"),
    ("fr", "Barre latérale|Menu|Barre latérale réduite|Rechercher|Effacer|Aucun résultat|{n} résultats|Favoris|Récents|Ajouter {name} aux favoris|Retirer {name} des favoris|Afficher {n} de plus|Afficher moins|Largeur de la barre latérale|Nouveau|s'ouvre dans un nouvel onglet|Plus dans {name}|Changer d'espace|Compte|Sections"),
    ("de", "Seitenleiste|Menü|Schmale Seitenleiste|Suchen|Leeren|Nichts gefunden|{n} gefunden|Favoriten|Zuletzt|{name} zu Favoriten hinzufügen|{name} aus Favoriten entfernen|{n} weitere zeigen|Weniger zeigen|Breite der Seitenleiste|Neu|öffnet sich in neuem Tab|Mehr in {name}|Arbeitsbereich wechseln|Konto|Bereiche"),
    ("it", "Barra laterale|Menu|Barra laterale ridotta|Cerca|Cancella|Nessun risultato|{n} trovati|Preferiti|Recenti|Aggiungi {name} ai preferiti|Togli {name} dai preferiti|Mostra altri {n}|Mostra meno|Larghezza della barra laterale|Nuovo|si apre in una nuova scheda|Altro in {name}|Cambia spazio|Account|Sezioni"),
    ("pt", "Barra lateral|Menu|Barra lateral pequena|Buscar|Limpar|Nada encontrado|{n} encontrados|Favoritos|Recentes|Adicionar {name} aos favoritos|Remover {name} dos favoritos|Mostrar mais {n}|Mostrar menos|Largura da barra lateral|Novo|abre em nova aba|Mais em {name}|Trocar de espaço|Conta|Seções"),
    ("nl", "Zijbalk|Menu|Smalle zijbalk|Zoeken|Wissen|Niets gevonden|{n} gevonden|Favorieten|Recent|{name} toevoegen aan favorieten|{name} uit favorieten halen|Nog {n} tonen|Minder tonen|Breedte van de zijbalk|Nieuw|opent in een nieuw tabblad|Meer in {name}|Van werkruimte wisselen|Account|Onderdelen"),
    ("pl", "Pasek boczny|Menu|Wąski pasek boczny|Szukaj|Wyczyść|Brak wyników|Znaleziono: {n}|Ulubione|Ostatnie|Dodaj {name} do ulubionych|Usuń {name} z ulubionych|Pokaż jeszcze {n}|Pokaż mniej|Szerokość paska bocznego|Nowe|otwiera się w nowej karcie|Więcej w {name}|Zmień przestrzeń|Konto|Sekcje"),
    ("tr", "Kenar çubuğu|Menü|Dar kenar çubuğu|Ara|Temizle|Sonuç yok|{n} sonuç|Favoriler|Son açılanlar|{name} favorilere ekle|{name} favorilerden çıkar|{n} tane daha göster|Daha az göster|Kenar çubuğu genişliği|Yeni|yeni sekmede açılır|{name} içinde daha fazlası|Çalışma alanını değiştir|Hesap|Bölümler"),
    ("ru", "Боковая панель|Меню|Узкая боковая панель|Поиск|Очистить|Ничего не найдено|Найдено: {n}|Избранное|Недавние|Добавить {name} в избранное|Убрать {name} из избранного|Показать ещё {n}|Показать меньше|Ширина боковой панели|Новое|откроется в новой вкладке|Ещё в {name}|Сменить пространство|Аккаунт|Разделы"),
    ("hi", "साइडबार|मेन्यू|छोटा साइडबार|खोजें|मिटाएँ|कुछ नहीं मिला|{n} मिले|पसंदीदा|हाल के|{name} पसंदीदा में जोड़ें|{name} पसंदीदा से हटाएँ|{n} और दिखाएँ|कम दिखाएँ|साइडबार की चौड़ाई|नया|नए टैब में खुलता है|{name} में और|कार्यस्थान बदलें|खाता|अनुभाग"),
    ("ar", "الشريط الجانبي|القائمة|شريط جانبي صغير|بحث|مسح|لا توجد نتائج|النتائج: {n}|المفضلة|الأخيرة|إضافة {name} إلى المفضلة|إزالة {name} من المفضلة|عرض {n} أخرى|عرض أقل|عرض الشريط الجانبي|جديد|يفتح في تبويب جديد|المزيد في {name}|تبديل مساحة العمل|الحساب|الأقسام"),
    ("ja", "サイドバー|メニュー|小さいサイドバー|検索|消去|見つかりません|{n} 件|お気に入り|最近|{name}をお気に入りに追加|{name}をお気に入りから外す|さらに {n} 件表示|表示を減らす|サイドバーの幅|新着|新しいタブで開く|{name}の続き|ワークスペースを切り替え|アカウント|セクション"),
    ("zh", "侧边栏|菜单|窄侧边栏|搜索|清除|没有结果|找到 {n} 项|收藏|最近|收藏 {name}|取消收藏 {name}|再显示 {n} 项|收起|侧边栏宽度|新|在新标签页打开|{name} 的更多内容|切换工作区|账户|分区"),
    ("ko", "사이드바|메뉴|작은 사이드바|검색|지우기|결과 없음|{n}개 찾음|즐겨찾기|최근|{name} 즐겨찾기에 추가|{name} 즐겨찾기에서 제거|{n}개 더 보기|간단히 보기|사이드바 너비|새 항목|새 탭에서 열림|{name} 더 보기|작업 공간 전환|계정|섹션"),
];

fn short(lang: Option<&str>) -> String {
    lang.unwrap_or("en").trim().to_lowercase().split(['-', '_']).next().unwrap_or_default().to_string()
}

pub fn word(lang: Option<&str>, which: SideWord) -> &'static str {
    let short = short(lang);
    let (_, all) = TONGUES.iter().find(|(known, _)| *known == short).unwrap_or(&TONGUES[0]);
    all.split('|').nth(which as usize).unwrap_or_default()
}

pub fn backward(lang: Option<&str>) -> bool {
    ["ar", "he", "fa", "ur"].contains(&short(lang).as_str())
}
