# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Vezi
app-cancel = Anulează
app-settings-window = Setări

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra nu a putut citi datele de conectare din { -secrets }. Nu s-a șters nimic și sunteți în continuare conectat. Încercați din nou și permiteți accesul dacă { $os ->
        [linux] desktopul
       *[other] { -os }
    } vă cere.
app-keychain-waiting = { $os ->
        [linux] Desktopul
       *[other] { -os }
    } poate vă cere parola sau permisiunea, poate în spatele altei ferestre. Nimbra continuă imediat ce primește un răspuns.
app-store-unavailable = Nimbra nu a putut deschide ce păstrează pe acest { -device }. Nu s-a șters nimic. Permiteți accesul la { $os ->
        [macos] portchei
        [windows] Managerul de acreditări
       *[linux] inelul de chei
    } și redeschideți Nimbra.
app-keyring-unavailable = Nimbra nu poate păstra sau citi autentificarea dumneavoastră: inelul de chei nu a pornit. Instalați sau porniți unul care oferă Secret Service, de exemplu GNOME Keyring, KWallet sau KeePassXC, apoi încercați din nou.

## Mailbox names, as titles.

app-view-all-inboxes = Toate inboxurile
app-view-inbox = Inbox
app-view-primary = Principale
app-view-updates = Noutăți
app-view-promotions = Promoții
app-view-social = Social
app-view-starred = Cu stea
app-view-snoozed = Amânate
app-view-reminders = Mementouri
app-view-scheduled = Programate
app-view-drafts = Ciorne
app-view-sent = Trimise
app-view-done = Finalizate
app-view-all-mail = Toate mesajele
app-view-important = Importante
app-view-spam = Spam
app-view-trash = Coș de gunoi
app-view-search = Căutare
# A label whose name is not known yet.
app-view-label = Etichetă

## Search fields.

app-search-placeholder = Caută în e-mailuri
app-finder-placeholder = Caută e-mailuri, persoane și subiecte
app-palette-placeholder = Scrieți o comandă, o căsuță sau cuvinte de căutat
app-label-name = Numele etichetei

## Notices.

app-list-changed = Lista s-a schimbat între timp, așa că nu s-a făcut nimic.
# { $whose } is the account’s address.
app-other-sign-in-expired = Conectarea pentru { $whose } a expirat. Treceți la acel cont pentru a vă reconecta.
app-another-sign-in-expired = Conectarea pentru alt cont a expirat. Treceți la acel cont pentru a vă reconecta.
app-microsoft-expired = Conectarea la Microsoft a expirat. Conectați-vă din nou pentru a continua.
app-password-refused = Serverul nu mai acceptă parola acestui cont. Conectați-vă din nou pentru a continua.
app-token-refused = Serverul nu mai acceptă tokenul API al acestui cont. Conectați-vă din nou pentru a continua.
app-google-expired = Conectarea la Google a expirat. Reconectați-vă pentru a continua.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Ștergeți definitiv?
        [few] Ștergeți definitiv { $n } conversații?
       *[other] Ștergeți definitiv { $n } de conversații?
    }
