# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Vis
app-cancel = Avbryt
app-settings-window = Innstillinger

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra kunne ikke lese påloggingen din fra { -secrets }. Ingenting ble slettet, og du er fortsatt pålogget. Prøv igjen, og gi tilgang hvis { $os ->
        [linux] skrivebordet
       *[other] { -os }
    } spør.
app-keychain-waiting = { $os ->
        [linux] Skrivebordet
       *[other] { -os }
    } ber kanskje om passordet ditt eller om tillatelse, kanskje bak et annet vindu. Nimbra fortsetter så snart den har fått svar.
app-store-unavailable = Nimbra kunne ikke åpne det som er lagret på denne { -device }. Ingenting ble slettet. Gi tilgang til { $os ->
        [macos] nøkkelringen
        [windows] Legitimasjonsbehandling
       *[linux] nøkkelringen
    } og åpne Nimbra på nytt.
app-keyring-unavailable = Nimbra kan ikke lagre eller lese påloggingen din: nøkkelringen startet ikke. Installer eller start en som tilbyr Secret Service, for eksempel GNOME Keyring, KWallet eller KeePassXC, og prøv igjen.

## Mailbox names, as titles.

app-view-all-inboxes = Alle innbokser
app-view-inbox = Innboks
app-view-primary = Primær
app-view-updates = Oppdateringer
app-view-promotions = Kampanjer
app-view-social = Sosialt
app-view-starred = Stjernemerket
app-view-snoozed = Slumret
app-view-reminders = Påminnelser
app-view-scheduled = Planlagt
app-view-drafts = Utkast
app-view-sent = Sendt
app-view-done = Ferdig
app-view-all-mail = All e-post
app-view-important = Viktig
app-view-spam = Søppelpost
app-view-trash = Papirkurv
app-view-search = Søk
# A label whose name is not known yet.
app-view-label = Etikett

## Search fields.

app-search-placeholder = Søk i e-post
app-finder-placeholder = Søk i e-post, personer og emner
app-palette-placeholder = Skriv en kommando, en postboks eller ord å søke etter
app-label-name = Etikettnavn

## Notices.

app-list-changed = Listen endret seg i mellomtiden, så ingenting ble gjort.
# { $whose } is the account’s address.
app-other-sign-in-expired = Påloggingen for { $whose } er utløpt. Bytt til den for å koble til igjen.
app-another-sign-in-expired = Påloggingen for en annen konto er utløpt. Bytt til den for å koble til igjen.
app-microsoft-expired = Microsoft-påloggingen din er utløpt. Logg på igjen for å fortsette.
app-password-refused = Tjeneren godtar ikke lenger passordet til denne kontoen. Logg på igjen for å fortsette.
app-token-refused = Tjeneren godtar ikke lenger API-tokenet til denne kontoen. Logg på igjen for å fortsette.
app-google-expired = Google-påloggingen din er utløpt. Koble til igjen for å fortsette.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Vil du slette permanent?
       *[other] Vil du slette { $n } permanent?
    }
app-delete-forever-body = De slettes fra tjeneren for godt. Dette kan ikke angres.
app-delete-forever = Slett permanent
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Tillat { $name }?
app-allow-assistant-body = { $name } vil bruke Nimbras assistentverktøy. Den når bare kontoene du slår på i Innstillinger › Assistenter MCP, og Nimbra spør deg før noe sendes. E-post den leser, går til assistentens leverandør.
app-allow-assistant = Tillat
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Sende for { $name }?
app-assistant-send-body = { $name } skrev denne meldingen fra { $account }. Send den som den er, eller rediger den først. Du kan fortsatt angre i noen sekunder etter at den er sendt.
app-assistant-send = Send
app-assistant-edit = Rediger
app-assistant-send-new = ny
app-assistant-send-from = Fra
app-assistant-send-to = Til
app-assistant-send-cc = Kopi
app-assistant-send-bcc = Blindkopi
app-assistant-send-subject = Emne
app-assistant-send-files = Filer
app-assistant-sending = Sender for { $name }…
app-assistant-unsent = Ikke sendt. Utkastet ligger fortsatt i Utkast.
app-full-access-title = Én tillatelse til
app-full-access-body = Permanent sletting krever full e-posttilgang fra Google, som Nimbra ikke ber om før det trengs. Google åpnes i nettleseren slik at du kan gi tillatelse; ingenting slettes før du gjør det.
app-full-access-continue = Fortsett i nettleseren
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Vil du tømme Søppelpost?
       *[trash] Vil du tømme Papirkurv?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Alt i Søppelpost slettes fra tjeneren for godt. Dette kan ikke angres.
           *[other] Alt i Søppelpost slettes fra tjeneren for godt, i alle { $n } kontoene. Dette kan ikke angres.
        }
       *[trash] { $n ->
            [one] Alt i Papirkurv slettes fra tjeneren for godt. Dette kan ikke angres.
           *[other] Alt i Papirkurv slettes fra tjeneren for godt, i alle { $n } kontoene. Dette kan ikke angres.
        }
    }
