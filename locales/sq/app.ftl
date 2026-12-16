# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Shiko
app-cancel = Anulo
app-settings-window = Preferencat

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra nuk mundi ta lexojë hyrjen tuaj nga { -secrets }. Nuk u fshi asgjë dhe jeni ende brenda. Provoni përsëri dhe lejoni qasjen nëse { $os ->
        [linux] desktopi juaj
       *[other] { -os }
    } e kërkon.
app-keychain-waiting = { $os ->
        [linux] Desktopi juaj
       *[other] { -os }
    } mund të jetë duke ju kërkuar fjalëkalimin ose lejen, ndoshta pas një dritareje tjetër. Nimbra vazhdon sapo të marrë përgjigje.
app-store-unavailable = Nimbra nuk mundi të hapë atë që ruan në këtë { -device }. Nuk u fshi asgjë. Lejoni qasjen { $os ->
        [macos] te Keychain
        [windows] te Menaxheri i kredencialeve
       *[linux] te unaza e çelësave
    } dhe rihapni Nimbra-n.
app-keyring-unavailable = Nimbra nuk mund ta ruajë ose ta lexojë hyrjen tuaj: unaza e çelësave nuk u nis. Instaloni ose nisni një që ofron Secret Service, si GNOME Keyring, KWallet ose KeePassXC, dhe provoni përsëri.

## Mailbox names, as titles.

app-view-all-inboxes = Të gjitha kutitë hyrëse
app-view-inbox = Kutia hyrëse
app-view-primary = Kryesore
app-view-updates = Përditësime
app-view-promotions = Promovime
app-view-social = Sociale
app-view-starred = Të preferuarat
app-view-snoozed = Të shtyrat
app-view-reminders = Kujtesat
app-view-scheduled = Të planifikuara
app-view-drafts = Skicat
app-view-sent = Të dërguarat
app-view-done = Kryer
app-view-all-mail = E gjithë posta
app-view-important = Të rëndësishme
app-view-spam = Spam
app-view-trash = Koshi
app-view-search = Kërkim
# A label whose name is not known yet.
app-view-label = Etiketë

## Search fields.

app-search-placeholder = Kërko në postë
app-finder-placeholder = Kërko në postë, njerëz dhe tema
app-palette-placeholder = Shkruani një komandë, një kuti ose fjalë për të kërkuar
app-label-name = Emri i etiketës

## Notices.

app-list-changed = Lista ndryshoi ndërkohë, prandaj nuk u bë asgjë.
# { $whose } is the account’s address.
app-other-sign-in-expired = Hyrja për { $whose } skadoi. Kaloni te ajo për t’u lidhur përsëri.
app-another-sign-in-expired = Hyrja për një llogari tjetër skadoi. Kaloni te ajo për t’u lidhur përsëri.
app-microsoft-expired = Hyrja juaj me Microsoft skadoi. Hyni përsëri për të vazhduar.
app-password-refused = Serveri nuk e pranon më fjalëkalimin e kësaj llogarie. Hyni përsëri për të vazhduar.
app-token-refused = Serveri nuk e pranon më tokenin API të kësaj llogarie. Hyni përsëri për të vazhduar.
app-google-expired = Hyrja juaj me Google skadoi. Lidhuni përsëri për të vazhduar.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Të fshihet përgjithmonë?
       *[other] Të fshihen { $n } përgjithmonë?
    }