app-delete-forever-body = Sunt șterse definitiv de pe server. Acțiunea nu poate fi anulată.
app-delete-forever = Șterge definitiv
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Permiteți { $name }?
app-allow-assistant-body = { $name } vrea să folosească instrumentele Nimbra pentru asistenți. Poate accesa doar conturile pe care le activați în Setări › Asistenți MCP, iar Nimbra vă întreabă înainte de a trimite orice. E-mailurile pe care le citește ajung la furnizorul acelui asistent.
app-allow-assistant = Permite
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Trimiteți pentru { $name }?
app-assistant-send-body = { $name } a scris acest mesaj de la { $account }. Trimiteți-l așa cum este sau editați-l mai întâi. După trimitere, îl mai puteți anula câteva secunde.
app-assistant-send = Trimite
app-assistant-edit = Editează
app-assistant-send-new = nou
app-assistant-send-from = De la
app-assistant-send-to = Către
app-assistant-send-cc = Cc
app-assistant-send-bcc = Bcc
app-assistant-send-subject = Subiect
app-assistant-send-files = Fișiere
app-assistant-sending = Se trimite pentru { $name }…
app-assistant-unsent = Nu a fost trimis. Ciorna este încă în Ciorne.
app-full-access-title = Încă o permisiune
app-full-access-body = Ștergerea definitivă necesită acces complet la e-mail de la Google, pe care Nimbra nu îl cere decât când e nevoie. Google se deschide în browser pentru a-l permite; nu se șterge nimic până nu o faceți.
app-full-access-continue = Continuă în browser
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Goliți Spam?
       *[trash] Goliți coșul de gunoi?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Tot ce este în Spam se șterge definitiv de pe server. Acțiunea nu poate fi anulată.
            [few] Tot ce este în Spam se șterge definitiv de pe server, în toate cele { $n } conturi. Acțiunea nu poate fi anulată.
           *[other] Tot ce este în Spam se șterge definitiv de pe server, în toate cele { $n } de conturi. Acțiunea nu poate fi anulată.
        }
       *[trash] { $n ->
            [one] Tot ce este în coșul de gunoi se șterge definitiv de pe server. Acțiunea nu poate fi anulată.
            [few] Tot ce este în coșul de gunoi se șterge definitiv de pe server, în toate cele { $n } conturi. Acțiunea nu poate fi anulată.
           *[other] Tot ce este în coșul de gunoi se șterge definitiv de pe server, în toate cele { $n } de conturi. Acțiunea nu poate fi anulată.
        }
    }