app-empty-bin = { $bin ->
        [spam] Tøm Søppelpost
       *[trash] Tøm Papirkurv
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Vil du slette «{ $name }»?
app-delete-folder-body = Det er en mappe på tjeneren til denne kontoen: den slettes sammen med e-posten i den.
app-delete-label-body = Etiketten fjernes fra Gmail. E-posten den var på, blir der den er.
app-delete-proton-label-body = Etiketten fjernes fra Proton Mail. E-posten den var på, blir der den er.
app-delete-proton-folder-body = Mappen fjernes fra Proton Mail. E-posten i den blir liggende i «All e-post».
app-delete-folder = Slett mappe
app-delete-label = Slett etikett
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Den fjernes fra denne kontoen:
       *[other] { $n } kontoer har den. Velg hvilke den skal fjernes fra:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Logg på igjen
app-status-sign-in = Logg på
app-status-microsoft-ended = Microsoft avsluttet påloggingen for denne kontoen. Nimbra åpner Microsoft i nettleseren så du kan logge på igjen.
app-status-waiting-microsoft = Venter på Microsoft
app-status-waiting-google = Venter på Google
app-status-finish-in-browser = Fullfør påloggingen i nettleseren, og kom så tilbake hit.
app-status-google-app-password = Google godtar ikke lenger app-passordet til denne kontoen. Logg på igjen med et nytt.
app-status-jmap-password = Tjeneren godtar ikke lenger passordet til denne kontoen. Logg på igjen, eller bruk et app-passord eller en API-nøkkel hvis tjeneren lager det.
app-status-jmap-token = Tjeneren godtar ikke lenger API-tokenet til denne kontoen. Logg på igjen med et nytt.
app-status-own-servers = E-posttjeneren godtar ikke lenger passordet til denne kontoen. Logg på igjen, eller bruk et app-passord hvis kontoen har totrinnspålogging.
app-status-connect = Koble til innboksen din
app-status-first-gmail = Legg til Gmail med et app-passord fra Google-kontoen din, eller en hvilken som helst annen adresse. E-posten din blir på denne { -device }, kryptert.
app-status-add-gmail = Legg til Gmail
app-status-google = Nimbra åpner Google i nettleseren for pålogging. Den kan lese og arkivere e-posten din og sende det du skriver. Før e-post slettes permanent, ber Google deg om tillatelse.
app-status-connect-gmail = Koble til Gmail
app-status-failed = Noe gikk galt
app-status-try-again = Prøv igjen
app-status-waiting-secrets = { $os ->
        [macos] Venter på nøkkelringen
        [windows] Venter på Legitimasjonsbehandling
       *[linux] Venter på nøkkelringen
    }
app-status-fetching = Henter innboksen din
app-status-few-seconds = Dette tar noen sekunder.
app-welcome-private = Nimbra logger på hos leverandøren din. E-posten din blir på denne { -device }, kryptert.
app-status-other-address = Bruk en annen adresse
app-google-before = Logget på med Google før?
app-use-google-sign-in = Bruk Google-pålogging
app-google-stuck = Står du fast på Googles side?
app-use-app-password = Bruk et app-passord

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Varslinger fungerer.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] { $n } ny melding til
       *[other] { $n } nye meldinger til
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Ingen svar ennå
app-mailbox-back-from-snooze = Tilbake fra slumring
app-mailbox-not-checked = { $n ->
        [one] { $n } konto kunne ikke sjekkes; viser resten.
       *[other] { $n } kontoer kunne ikke sjekkes; viser resten.
    }
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Utkastet ble ikke slettet: { $error }
app-mailbox-account-offline = Den kontoen er frakoblet. Endringen gjøres når den er tilbake.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Legg til en konto å sende e-post fra, eller kopier rapporten i stedet.
app-diagnostics-composing = Fullfør eller lukk meldingen du skriver, og prøv så igjen.
app-diagnostics-not-opened = Meldingen kunne ikke åpnes. Kopier rapporten i stedet.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Hva skjedde, og hva holdt du på med?{"\u000A"}{"\u000A"}{"\u000A"}Diagnoserapporten er lagt ved. Den inneholder ingen e-post, adresser eller passord.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Foreslår adresser, finner personer i søk og viser bildene deres, fra kontaktene på denne Macen. Ingenting sendes noe sted.
app-contacts-restricted = Apple Kontakter er ikke tilgjengelig på denne Macen.
app-contacts-denied = Nimbra har ikke lov til å lese kontaktene dine. Du kan gi tillatelse i Systeminnstillinger.
app-contacts-not-asked = Nimbra trenger tillatelsen din for å lese kontaktene dine.
app-contacts-waiting = Venter på at macOS skal be deg om tilgang.
app-contacts-not-read = Kontaktene dine kunne ikke leses.
app-contacts-reading = Leser kontaktene dine.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Ingen kontakter med e-postadresse på denne Macen.
        [one] { $count } kontakt med e-postadresse.
       *[other] { $count } kontakter med e-postadresse.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Lagret til og med { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Fyller på: { $count } samtale så langt
       *[other] Fyller på: { $count } samtaler så langt
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Laster ned meldinger: { $count } samtale igjen
       *[other] Laster ned meldinger: { $count } samtaler igjen
    }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Nedlastinger

## The loading screen, while the first load waits for the server.

app-loading-slow = E-posttjeneren bruker litt tid på å svare: en stor postboks kan ta noen minutter første gang. Nimbra fortsetter å prøve av seg selv; du trenger ikke gjøre noe.
app-loading-rate-limited = E-posttjenesten ba Nimbra om å roe ned et øyeblikk. Den fortsetter å prøve av seg selv; du trenger ikke gjøre noe.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit). { $account } is its address.
app-cooldown-card = Synkronisering satt på pause for { $account }: grensen til e-posttjenesten er nådd
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Prøver igjen om { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Prøver igjen…
# The notification when that starts.
app-cooldown-title = Synkronisering satt på pause
app-cooldown-body = { $account } har nådd grensen til e-posttjenesten sin. Nimbra prøver igjen av seg selv om { $time }.
