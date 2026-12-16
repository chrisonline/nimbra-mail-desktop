# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Zobrazit
app-cancel = Zrušit
app-settings-window = Nastavení

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra nemohla načíst tvé přihlášení { $os ->
        [macos] z Klíčenky
        [windows] ze Správce pověření Windows
       *[linux] z přihlašovací klíčenky
    }. Nic nebylo smazáno a přihlášení zůstává. Zkus to znovu a povol přístup, pokud se { $os ->
        [linux] tvé prostředí
       *[other] { -os }
    } zeptá.
app-keychain-waiting = { $os ->
        [linux] Tvé prostředí
       *[other] { -os }
    } možná žádá o heslo nebo o povolení, třeba za jiným oknem. Nimbra bude pokračovat, jakmile dostane odpověď.
app-store-unavailable = Nimbra nemohla otevřít data uložená na { $os ->
        [macos] tomto Macu
        [windows] tomto PC
       *[linux] tomto počítači
    }. Nic nebylo smazáno. Povol přístup { $os ->
        [macos] ke Klíčence
        [windows] ke Správci pověření
       *[linux] ke klíčence
    } a znovu otevři Nimbru.
app-keyring-unavailable = Nimbra nemůže uložit ani přečíst tvé přihlášení: klíčenka se nespustila. Nainstaluj nebo spusť takovou, která nabízí Secret Service, třeba GNOME Keyring, KWallet nebo KeePassXC, a zkus to znovu.

## Mailbox names, as titles.

app-view-all-inboxes = Všechny doručené
app-view-inbox = Doručená pošta
app-view-primary = Primární
app-view-updates = Aktualizace
app-view-promotions = Promo akce
app-view-social = Sociální sítě
app-view-starred = S hvězdičkou
app-view-snoozed = Odložené
app-view-reminders = Připomenutí
app-view-scheduled = Naplánované
app-view-drafts = Koncepty
app-view-sent = Odeslané
app-view-done = Hotovo
app-view-all-mail = Všechny zprávy
app-view-important = Důležité
app-view-spam = Spam
app-view-trash = Koš
app-view-search = Hledání
# A label whose name is not known yet.
app-view-label = Štítek

## Search fields.

app-search-placeholder = Hledat v poště
app-finder-placeholder = Hledat poštu, lidi a předměty
app-palette-placeholder = Zadej příkaz, schránku nebo slova k vyhledání
app-label-name = Název štítku

## Notices.

app-list-changed = Seznam se mezitím změnil, takže se nic neprovedlo.
# { $whose } is the account’s address.
app-other-sign-in-expired = Přihlášení k účtu { $whose } vypršelo. Přepni se na něj a připoj se znovu.
app-another-sign-in-expired = Přihlášení k jinému účtu vypršelo. Přepni se na něj a připoj se znovu.
app-microsoft-expired = Tvé přihlášení k Microsoftu vypršelo. Pokračuj novým přihlášením.
app-password-refused = Server přestal přijímat heslo tohoto účtu. Pokračuj novým přihlášením.
app-token-refused = Server přestal přijímat token API tohoto účtu. Pokračuj novým přihlášením.
app-google-expired = Tvé přihlášení ke Googlu vypršelo. Pokračuj novým připojením.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Smazat navždy?
        [few] Smazat { $n } navždy?
        [many] Smazat { $n } navždy?
       *[other] Smazat { $n } navždy?
    }