app-empty-bin = { $bin ->
        [spam] Golește Spam
       *[trash] Golește coșul de gunoi
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Ștergeți „{ $name }”?
app-delete-folder-body = Este un dosar de pe serverul acestui cont: se șterge împreună cu mesajele din el.
app-delete-label-body = Eticheta este eliminată din Gmail. Mesajele care o aveau rămân unde sunt.
app-delete-proton-label-body = Eticheta este eliminată din Proton Mail. Mesajele care o aveau rămân unde sunt.
app-delete-proton-folder-body = Dosarul este eliminat din Proton Mail. Mesajele din el rămân în „Toate mesajele”.
app-delete-folder = Șterge dosarul
app-delete-label = Șterge eticheta
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Este eliminată din acest cont:
        [few] { $n } conturi o au. Alegeți din care să fie eliminată:
       *[other] { $n } de conturi o au. Alegeți din care să fie eliminată:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Conectați-vă din nou
app-status-sign-in = Conectare
app-status-microsoft-ended = Microsoft a încheiat conectarea acestui cont. Nimbra deschide Microsoft în browser pentru reconectare.
app-status-waiting-microsoft = Se așteaptă Microsoft
app-status-waiting-google = Se așteaptă Google
app-status-finish-in-browser = Finalizați conectarea în browser, apoi reveniți aici.
app-status-google-app-password = Google nu mai acceptă parola de aplicație a acestui cont. Conectați-vă din nou cu una nouă.
app-status-jmap-password = Serverul nu mai acceptă parola acestui cont. Conectați-vă din nou sau folosiți o parolă de aplicație ori o cheie API, dacă serverul le oferă.
app-status-jmap-token = Serverul nu mai acceptă tokenul API al acestui cont. Conectați-vă din nou cu unul nou.
app-status-own-servers = Serverul de e-mail nu mai acceptă parola acestui cont. Conectați-vă din nou sau folosiți o parolă de aplicație, dacă contul are conectare în doi pași.
app-status-connect = Conectați inboxul
app-status-first-gmail = Adăugați Gmail cu o parolă de aplicație din contul Google, sau orice altă adresă. E-mailurile rămân pe acest { -device }, criptate.
app-status-add-gmail = Adaugă Gmail
app-status-google = Nimbra deschide Google în browser pentru conectare. Poate citi și arhiva e-mailurile și poate trimite ce scrieți. Pentru ștergerea definitivă, Google vă cere mai întâi permisiunea.
app-status-connect-gmail = Conectează Gmail
app-status-failed = Ceva nu a mers bine
app-status-try-again = Încearcă din nou
app-status-waiting-secrets = { $os ->
        [macos] Se așteaptă portcheiul
        [windows] Se așteaptă Managerul de acreditări
       *[linux] Se așteaptă inelul de chei
    }
app-status-fetching = Se descarcă inboxul
app-status-few-seconds = Durează câteva secunde.
app-welcome-private = Nimbra se conectează prin furnizorul dvs. E-mailurile rămân pe acest { -device }, criptate.
app-status-other-address = Folosiți altă adresă
app-google-before = V-ați conectat înainte cu Google?
app-use-google-sign-in = Folosiți conectarea cu Google
app-google-stuck = Blocat pe pagina Google?
app-use-app-password = Folosiți o parolă de aplicație

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Notificările funcționează.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] Încă { $n } mesaj nou
        [few] Încă { $n } mesaje noi
       *[other] Încă { $n } de mesaje noi
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Încă niciun răspuns
app-mailbox-back-from-snooze = Revenită după amânare
app-mailbox-not-checked = { $n ->
        [one] { $n } cont nu a putut fi verificat; se afișează restul.
        [few] { $n } conturi nu au putut fi verificate; se afișează restul.
       *[other] { $n } de conturi nu au putut fi verificate; se afișează restul.
    }
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Ciorna nu a fost ștearsă: { $error }
app-mailbox-account-offline = Contul este offline. Modificarea se face când revine.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Adăugați un cont din care să trimiteți sau copiați raportul.
app-diagnostics-composing = Terminați sau închideți mesajul pe care îl scrieți, apoi încercați din nou.
app-diagnostics-not-opened = Mesajul nu a putut fi deschis. Copiați raportul.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Ce s-a întâmplat și ce făceați?{"\u000A"}{"\u000A"}{"\u000A"}Raportul de diagnosticare este atașat. Nu conține e-mailuri, adrese sau parole.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Sugerează adrese, găsește persoane în căutare și le afișează pozele, din contactele de pe acest Mac. Nu se trimite nimic nicăieri.
app-contacts-restricted = Aplicația Contacte nu este disponibilă pe acest Mac.
app-contacts-denied = Nimbra nu are voie să citească contactele. Puteți permite asta în Configurări sistem.
app-contacts-not-asked = Nimbra are nevoie de permisiunea dvs. pentru a citi contactele.
app-contacts-waiting = Se așteaptă ca macOS să vă ceară accesul.
app-contacts-not-read = Contactele nu au putut fi citite.
app-contacts-reading = Se citesc contactele.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Niciun contact cu adresă de e-mail pe acest Mac.
        [one] { $count } contact cu adresă de e-mail.
        [few] { $count } contacte cu adresă de e-mail.
       *[other] { $count } de contacte cu adresă de e-mail.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Păstrate până în { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Se completează: { $count } conversație până acum
        [few] Se completează: { $count } conversații până acum
       *[other] Se completează: { $count } de conversații până acum
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Se descarcă mesajele: a mai rămas { $count } conversație
        [few] Se descarcă mesajele: au mai rămas { $count } conversații
       *[other] Se descarcă mesajele: au mai rămas { $count } de conversații
    }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Descărcări

## The loading screen, while the first load waits for the server.

app-loading-slow = Serverul de e-mail răspunde greu: o căsuță mare poate dura câteva minute prima dată. Nimbra reîncearcă singură; nu trebuie să faceți nimic.
app-loading-rate-limited = Serviciul de e-mail a cerut o scurtă pauză. Nimbra reîncearcă singură; nu trebuie să faceți nimic.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit). { $account } is its address.
app-cooldown-card = Sincronizare întreruptă pentru { $account }: limita serviciului de e-mail a fost atinsă
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Reîncercare în { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Se reîncearcă…
# The notification when that starts.
app-cooldown-title = Sincronizare întreruptă
app-cooldown-body = { $account } a atins limita serviciului său de e-mail. Nimbra reîncearcă singură în { $time }.