app-delete-forever-body = Fshihen nga serveri përgjithmonë. Ky veprim nuk mund të zhbëhet.
app-delete-forever = Fshi përgjithmonë
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Ta lejoni { $name }?
app-allow-assistant-body = { $name } dëshiron të përdorë mjetet e asistentit të Nimbra-s. Mund të arrijë vetëm llogaritë që aktivizoni te Preferencat › Asistentët MCP, dhe Nimbra ju pyet para se të dërgohet çdo gjë. Posta që lexon shkon te ofruesi i atij asistenti.
app-allow-assistant = Lejo
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Ta dërgoni për { $name }?
app-assistant-send-body = { $name } e shkroi këtë mesazh nga { $account }. Dërgojeni siç është, ose redaktojeni më parë. Mund ta zhbëni edhe për disa sekonda pas dërgimit.
app-assistant-send = Dërgo
app-assistant-edit = Redakto
app-assistant-send-new = i ri
app-assistant-send-from = Nga
app-assistant-send-to = Për
app-assistant-send-cc = Cc
app-assistant-send-bcc = Bcc
app-assistant-send-subject = Subjekti
app-assistant-send-files = Skedarët
app-assistant-sending = Po dërgohet për { $name }…
app-assistant-unsent = Nuk u dërgua. Skica është ende te Skicat.
app-full-access-title = Edhe një leje
app-full-access-body = Fshirja përgjithmonë kërkon qasje të plotë të Google në postë, të cilën Nimbra nuk e kërkon derisa të duhet. Google hapet në shfletues për ta lejuar; nuk fshihet asgjë derisa ta lejoni.
app-full-access-continue = Vazhdo në shfletues
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Të zbrazet Spam?
       *[trash] Të zbrazet Koshi?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Gjithçka në Spam fshihet nga serveri përgjithmonë. Ky veprim nuk mund të zhbëhet.
           *[other] Gjithçka në Spam fshihet nga serveri përgjithmonë, në të { $n } llogaritë. Ky veprim nuk mund të zhbëhet.
        }
       *[trash] { $n ->
            [one] Gjithçka në Kosh fshihet nga serveri përgjithmonë. Ky veprim nuk mund të zhbëhet.
           *[other] Gjithçka në Kosh fshihet nga serveri përgjithmonë, në të { $n } llogaritë. Ky veprim nuk mund të zhbëhet.
        }
    }
