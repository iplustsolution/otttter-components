use super::item::InboxPairs;

pub const NAMES: [&str; 72] = [
    "name", "all", "unread", "mentions", "archived", "snoozed", "priority", "pinned", "today", "yesterday", "week", "earlier", "read_all", "settings", "search", "close", "more", "read", "unread_it", "archive", "restore",
    "snooze", "delete", "pin", "unpin", "mute", "undo", "reply", "send", "replied", "empty", "empty_text", "nothing", "failed", "retry", "offline", "older", "new", "now", "min", "hour", "day", "others", "other", "away",
    "waiting", "in_hour", "evening", "tomorrow", "weekend", "next_week", "back", "pause", "sound", "desktop", "app", "email", "push", "picked", "archive_read", "did_archive", "did_delete", "did_snooze", "did_read",
    "did_mute", "blocked", "paused", "sure", "filter", "remind", "keys", "loading",
];

pub const TONGUES: [(&str, &str); 14] = [
    ("en", "Notifications|All|Unread|Mentions|Archived|Snoozed|Needs you|Pinned|Today|Yesterday|This week|Earlier|Mark all read|Settings|Search notifications|Close|More|Mark as read|Mark as unread|Archive|Move to inbox|Snooze|Delete|Pin|Unpin|Mute {k}|Undo|Reply|Send|You replied|You're all caught up|New notifications will show up here.|Nothing matches|Notifications did not load|Try again|You are offline. This is what you had.|Show earlier|{n} new|now|{n}m|{n}h|{n}d|and {n} others|and 1 other|While you were away|{n} waiting for an answer|In an hour|This evening|Tomorrow|This weekend|Next week|Back|Pause until tomorrow|Sound|Browser notifications|In app|Email|Push|{n} selected|Archive read|{n} archived|{n} deleted|Snoozed until {t}|{n} marked as read|{k} muted|Your browser blocks them|Paused until {t}|Press again|Filter|Remind me|Keys|Loading"),
    ("es", "Notificaciones|Todas|Sin leer|Menciones|Archivadas|Pospuestas|Te esperan|Fijadas|Hoy|Ayer|Esta semana|Antes|Marcar todo como leído|Ajustes|Buscar notificaciones|Cerrar|Más|Marcar como leída|Marcar como no leída|Archivar|Mover a la bandeja|Posponer|Eliminar|Fijar|Soltar|Silenciar {k}|Deshacer|Responder|Enviar|Respondiste|Estás al día|Las nuevas notificaciones aparecerán aquí.|Nada coincide|No se pudieron cargar|Reintentar|Sin conexión. Esto es lo que tenías.|Ver anteriores|{n} nuevas|ahora|{n} min|{n} h|{n} d|y {n} más|y 1 más|Mientras no estabas|{n} por responder|En una hora|Esta tarde|Mañana|Este fin de semana|La próxima semana|Volver|Pausar hasta mañana|Sonido|Notificaciones del navegador|En la app|Correo|Push|{n} seleccionadas|Archivar leídas|{n} archivadas|{n} eliminadas|Pospuesta hasta {t}|{n} marcadas como leídas|{k} en silencio|Tu navegador las bloquea|En pausa hasta {t}|Pulsa otra vez|Filtrar|Recordar|Teclas|Cargando"),
    ("fr", "Notifications|Toutes|Non lues|Mentions|Archivées|Reportées|À traiter|Épinglées|Aujourd'hui|Hier|Cette semaine|Plus tôt|Tout marquer comme lu|Réglages|Rechercher|Fermer|Plus|Marquer comme lue|Marquer comme non lue|Archiver|Remettre dans la boîte|Reporter|Supprimer|Épingler|Détacher|Couper {k}|Annuler|Répondre|Envoyer|Vous avez répondu|Vous êtes à jour|Les nouvelles notifications arriveront ici.|Aucun résultat|Chargement impossible|Réessayer|Hors ligne. Voici ce que vous aviez.|Voir plus ancien|{n} de plus|maintenant|{n} min|{n} h|{n} j|et {n} autres|et 1 autre|Pendant votre absence|{n} en attente de réponse|Dans une heure|Ce soir|Demain|Ce week-end|La semaine prochaine|Retour|Suspendre jusqu'à demain|Son|Notifications du navigateur|Dans l'app|E-mail|Push|{n} sélectionnées|Archiver les lues|{n} archivées|{n} supprimées|Reportée à {t}|{n} marquées comme lues|{k} en sourdine|Votre navigateur les bloque|En pause jusqu'à {t}|Appuyez encore|Filtrer|Me rappeler|Touches|Chargement"),
    ("de", "Mitteilungen|Alle|Ungelesen|Erwähnungen|Archiviert|Später|Wartet auf dich|Angeheftet|Heute|Gestern|Diese Woche|Früher|Alle gelesen|Einstellungen|Mitteilungen suchen|Schließen|Mehr|Als gelesen markieren|Als ungelesen markieren|Archivieren|Zurück in den Eingang|Später erinnern|Löschen|Anheften|Lösen|{k} stummschalten|Rückgängig|Antworten|Senden|Du hast geantwortet|Alles erledigt|Neue Mitteilungen erscheinen hier.|Nichts gefunden|Laden fehlgeschlagen|Erneut versuchen|Du bist offline. Das ist der letzte Stand.|Frühere zeigen|{n} neu|jetzt|{n} Min.|{n} Std.|{n} T.|und {n} weitere|und 1 weitere Person|Während du weg warst|{n} noch zu beantworten|In einer Stunde|Heute Abend|Morgen|Am Wochenende|Nächste Woche|Zurück|Bis morgen pausieren|Ton|Browser-Mitteilungen|In der App|E-Mail|Push|{n} ausgewählt|Gelesene archivieren|{n} archiviert|{n} gelöscht|Erinnerung um {t}|{n} als gelesen markiert|{k} stumm|Dein Browser blockiert sie|Pausiert bis {t}|Noch einmal drücken|Filtern|Erinnern|Tasten|Lädt"),
    ("it", "Notifiche|Tutte|Non lette|Menzioni|Archiviate|Posticipate|Aspettano te|Fissate|Oggi|Ieri|Questa settimana|Prima|Segna tutte come lette|Impostazioni|Cerca notifiche|Chiudi|Altro|Segna come letta|Segna come non letta|Archivia|Sposta in arrivo|Posticipa|Elimina|Fissa|Sblocca|Silenzia {k}|Annulla|Rispondi|Invia|Hai risposto|Sei in pari|Le nuove notifiche appariranno qui.|Nessun risultato|Caricamento non riuscito|Riprova|Sei offline. Ecco l'ultima versione.|Mostra precedenti|{n} nuove|ora|{n} min|{n} h|{n} g|e altri {n}|e un altro|Mentre non c'eri|{n} in attesa di risposta|Tra un'ora|Stasera|Domani|Nel weekend|La prossima settimana|Indietro|Pausa fino a domani|Suono|Notifiche del browser|Nell'app|E-mail|Push|{n} selezionate|Archivia lette|{n} archiviate|{n} eliminate|Posticipata a {t}|{n} segnate come lette|{k} in silenzio|Il browser le blocca|In pausa fino a {t}|Premi ancora|Filtra|Ricordami|Tasti|Caricamento"),
    ("pt", "Notificações|Todas|Não lidas|Menções|Arquivadas|Adiadas|Esperam por você|Fixadas|Hoje|Ontem|Esta semana|Antes|Marcar tudo como lido|Ajustes|Buscar notificações|Fechar|Mais|Marcar como lida|Marcar como não lida|Arquivar|Mover para a caixa|Adiar|Excluir|Fixar|Soltar|Silenciar {k}|Desfazer|Responder|Enviar|Você respondeu|Tudo em dia|Novas notificações aparecerão aqui.|Nada encontrado|Não foi possível carregar|Tentar de novo|Você está offline. Isto é o que havia.|Ver anteriores|{n} novas|agora|{n} min|{n} h|{n} d|e mais {n}|e mais 1|Enquanto você esteve fora|{n} por responder|Em uma hora|Hoje à noite|Amanhã|Neste fim de semana|Próxima semana|Voltar|Pausar até amanhã|Som|Notificações do navegador|No app|E-mail|Push|{n} selecionadas|Arquivar lidas|{n} arquivadas|{n} excluídas|Adiada até {t}|{n} marcadas como lidas|{k} em silêncio|O navegador bloqueia|Em pausa até {t}|Toque de novo|Filtrar|Lembrar|Teclas|Carregando"),
    ("nl", "Meldingen|Alle|Ongelezen|Vermeldingen|Gearchiveerd|Uitgesteld|Wacht op jou|Vastgezet|Vandaag|Gisteren|Deze week|Eerder|Alles gelezen|Instellingen|Meldingen zoeken|Sluiten|Meer|Markeer als gelezen|Markeer als ongelezen|Archiveren|Terug naar inbox|Uitstellen|Verwijderen|Vastzetten|Losmaken|{k} dempen|Ongedaan maken|Antwoorden|Versturen|Je hebt geantwoord|Je bent helemaal bij|Nieuwe meldingen verschijnen hier.|Niets gevonden|Laden is mislukt|Opnieuw|Je bent offline. Dit had je nog.|Eerdere tonen|{n} nieuw|nu|{n} min|{n} u|{n} d|en {n} anderen|en 1 ander|Terwijl je weg was|{n} nog te beantwoorden|Over een uur|Vanavond|Morgen|Dit weekend|Volgende week|Terug|Pauzeer tot morgen|Geluid|Browsermeldingen|In de app|E-mail|Push|{n} geselecteerd|Gelezen archiveren|{n} gearchiveerd|{n} verwijderd|Uitgesteld tot {t}|{n} als gelezen gemarkeerd|{k} gedempt|Je browser blokkeert ze|Gepauzeerd tot {t}|Druk nog eens|Filteren|Herinner me|Toetsen|Laden"),
    ("tr", "Bildirimler|Tümü|Okunmamış|Bahsetmeler|Arşiv|Ertelenen|Seni bekleyen|Sabitlenen|Bugün|Dün|Bu hafta|Daha önce|Tümünü okundu say|Ayarlar|Bildirim ara|Kapat|Daha fazla|Okundu yap|Okunmadı yap|Arşivle|Gelen kutusuna taşı|Ertele|Sil|Sabitle|Çöz|Sessize al: {k}|Geri al|Yanıtla|Gönder|Yanıtladın|Hepsi tamam|Yeni bildirimler burada görünecek.|Eşleşen yok|Yüklenemedi|Tekrar dene|Çevrimdışısın. Bunlar son hâli.|Öncekileri göster|{n} yeni|şimdi|{n} dk|{n} sa|{n} g|ve {n} kişi daha|ve 1 kişi daha|Sen yokken|{n} yanıt bekliyor|Bir saat sonra|Bu akşam|Yarın|Bu hafta sonu|Gelecek hafta|Geri|Yarına kadar duraklat|Ses|Tarayıcı bildirimleri|Uygulamada|E-posta|Anlık|{n} seçildi|Okunanları arşivle|{n} arşivlendi|{n} silindi|{t} zamanına ertelendi|{n} okundu|{k} sessizde|Tarayıcın engelliyor|{t} zamanına kadar durdu|Tekrar bas|Süz|Hatırlat|Tuşlar|Yükleniyor"),
    ("ru", "Уведомления|Все|Непрочитанные|Упоминания|Архив|Отложенные|Ждут вас|Закреплённые|Сегодня|Вчера|На этой неделе|Раньше|Прочитать все|Настройки|Поиск уведомлений|Закрыть|Ещё|Прочитано|Не прочитано|В архив|Вернуть во входящие|Отложить|Удалить|Закрепить|Открепить|Без звука: {k}|Отменить|Ответить|Отправить|Вы ответили|Всё прочитано|Новые уведомления появятся здесь.|Ничего не найдено|Не удалось загрузить|Повторить|Нет сети. Показано то, что было.|Показать ранние|Новых: {n}|сейчас|{n} мин|{n} ч|{n} дн|и ещё {n}|и ещё 1|Пока вас не было|Ждут ответа: {n}|Через час|Сегодня вечером|Завтра|На выходных|На следующей неделе|Назад|Пауза до завтра|Звук|Уведомления браузера|В приложении|Почта|Push|Выбрано: {n}|Прочитанные в архив|В архиве: {n}|Удалено: {n}|Отложено до {t}|Прочитано: {n}|{k}: без звука|Браузер их блокирует|Пауза до {t}|Нажмите ещё раз|Фильтр|Напомнить|Клавиши|Загрузка"),
    ("hi", "सूचनाएँ|सभी|अपठित|उल्लेख|संग्रह|टाली गई|आपका इंतज़ार|पिन की गई|आज|कल|इस हफ़्ते|पहले|सब पढ़ा हुआ करें|सेटिंग|सूचनाएँ खोजें|बंद करें|और|पढ़ा हुआ करें|अपठित करें|संग्रह करें|इनबॉक्स में लाएँ|टालें|हटाएँ|पिन करें|पिन हटाएँ|{k} म्यूट करें|वापस लें|जवाब दें|भेजें|आपने जवाब दिया|सब पढ़ लिया|नई सूचनाएँ यहाँ दिखेंगी।|कुछ नहीं मिला|लोड नहीं हुआ|फिर कोशिश करें|आप ऑफ़लाइन हैं। यह पिछली सूची है।|पुरानी दिखाएँ|{n} नई|अभी|{n} मि|{n} घं|{n} दिन|और {n} अन्य|और 1 अन्य|जब आप दूर थे|{n} को जवाब चाहिए|एक घंटे में|आज शाम|आने वाला कल|इस सप्ताहांत|अगले हफ़्ते|वापस|कल तक रोकें|ध्वनि|ब्राउज़र सूचनाएँ|ऐप में|ईमेल|पुश|{n} चुनी गई|पढ़ी हुई संग्रह करें|{n} संग्रह में|{n} हटाई गई|{t} तक टाली गई|{n} पढ़ी गई|{k} म्यूट|आपका ब्राउज़र रोकता है|{t} तक रुकी है|फिर दबाएँ|छाँटें|याद दिलाएँ|कुंजियाँ|लोड हो रहा है"),
    ("ar", "الإشعارات|الكل|غير المقروءة|الإشارات|الأرشيف|المؤجلة|بانتظارك|المثبتة|اليوم|أمس|هذا الأسبوع|سابقًا|تعليم الكل كمقروء|الإعدادات|بحث في الإشعارات|إغلاق|المزيد|تعليم كمقروء|تعليم كغير مقروء|أرشفة|إعادة إلى الوارد|تأجيل|حذف|تثبيت|إلغاء التثبيت|كتم {k}|تراجع|رد|إرسال|لقد رددت|لا جديد لديك|ستظهر الإشعارات الجديدة هنا.|لا نتائج|تعذر التحميل|أعد المحاولة|أنت غير متصل. هذا آخر ما لديك.|عرض الأقدم|{n} جديد|الآن|{n} د|{n} س|{n} ي|و{n} آخرون|وشخص آخر|أثناء غيابك|{n} بانتظار رد|بعد ساعة|هذا المساء|غدًا|نهاية الأسبوع|الأسبوع القادم|رجوع|إيقاف حتى الغد|الصوت|إشعارات المتصفح|في التطبيق|البريد|دفع|{n} محددة|أرشفة المقروءة|أُرشف {n}|حُذف {n}|مؤجل حتى {t}|عُلّم {n} كمقروء|كُتم {k}|متصفحك يحظرها|متوقف حتى {t}|اضغط مجددًا|تصفية|ذكّرني|المفاتيح|جارٍ التحميل"),
    ("ja", "通知|すべて|未読|メンション|アーカイブ|スヌーズ中|対応待ち|ピン留め|今日|昨日|今週|以前|すべて既読にする|設定|通知を検索|閉じる|その他|既読にする|未読にする|アーカイブする|受信箱に戻す|スヌーズ|削除|ピン留めする|ピンを外す|{k}をミュート|元に戻す|返信|送信|返信しました|すべて確認済みです|新しい通知はここに表示されます。|一致なし|読み込めませんでした|再試行|オフラインです。前回の内容を表示しています。|以前の通知を表示|新着 {n} 件|今|{n}分|{n}時間|{n}日|他 {n} 人|他 1 人|不在の間|{n} 件が返事待ち|1 時間後|今日の夜|明日|今週末|来週|戻る|明日まで停止|音|ブラウザ通知|アプリ内|メール|プッシュ|{n} 件を選択|既読をアーカイブ|{n} 件をアーカイブ|{n} 件を削除|{t} までスヌーズ|{n} 件を既読にしました|{k}をミュートしました|ブラウザがブロックしています|{t} まで停止中|もう一度押す|絞り込み|リマインド|キー|読み込み中"),
    ("zh", "通知|全部|未读|提及|已归档|已推迟|等你处理|已置顶|今天|昨天|本周|更早|全部标为已读|设置|搜索通知|关闭|更多|标为已读|标为未读|归档|移回收件箱|推迟|删除|置顶|取消置顶|静音{k}|撤销|回复|发送|你已回复|全部看完了|新通知会显示在这里。|没有匹配项|加载失败|重试|你已离线，这是之前的内容。|显示更早|{n} 条新通知|刚刚|{n}分钟|{n}小时|{n}天|和另外 {n} 人|和另外 1 人|你不在的时候|{n} 条等待回复|一小时后|今晚|明天|本周末|下周|返回|暂停到明天|声音|浏览器通知|应用内|邮件|推送|已选 {n} 条|归档已读|已归档 {n} 条|已删除 {n} 条|推迟到 {t}|{n} 条已标为已读|已静音{k}|浏览器已阻止|暂停到 {t}|再按一次|筛选|提醒我|按键|加载中"),
    ("ko", "알림|전체|읽지 않음|멘션|보관됨|미룬 알림|응답 필요|고정됨|오늘|어제|이번 주|이전|모두 읽음|설정|알림 검색|닫기|더 보기|읽음으로 표시|읽지 않음으로 표시|보관|받은함으로 이동|미루기|삭제|고정|고정 해제|{k} 끄기|실행 취소|답장|보내기|답장했습니다|모두 확인했습니다|새 알림이 여기에 표시됩니다.|일치하는 항목 없음|불러오지 못했습니다|다시 시도|오프라인입니다. 이전 내용을 보여 줍니다.|이전 알림 보기|새 알림 {n}개|지금|{n}분|{n}시간|{n}일|외 {n}명|외 1명|자리를 비운 사이|{n}개가 답을 기다립니다|한 시간 뒤|오늘 저녁|내일|이번 주말|다음 주|뒤로|내일까지 멈춤|소리|브라우저 알림|앱 안|이메일|푸시|{n}개 선택|읽은 알림 보관|{n}개 보관함|{n}개 삭제함|{t}까지 미룸|{n}개 읽음|{k} 꺼짐|브라우저가 차단했습니다|{t}까지 멈춤|한 번 더 누르세요|필터|알려 주기|키|불러오는 중"),
];

