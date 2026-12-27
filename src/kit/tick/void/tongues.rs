use super::kinds::KINDS;
use crate::kit::tick::scenery::tongues::{found, say as common};
use crate::kit::tick::scenery::words::nth;

pub type Told = (&'static str, &'static str);

pub const TONGUES: [(&str, Told); 13] = [
    ("es", (
        "Todavía no hay nada|Sin resultados|Nada coincide con estos filtros|Todo hecho|No puedes ver esto|Esto no se ha cargado|No tienes conexión|Esto se ha eliminado|Esto está en el archivo|Muy pronto|Lo has usado todo|No hay nada conectado|Esperando a los demás|Falta una cosa",
        "Añade lo primero y aparecerá aquí.|Revisa la ortografía o prueba con una palabra más corta.|Todo sigue ahí. Los filtros lo ocultan.|Nada te espera. Disfruta de la calma.|Pide acceso a la persona propietaria.|El error es nuestro. Tus datos están a salvo.|Esta parte necesita internet. Se cargará cuando vuelvas.|Alguien lo movió a la papelera. Aún se puede recuperar.|Puedes leerlo, pero nadie puede cambiarlo.|Aún lo estamos creando. Se abrirá cuando esté bien.|Tu plan está lleno. Borra algo o elige un plan mayor.|Conecta un servicio y sus datos aparecerán aquí.|Los demás aún deben responder. Te avisaremos.|Termina la configuración y este lugar cobrará vida.",
    )),
    ("fr", (
        "Rien ici pour l’instant|Aucun résultat|Rien ne correspond à ces filtres|Tout est fait|Vous ne pouvez pas voir ceci|Le chargement a échoué|Vous êtes hors ligne|Ceci a été supprimé|Ceci est dans les archives|Bientôt disponible|Vous avez tout utilisé|Rien n’est connecté|En attente des autres|Il manque une chose",
        "Ajoutez le premier élément et il apparaîtra ici.|Vérifiez l’orthographe ou essayez un mot plus court.|Tout est encore là. Les filtres le cachent.|Rien ne vous attend. Profitez du calme.|Demandez l’accès au propriétaire.|L’erreur vient de nous. Vos données sont en sécurité.|Cette partie a besoin d’internet. Elle se chargera à votre retour.|Quelqu’un l’a mis à la corbeille. On peut encore le récupérer.|Vous pouvez le lire, mais personne ne peut le modifier.|Nous y travaillons encore. Ce sera ouvert quand ce sera bien.|Votre offre est pleine. Supprimez quelque chose ou passez à une offre plus grande.|Connectez un service et ses données apparaîtront ici.|Les autres doivent encore répondre. Nous vous préviendrons.|Terminez la configuration et cet endroit prendra vie.",
    )),
    ("de", (
        "Hier ist noch nichts|Keine Treffer|Nichts passt zu diesen Filtern|Alles erledigt|Das kannst du nicht sehen|Das wurde nicht geladen|Du bist offline|Das wurde gelöscht|Das liegt im Archiv|Kommt bald|Alles ist aufgebraucht|Nichts ist verbunden|Wir warten auf die anderen|Eine Sache fehlt noch",
        "Füge das Erste hinzu, dann erscheint es hier.|Prüfe die Schreibweise oder nimm ein kürzeres Wort.|Es ist alles noch da. Die Filter verbergen es.|Nichts wartet auf dich. Genieße die Ruhe.|Bitte den Besitzer um Zugriff.|Der Fehler liegt bei uns. Deine Daten sind sicher.|Dieser Teil braucht das Internet. Er lädt, sobald du zurück bist.|Jemand hat es in den Papierkorb gelegt. Es lässt sich noch zurückholen.|Du kannst es lesen, aber niemand kann es ändern.|Wir bauen noch daran. Es öffnet, wenn es gut ist.|Dein Tarif ist voll. Lösche etwas oder wähle einen größeren Tarif.|Verbinde einen Dienst, dann erscheinen seine Daten hier.|Die anderen müssen noch antworten. Wir sagen dir Bescheid.|Schließe die Einrichtung ab, dann erwacht dieser Ort zum Leben.",
    )),
    ("it", (
        "Qui non c’è ancora niente|Nessun risultato|Niente corrisponde a questi filtri|Tutto fatto|Non puoi vedere questo|Non si è caricato|Sei offline|È stato eliminato|È nell’archivio|In arrivo|Hai usato tutto|Niente è collegato|In attesa degli altri|Manca una cosa",
        "Aggiungi il primo elemento e apparirà qui.|Controlla l’ortografia o prova una parola più corta.|È ancora tutto lì. I filtri lo nascondono.|Niente ti aspetta. Goditi la calma.|Chiedi l’accesso al proprietario.|L’errore è nostro. I tuoi dati sono al sicuro.|Questa parte ha bisogno di internet. Si caricherà quando torni.|Qualcuno l’ha messo nel cestino. Si può ancora recuperare.|Puoi leggerlo, ma nessuno può modificarlo.|Ci stiamo ancora lavorando. Aprirà quando sarà pronto.|Il tuo piano è pieno. Elimina qualcosa o scegli un piano più grande.|Collega un servizio e i suoi dati appariranno qui.|Gli altri devono ancora rispondere. Ti avviseremo.|Completa la configurazione e questo posto prenderà vita.",
    )),
    ("pt", (
        "Ainda não há nada aqui|Nenhum resultado|Nada combina com estes filtros|Tudo pronto|Você não pode ver isto|Isto não carregou|Você está offline|Isto foi excluído|Isto está no arquivo|Em breve|Você usou tudo|Nada está conectado|Esperando os outros|Falta uma coisa",
        "Adicione o primeiro item e ele aparece aqui.|Confira a escrita ou tente uma palavra mais curta.|Tudo continua lá. Os filtros escondem.|Nada espera por você. Aproveite a calma.|Peça acesso ao dono.|O erro é nosso. Seus dados estão seguros.|Esta parte precisa de internet. Ela carrega quando você voltar.|Alguém moveu para a lixeira. Ainda dá para recuperar.|Você pode ler, mas ninguém pode mudar.|Ainda estamos construindo. Abre quando estiver bom.|Seu plano está cheio. Apague algo ou escolha um plano maior.|Conecte um serviço e os dados aparecem aqui.|Os outros ainda precisam responder. Avisaremos você.|Termine a configuração e este lugar ganha vida.",
    )),
    ("nl", (
        "Hier is nog niets|Geen resultaten|Niets past bij deze filters|Alles klaar|Je kunt dit niet zien|Dit is niet geladen|Je bent offline|Dit is verwijderd|Dit staat in het archief|Binnenkort|Je hebt alles gebruikt|Er is niets verbonden|Wachten op de anderen|Er ontbreekt één ding",
        "Voeg het eerste toe en het verschijnt hier.|Controleer de spelling of probeer een korter woord.|Alles is er nog. De filters verbergen het.|Er wacht niets op je. Geniet van de rust.|Vraag de eigenaar om toegang.|De fout ligt bij ons. Je gegevens zijn veilig.|Dit deel heeft internet nodig. Het laadt als je terug bent.|Iemand heeft het in de prullenbak gelegd. Het kan nog terug.|Je kunt het lezen, maar niemand kan het wijzigen.|We bouwen er nog aan. Het opent als het goed is.|Je abonnement zit vol. Verwijder iets of kies een groter abonnement.|Verbind een dienst en de gegevens verschijnen hier.|De anderen moeten nog antwoorden. We laten het je weten.|Rond de instelling af en deze plek komt tot leven.",
    )),
    ("tr", (
        "Burada henüz bir şey yok|Sonuç yok|Bu filtrelere uyan bir şey yok|Her şey tamam|Bunu göremezsin|Bu yüklenmedi|Çevrimdışısın|Bu silindi|Bu arşivde|Çok yakında|Hepsini kullandın|Bağlı bir şey yok|Diğerleri bekleniyor|Bir şey eksik",
        "İlkini ekle, burada görünsün.|Yazımı kontrol et ya da daha kısa bir sözcük dene.|Hepsi yerinde duruyor. Filtreler gizliyor.|Seni bekleyen bir şey yok. Sakinliğin tadını çıkar.|Sahibinden erişim iste.|Hata bizde. Verilerin güvende.|Bu bölüm internet ister. Geri döndüğünde yüklenir.|Biri çöp kutusuna taşıdı. Hâlâ geri alınabilir.|Okuyabilirsin ama kimse değiştiremez.|Hâlâ yapıyoruz. İyi olunca açılacak.|Planın dolu. Bir şey sil ya da daha büyük bir plan seç.|Bir hizmet bağla, verileri burada görünsün.|Diğerlerinin yanıt vermesi gerekiyor. Sana haber vereceğiz.|Kurulumu bitir, burası canlansın.",
    )),
    ("ru", (
        "Здесь пока пусто|Ничего не найдено|Под эти фильтры ничего не подходит|Всё сделано|Вам это не видно|Это не загрузилось|Вы не в сети|Это удалено|Это в архиве|Скоро|Всё использовано|Ничего не подключено|Ждём остальных|Не хватает одного",
        "Добавьте первое, и оно появится здесь.|Проверьте написание или возьмите слово короче.|Всё на месте. Его скрывают фильтры.|Вас ничего не ждёт. Наслаждайтесь тишиной.|Попросите доступ у владельца.|Ошибка на нашей стороне. Ваши данные в безопасности.|Этой части нужен интернет. Она загрузится, когда вы вернётесь.|Кто-то переместил это в корзину. Ещё можно вернуть.|Вы можете читать, но никто не может менять.|Мы ещё строим. Откроем, когда будет хорошо.|Ваш тариф заполнен. Удалите что-нибудь или возьмите тариф больше.|Подключите сервис, и его данные появятся здесь.|Остальные ещё должны ответить. Мы вам сообщим.|Закончите настройку, и это место оживёт.",
    )),
    ("hi", (
        "यहाँ अभी कुछ नहीं है|कुछ नहीं मिला|इन फ़िल्टर से कुछ मेल नहीं खाता|सब हो गया|आप इसे नहीं देख सकते|यह लोड नहीं हुआ|आप ऑफ़लाइन हैं|यह हटा दिया गया|यह संग्रह में है|जल्द आ रहा है|आपने सब इस्तेमाल कर लिया|कुछ जुड़ा नहीं है|दूसरों का इंतज़ार है|एक चीज़ बाकी है",
        "पहली चीज़ जोड़ें, वह यहाँ दिखेगी।|वर्तनी देखें या छोटा शब्द आज़माएँ।|सब कुछ वहीं है। फ़िल्टर उसे छिपा रहे हैं।|आपके लिए कुछ बाकी नहीं। सुकून का आनंद लें।|मालिक से अनुमति माँगें।|गलती हमारी तरफ़ है। आपका डेटा सुरक्षित है।|इस हिस्से को इंटरनेट चाहिए। आपके लौटते ही यह लोड होगा।|किसी ने इसे कूड़ेदान में डाला। इसे अब भी वापस ला सकते हैं।|आप इसे पढ़ सकते हैं, पर कोई बदल नहीं सकता।|हम इसे अभी बना रहे हैं। अच्छा होने पर यह खुलेगा।|आपका प्लान भर गया है। कुछ हटाएँ या बड़ा प्लान लें।|कोई सेवा जोड़ें, उसका डेटा यहाँ दिखेगा।|दूसरों को अभी जवाब देना है। हम आपको बताएँगे।|सेटअप पूरा करें, फिर यह जगह जीवंत हो जाएगी।",
    )),
    ("ar", (
        "لا شيء هنا بعد|لا نتائج|لا شيء يطابق عوامل التصفية|تم كل شيء|لا يمكنك رؤية هذا|لم يتم التحميل|أنت غير متصل|تم حذف هذا|هذا في الأرشيف|قريبا|لقد استخدمت كل شيء|لا شيء متصل|في انتظار الآخرين|ينقص شيء واحد",
        "أضف العنصر الأول وسيظهر هنا.|تحقق من الكتابة أو جرب كلمة أقصر.|كل شيء ما زال موجودا. عوامل التصفية تخفيه.|لا شيء ينتظرك. استمتع بالهدوء.|اطلب الوصول من المالك.|الخطأ من جانبنا. بياناتك آمنة.|هذا الجزء يحتاج إلى الإنترنت. سيتم تحميله عند عودتك.|نقله أحدهم إلى سلة المهملات. ما زال من الممكن استرجاعه.|يمكنك قراءته لكن لا يمكن لأحد تغييره.|ما زلنا نبنيه. سيفتح عندما يصبح جيدا.|باقتك ممتلئة. احذف شيئا أو اختر باقة أكبر.|اربط خدمة وستظهر بياناتها هنا.|على الآخرين أن يجيبوا بعد. سنخبرك.|أكمل الإعداد وسيصبح هذا المكان حيا.",
    )),
    ("ja", (
        "まだ何もありません|結果がありません|この条件に合うものはありません|すべて完了|これは表示できません|読み込めませんでした|オフラインです|これは削除されました|これはアーカイブにあります|近日公開|すべて使い切りました|何も接続されていません|ほかの人を待っています|あと一つ足りません",
        "最初の一つを追加すると、ここに表示されます。|つづりを確かめるか、短い言葉でお試しください。|すべて残っています。フィルターで隠れています。|待っているものはありません。静けさをお楽しみください。|所有者にアクセスを申請してください。|こちら側の問題です。データは安全です。|この部分にはインターネットが必要です。戻ると読み込まれます。|だれかがごみ箱に移しました。まだ元に戻せます。|読めますが、だれも変更できません。|まだ作っています。良くなったら公開します。|プランがいっぱいです。何か削除するか、大きなプランを選んでください。|サービスを接続すると、データがここに表示されます。|ほかの人の返事がまだです。届いたらお知らせします。|設定を終えると、この場所が動き出します。",
    )),
    ("zh", (
        "这里还没有内容|没有结果|没有符合筛选条件的内容|全部完成|你无法查看此内容|未能加载|你已离线|此内容已删除|此内容已归档|即将推出|额度已用完|尚未连接任何服务|正在等待其他人|还差一步",
        "添加第一项，它就会出现在这里。|检查拼写，或试试更短的词。|内容都还在，只是被筛选隐藏了。|没有事情等着你，享受片刻安静吧。|请向所有者申请访问权限。|问题出在我们这边，你的数据是安全的。|这部分需要网络，恢复连接后会自动加载。|有人把它移到了回收站，仍然可以恢复。|你可以阅读，但没有人能修改。|我们还在制作，做好了就会开放。|你的方案已满。删除一些内容，或选择更大的方案。|连接一项服务，它的数据就会显示在这里。|其他人还没有回复，有消息我们会告诉你。|完成设置，这里就会活起来。",
    )),
    ("ko", (
        "아직 아무것도 없습니다|결과가 없습니다|이 필터에 맞는 항목이 없습니다|모두 끝났습니다|볼 수 없는 내용입니다|불러오지 못했습니다|오프라인입니다|삭제된 항목입니다|보관함에 있습니다|곧 공개됩니다|모두 사용했습니다|연결된 것이 없습니다|다른 사람을 기다리는 중입니다|한 가지가 남았습니다",
        "첫 항목을 추가하면 여기에 나타납니다.|맞춤법을 확인하거나 더 짧은 단어로 찾아보세요.|모두 그대로 있습니다. 필터가 가리고 있을 뿐입니다.|기다리는 일이 없습니다. 여유를 즐기세요.|소유자에게 접근을 요청하세요.|저희 쪽 문제입니다. 데이터는 안전합니다.|이 부분은 인터넷이 필요합니다. 다시 연결되면 불러옵니다.|누군가 휴지통으로 옮겼습니다. 아직 되돌릴 수 있습니다.|읽을 수는 있지만 아무도 바꿀 수 없습니다.|아직 만들고 있습니다. 준비되면 열립니다.|요금제가 가득 찼습니다. 일부를 지우거나 더 큰 요금제를 고르세요.|서비스를 연결하면 데이터가 여기에 나타납니다.|아직 답을 기다리고 있습니다. 소식이 오면 알려 드립니다.|설정을 마치면 이곳이 살아납니다.",
    )),
];

pub fn say(lang: &str, key: &str) -> Option<&'static str> {
    let Some((name, part)) = key.split_once('.') else { return common(lang, key) };
    let at = KINDS.iter().position(|kind| kind.name == name)?;
    let (titles, texts) = found(&TONGUES, lang)?;
    Some(nth(if part == "title" { titles } else { texts }, at)).filter(|word| !word.is_empty())
}

impl<N> super::Empty<N> {
    pub fn say(lang: &str, key: &str) -> Option<&'static str> {
        say(lang, key)
    }
}