app-empty-bin = { $bin ->
        [spam] Zbraz Spam
       *[trash] Zbraz Koshin
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Të fshihet “{ $name }”?
app-delete-folder-body = Është një dosje në serverin e kësaj llogarie: fshihet bashkë me postën që ka brenda.
app-delete-label-body = Etiketa hiqet nga Gmail. Posta ku ishte mbetet ku është.
app-delete-proton-label-body = Etiketa hiqet nga Proton Mail. Posta ku ishte mbetet ku është.
app-delete-proton-folder-body = Dosja hiqet nga Proton Mail. Posta që ka brenda mbetet te “E gjithë posta”.
app-delete-folder = Fshi dosjen
app-delete-label = Fshi etiketën
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Hiqet nga kjo llogari:
       *[other] E kanë { $n } llogari. Zgjidhni ato nga të cilat do të hiqet:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Hyni përsëri
app-status-sign-in = Hyr
app-status-microsoft-ended = Microsoft e mbylli hyrjen e kësaj llogarie. Nimbra hap Microsoft në shfletues që të hyni përsëri.
app-status-waiting-microsoft = Në pritje të Microsoft
app-status-waiting-google = Në pritje të Google
app-status-finish-in-browser = Përfundoni hyrjen në shfletues, pastaj kthehuni këtu.
app-status-google-app-password = Google nuk e pranon më fjalëkalimin e aplikacionit të kësaj llogarie. Hyni përsëri me një të ri.
app-status-jmap-password = Serveri nuk e pranon më fjalëkalimin e kësaj llogarie. Hyni përsëri, ose përdorni një fjalëkalim aplikacioni ose çelës API nëse serveri i krijon.
app-status-jmap-token = Serveri nuk e pranon më tokenin API të kësaj llogarie. Hyni përsëri me një të ri.
app-status-own-servers = Serveri i postës nuk e pranon më fjalëkalimin e kësaj llogarie. Hyni përsëri, ose përdorni një fjalëkalim aplikacioni nëse llogaria ka hyrje me dy hapa.
app-status-connect = Lidhni kutinë tuaj hyrëse
app-status-first-gmail = Shtoni Gmail me një fjalëkalim aplikacioni nga llogaria juaj Google, ose çdo adresë tjetër. Posta juaj mbetet në këtë { -device }, e enkriptuar.
app-status-add-gmail = Shto Gmail
app-status-google = Nimbra hap Google në shfletues që të hyni. Mund ta lexojë dhe arkivojë postën tuaj dhe të dërgojë atë që shkruani. Për fshirjen përgjithmonë, i kërkohet më parë leja juaj Google-it.
app-status-connect-gmail = Lidh Gmail
app-status-failed = Diçka shkoi keq
app-status-try-again = Provo përsëri
app-status-waiting-secrets = { $os ->
        [macos] Në pritje të Keychain
        [windows] Në pritje të Menaxherit të kredencialeve
       *[linux] Në pritje të unazës së çelësave
    }
app-status-fetching = Po merret kutia juaj hyrëse
app-status-few-seconds = Kjo zgjat disa sekonda.
app-welcome-private = Nimbra hyn me ofruesin tuaj. Posta juaj mbetet në këtë { -device }, e enkriptuar.
app-status-other-address = Përdor një adresë tjetër
app-google-before = Keni hyrë më parë me Google?
app-use-google-sign-in = Përdor hyrjen me Google
app-google-stuck = Keni ngecur në faqen e Google?
app-use-app-password = Përdor një fjalëkalim aplikacioni

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Njoftimet funksionojnë.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] Edhe { $n } mesazh i ri
       *[other] Edhe { $n } mesazhe të reja
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Ende pa përgjigje
app-mailbox-back-from-snooze = U kthye nga shtyrja
app-mailbox-not-checked = { $n ->
        [one] { $n } llogari nuk u kontrollua dot; po shfaqen të tjerat.
       *[other] { $n } llogari nuk u kontrolluan dot; po shfaqen të tjerat.
    }
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Skica nuk u fshi: { $error }
app-mailbox-account-offline = Ajo llogari është jashtë linje. Ndryshimi bëhet kur të kthehet.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Shtoni një llogari nga e cila të dërgohet posta, ose kopjoni raportin.
app-diagnostics-composing = Përfundoni ose mbyllni mesazhin që po shkruani, pastaj provoni përsëri.
app-diagnostics-not-opened = Mesazhi nuk u hap dot. Kopjoni raportin.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Çfarë ndodhi dhe çfarë po bënit?{"\u000A"}{"\u000A"}{"\u000A"}Raporti diagnostikues është bashkëngjitur. Nuk përmban postë, adresa ose fjalëkalime.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Sugjeron adresa, gjen njerëz në kërkim dhe shfaq fotot e tyre, nga kontaktet në këtë Mac. Asgjë nuk dërgohet askund.
app-contacts-restricted = Apple Contacts nuk është i disponueshëm në këtë Mac.
app-contacts-denied = Nimbra nuk ka leje të lexojë kontaktet tuaja. Mund ta lejoni te System Settings.
app-contacts-not-asked = Nimbra ka nevojë për lejen tuaj për të lexuar kontaktet.
app-contacts-waiting = Në pritje që macOS t’ju kërkojë qasjen.
app-contacts-not-read = Kontaktet tuaja nuk u lexuan dot.
app-contacts-reading = Po lexohen kontaktet tuaja.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Asnjë kontakt me adresë emaili në këtë Mac.
        [one] { $count } kontakt me adresë emaili.
       *[other] { $count } kontakte me adresë emaili.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = E ruajtur deri në { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Po plotësohet: { $count } bisedë deri tani
       *[other] Po plotësohet: { $count } biseda deri tani
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Po shkarkohen mesazhet: mbetet { $count } bisedë
       *[other] Po shkarkohen mesazhet: mbeten { $count } biseda
    }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = { $os ->
        [macos] Downloads
       *[other] Shkarkimet
    }

## The loading screen, while the first load waits for the server.

app-loading-slow = Serveri i postës po vonon të përgjigjet: një kuti e madhe mund të zgjasë disa minuta herën e parë. Nimbra vazhdon të provojë vetë; nuk ju duhet të bëni asgjë.
app-loading-rate-limited = Shërbimi i postës i kërkoi Nimbra-s të ngadalësojë për një çast. Vazhdon të provojë vetë; nuk ju duhet të bëni asgjë.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit). { $account } is its address.
app-cooldown-card = Sinkronizimi i { $account } u pezullua: u arrit kufiri i shërbimit të postës
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Riprovim pas { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Po riprovohet…
# The notification when that starts.
app-cooldown-title = Sinkronizimi u pezullua
app-cooldown-body = { $account } arriti kufirin e shërbimit të vet të postës. Nimbra riprovon vetë pas { $time }.