app-delete-forever-body = Ze serveru se smažou natrvalo. Tuto akci nelze vrátit.
app-delete-forever = Smazat navždy
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Povolit aplikaci { $name }?
app-allow-assistant-body = Aplikace { $name } chce používat asistentské nástroje Nimbry. Dostane se jen k účtům, které zapneš v Nastavení › Asistenti MCP, a Nimbra se tě zeptá, než se cokoli odešle. Pošta, kterou přečte, putuje k poskytovateli daného asistenta.
app-allow-assistant = Povolit
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Odeslat zprávu od asistenta { $name }?
app-assistant-send-body = Asistent { $name } napsal tuto zprávu z účtu { $account }. Odešli ji tak, jak je, nebo ji nejdřív uprav. Ještě pár sekund po odeslání to můžeš vrátit zpět.
app-assistant-send = Odeslat
app-assistant-edit = Upravit
app-assistant-send-new = nový
app-assistant-send-from = Od
app-assistant-send-to = Komu
app-assistant-send-cc = Kopie
app-assistant-send-bcc = Skrytá kopie
app-assistant-send-subject = Předmět
app-assistant-send-files = Soubory
app-assistant-sending = Odesílání zprávy od asistenta { $name }…
app-assistant-unsent = Neodesláno. Koncept zůstává v Konceptech.
app-full-access-title = Ještě jedno oprávnění
app-full-access-body = Trvalé mazání vyžaduje plný přístup k poště Google, o který Nimbra nežádá, dokud není potřeba. Google se otevře v prohlížeči, kde ho povolíš; do té doby se nic nesmaže.
app-full-access-continue = Pokračovat v prohlížeči
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Vysypat spam?
       *[trash] Vysypat koš?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Vše ve spamu se ze serveru smaže natrvalo. Tuto akci nelze vrátit.
            [few] Vše ve spamu se ze serveru smaže natrvalo, ve všech { $n } účtech. Tuto akci nelze vrátit.
            [many] Vše ve spamu se ze serveru smaže natrvalo, ve všech { $n } účtech. Tuto akci nelze vrátit.
           *[other] Vše ve spamu se ze serveru smaže natrvalo, ve všech { $n } účtech. Tuto akci nelze vrátit.
        }
       *[trash] { $n ->
            [one] Vše v koši se ze serveru smaže natrvalo. Tuto akci nelze vrátit.
            [few] Vše v koši se ze serveru smaže natrvalo, ve všech { $n } účtech. Tuto akci nelze vrátit.
            [many] Vše v koši se ze serveru smaže natrvalo, ve všech { $n } účtech. Tuto akci nelze vrátit.
           *[other] Vše v koši se ze serveru smaže natrvalo, ve všech { $n } účtech. Tuto akci nelze vrátit.
        }
    }