const KINDS: [(&str, &str); 14] = [
    ("en", "Comments|Mentions|Replies|Likes|Followers|Invites|Approvals|Assignments|Reviews|Tasks|Events|Calls|Deploys|Incidents|Security|Payments|Orders|Files|Exports|Releases|Awards|Reminders|System|Messages|Other"),
    ("es", "Comentarios|Menciones|Respuestas|Me gusta|Seguidores|Invitaciones|Aprobaciones|Asignaciones|Revisiones|Tareas|Eventos|Llamadas|Despliegues|Incidentes|Seguridad|Pagos|Pedidos|Archivos|Exportaciones|Versiones|Logros|Recordatorios|Sistema|Mensajes|Otros"),
    ("fr", "Commentaires|Mentions|Réponses|J'aime|Abonnés|Invitations|Approbations|Attributions|Relectures|Tâches|Événements|Appels|Déploiements|Incidents|Sécurité|Paiements|Commandes|Fichiers|Exports|Versions|Récompenses|Rappels|Système|Messages|Autres"),
    ("de", "Kommentare|Erwähnungen|Antworten|Likes|Follower|Einladungen|Freigaben|Zuweisungen|Reviews|Aufgaben|Termine|Anrufe|Deployments|Störungen|Sicherheit|Zahlungen|Bestellungen|Dateien|Exporte|Versionen|Erfolge|Erinnerungen|System|Nachrichten|Andere"),
    ("it", "Commenti|Menzioni|Risposte|Mi piace|Follower|Inviti|Approvazioni|Assegnazioni|Revisioni|Attività|Eventi|Chiamate|Rilasci|Incidenti|Sicurezza|Pagamenti|Ordini|File|Esportazioni|Versioni|Premi|Promemoria|Sistema|Messaggi|Altro"),
    ("pt", "Comentários|Menções|Respostas|Curtidas|Seguidores|Convites|Aprovações|Atribuições|Revisões|Tarefas|Eventos|Chamadas|Deploys|Incidentes|Segurança|Pagamentos|Pedidos|Arquivos|Exportações|Versões|Conquistas|Lembretes|Sistema|Mensagens|Outros"),
    ("nl", "Reacties|Vermeldingen|Antwoorden|Likes|Volgers|Uitnodigingen|Goedkeuringen|Toewijzingen|Reviews|Taken|Afspraken|Oproepen|Deploys|Storingen|Beveiliging|Betalingen|Bestellingen|Bestanden|Exports|Versies|Prijzen|Herinneringen|Systeem|Berichten|Overig"),
    ("tr", "Yorumlar|Bahsetmeler|Yanıtlar|Beğeniler|Takipçiler|Davetler|Onaylar|Atamalar|İncelemeler|Görevler|Etkinlikler|Aramalar|Dağıtımlar|Olaylar|Güvenlik|Ödemeler|Siparişler|Dosyalar|Dışa aktarmalar|Sürümler|Ödüller|Hatırlatmalar|Sistem|Mesajlar|Diğer"),
    ("ru", "Комментарии|Упоминания|Ответы|Лайки|Подписчики|Приглашения|Согласования|Назначения|Проверки|Задачи|События|Звонки|Развёртывания|Сбои|Безопасность|Платежи|Заказы|Файлы|Экспорт|Версии|Награды|Напоминания|Система|Сообщения|Другое"),
    ("hi", "टिप्पणियाँ|उल्लेख|जवाब|पसंद|फ़ॉलोअर|निमंत्रण|मंज़ूरी|सौंपे काम|समीक्षा|काम|कार्यक्रम|कॉल|डिप्लॉय|घटनाएँ|सुरक्षा|भुगतान|ऑर्डर|फ़ाइलें|निर्यात|रिलीज़|पुरस्कार|रिमाइंडर|सिस्टम|संदेश|अन्य"),
    ("ar", "التعليقات|الإشارات|الردود|الإعجابات|المتابعون|الدعوات|الموافقات|التكليفات|المراجعات|المهام|المواعيد|المكالمات|عمليات النشر|الأعطال|الأمان|المدفوعات|الطلبات|الملفات|التصدير|الإصدارات|الجوائز|التذكيرات|النظام|الرسائل|أخرى"),
    ("ja", "コメント|メンション|返信|いいね|フォロワー|招待|承認|割り当て|レビュー|タスク|予定|通話|デプロイ|障害|セキュリティ|支払い|注文|ファイル|書き出し|リリース|表彰|リマインダー|システム|メッセージ|その他"),
    ("zh", "评论|提及|回复|点赞|关注者|邀请|审批|指派|评审|任务|日程|通话|部署|故障|安全|付款|订单|文件|导出|版本|奖励|提醒|系统|消息|其他"),
    ("ko", "댓글|멘션|답글|좋아요|팔로워|초대|승인|배정|리뷰|작업|일정|통화|배포|장애|보안|결제|주문|파일|내보내기|릴리스|수상|리마인더|시스템|메시지|기타"),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Speech {
    pub lang: Option<String>,
    pub own: InboxPairs,
    pub kinds: InboxPairs,
}

fn find(all: &[(&'static str, &'static str)], code: &str) -> &'static str {
    all.iter().find(|(own, _)| *own == code).or_else(|| all.first()).map_or("", |(_, words)| *words)
}

impl Speech {
    pub fn code(&self) -> String {
        let wanted = self.lang.as_deref().unwrap_or("en").trim().to_lowercase();
        wanted.split(['-', '_']).next().unwrap_or_default().into()
    }

    pub fn say(&self, name: &str) -> String {
        if let Some((_, own)) = self.own.0.iter().find(|(own, _)| own == name) {
            return own.clone();
        }
        let at = NAMES.iter().position(|own| *own == name);
        at.and_then(|at| find(&TONGUES, &self.code()).split('|').nth(at)).unwrap_or(name).to_string()
    }

    pub fn count(&self, name: &str, number: usize) -> String {
        self.say(name).replace("{n}", &number.to_string())
    }

    pub fn kind(&self, kind: &str) -> String {
        if let Some((_, own)) = self.kinds.0.iter().find(|(own, _)| own == kind) {
            return own.clone();
        }
        let at = super::item::KINDS.iter().position(|own| own.name == kind).or((kind == "other").then_some(super::item::KINDS.len()));
        match at {
            Some(at) => find(&KINDS, &self.code()).split('|').nth(at).unwrap_or(kind).to_string(),
            None => {
                let mut letters = kind.chars();
                letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
            }
        }
    }
}