app-empty-bin = { $bin ->
        [spam] Vysypat spam
       *[trash] Vysypat koš
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Smazat „{ $name }“?
app-delete-folder-body = Je to složka na serveru tohoto účtu: smaže se i s poštou, která v ní je.
app-delete-label-body = Štítek se z Gmailu odstraní. Pošta, která ho měla, zůstane, kde je.
app-delete-proton-label-body = Štítek se z Proton Mailu odstraní. Pošta, která ho měla, zůstane, kde je.
app-delete-proton-folder-body = Složka se z Proton Mailu odstraní. Pošta, která v ní je, zůstane ve složce „Všechny zprávy“.
app-delete-folder = Smazat složku
app-delete-label = Smazat štítek
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Odstraní se z tohoto účtu:
        [few] Mají ho { $n } účty. Vyber, ze kterých ho odstranit:
        [many] Má ho { $n } účtu. Vyber, ze kterých ho odstranit:
       *[other] Má ho { $n } účtů. Vyber, ze kterých ho odstranit:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Přihlásit se znovu
app-status-sign-in = Přihlásit se
app-status-microsoft-ended = Microsoft ukončil přihlášení tohoto účtu. Nimbra otevře Microsoft v prohlížeči, kde se znovu přihlásíš.
app-status-waiting-microsoft = Čekání na Microsoft
app-status-waiting-google = Čekání na Google
app-status-finish-in-browser = Dokonči přihlášení v prohlížeči a pak se sem vrať.
app-status-google-app-password = Google přestal přijímat heslo aplikace tohoto účtu. Přihlas se znovu s novým.
app-status-jmap-password = Server přestal přijímat heslo tohoto účtu. Přihlas se znovu, nebo použij heslo aplikace či klíč API, pokud je server vydává.
app-status-jmap-token = Server přestal přijímat token API tohoto účtu. Přihlas se znovu s novým.
app-status-own-servers = Poštovní server přestal přijímat heslo tohoto účtu. Přihlas se znovu, nebo použij heslo aplikace, pokud má účet dvoufázové přihlášení.
app-status-connect = Připoj svou schránku
app-status-first-gmail = Přidej Gmail s heslem aplikace ze svého účtu Google, nebo jakoukoli jinou adresu. Tvá pošta zůstane zašifrovaná na { $os ->
        [macos] tomto Macu
        [windows] tomto PC
       *[linux] tomto počítači
    }.
app-status-add-gmail = Přidat Gmail
app-status-google = Nimbra otevře Google v prohlížeči, kde se přihlásíš. Může číst a archivovat tvou poštu a odesílat, co napíšeš. Než něco smaže navždy, požádá Google o tvé svolení.
app-status-connect-gmail = Připojit Gmail
app-status-failed = Něco se pokazilo
app-status-try-again = Zkusit znovu
app-status-waiting-secrets = { $os ->
        [macos] Čekání na Klíčenku
        [windows] Čekání na Správce pověření
       *[linux] Čekání na klíčenku
    }
app-status-fetching = Načítání doručené pošty
app-status-few-seconds = Potrvá to pár sekund.
app-welcome-private = Nimbra se přihlásí u tvého poskytovatele. Tvá pošta zůstane zašifrovaná na { $os ->
        [macos] tomto Macu
        [windows] tomto PC
       *[linux] tomto počítači
    }.
app-status-other-address = Použít jinou adresu
app-google-before = Dříve přihlášení přes Google?
app-use-google-sign-in = Použít přihlášení přes Google
app-google-stuck = Nejde to na stránce Googlu dál?
app-use-app-password = Použít heslo aplikace

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Oznámení fungují.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] { $n } další nová zpráva
        [few] { $n } další nové zprávy
        [many] { $n } další nové zprávy
       *[other] { $n } dalších nových zpráv
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Zatím bez odpovědi
app-mailbox-back-from-snooze = Zpět z odložení
app-mailbox-not-checked = { $n ->
        [one] { $n } účet nešlo zkontrolovat; zobrazují se ostatní.
        [few] { $n } účty nešlo zkontrolovat; zobrazují se ostatní.
        [many] { $n } účtu nešlo zkontrolovat; zobrazují se ostatní.
       *[other] { $n } účtů nešlo zkontrolovat; zobrazují se ostatní.
    }
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Koncept nebyl smazán: { $error }
app-mailbox-account-offline = Tento účet je offline. Změna se provede, až bude zpět.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Přidej účet, ze kterého půjde poslat e-mail, nebo místo toho zkopíruj zprávu.
app-diagnostics-composing = Dokonči nebo zavři rozepsanou zprávu a zkus to znovu.
app-diagnostics-not-opened = E-mail nešlo otevřít. Místo toho zkopíruj zprávu.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Co se stalo a co tomu předcházelo?{"\u000A"}{"\u000A"}{"\u000A"}Diagnostická zpráva je v příloze. Neobsahuje žádnou poštu, adresy ani hesla.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Navrhuje adresy, hledá lidi a zobrazuje jejich fotky z kontaktů na tomto Macu. Nic se nikam neposílá.
app-contacts-restricted = Kontakty Apple nejsou na tomto Macu k dispozici.
app-contacts-denied = Nimbra nemá povolení číst tvé kontakty. Můžeš ho povolit v Nastavení systému.
app-contacts-not-asked = Nimbra potřebuje tvé svolení ke čtení kontaktů.
app-contacts-waiting = Čekání, až tě macOS požádá o přístup.
app-contacts-not-read = Tvé kontakty nešlo načíst.
app-contacts-reading = Načítání kontaktů.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Na tomto Macu nejsou žádné kontakty s e-mailovou adresou.
        [one] { $count } kontakt s e-mailovou adresou.
        [few] { $count } kontakty s e-mailovou adresou.
        [many] { $count } kontaktu s e-mailovou adresou.
       *[other] { $count } kontaktů s e-mailovou adresou.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Uloženo až do: { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Doplňování: zatím { $count } konverzace
        [few] Doplňování: zatím { $count } konverzace
        [many] Doplňování: zatím { $count } konverzace
       *[other] Doplňování: zatím { $count } konverzací
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Stahování zpráv: zbývá { $count } konverzace
        [few] Stahování zpráv: zbývají { $count } konverzace
        [many] Stahování zpráv: zbývá { $count } konverzace
       *[other] Stahování zpráv: zbývá { $count } konverzací
    }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Stažené soubory

## The loading screen, while the first load waits for the server.

app-loading-slow = Poštovnímu serveru odpověď chvíli trvá: velká schránka se může poprvé načítat i několik minut. Nimbra to sama zkouší dál; od tebe není nic potřeba.
app-loading-rate-limited = Poštovní služba požádala Nimbru, aby na chvíli zpomalila. Sama to zkouší dál; od tebe není nic potřeba.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit). { $account } is its address.
app-cooldown-card = Synchronizace účtu { $account } pozastavena: dosažen limit poštovní služby
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Další pokus za { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Zkouším znovu…
# The notification when that starts.
app-cooldown-title = Synchronizace pozastavena
app-cooldown-body = Účet { $account } dosáhl limitu své poštovní služby. Nimbra to sama zkusí znovu za { $time }.
