# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Näytä
app-cancel = Peruuta
app-settings-window = Asetukset

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra ei voinut lukea kirjautumistasi { -secrets }. Mitään ei poistettu, ja olet yhä kirjautuneena. Yritä uudelleen ja salli pääsy, jos { $os ->
        [linux] työpöytäsi
       *[other] { -os }
    } kysyy.
app-keychain-waiting = { $os ->
        [linux] Työpöytäsi
       *[other] { -os }
    } saattaa kysyä salasanaasi tai lupaa, ehkä toisen ikkunan takana. Nimbra jatkaa heti, kun se saa vastauksen.
app-store-unavailable = Nimbra ei voinut avata tietoja, joita se säilyttää tässä { -device }. Mitään ei poistettu. Salli pääsy { $os ->
        [macos] Avainnippuun
        [windows] Tunnistetietojen hallintaan
       *[linux] avainnippuun
    } ja avaa Nimbra uudelleen.
app-keyring-unavailable = Nimbra ei voi tallentaa eikä lukea kirjautumistasi: avainnippu ei käynnistynyt. Asenna tai käynnistä sellainen, joka tarjoaa Secret Servicen, kuten GNOME Keyring, KWallet tai KeePassXC, ja yritä uudelleen.

## Mailbox names, as titles.

app-view-all-inboxes = Kaikki saapuneet
app-view-inbox = Saapuneet
app-view-primary = Ensisijainen
app-view-updates = Päivitykset
app-view-promotions = Tarjoukset
app-view-social = Sosiaalinen
app-view-starred = Tähdelliset
app-view-snoozed = Torkutetut
app-view-reminders = Muistutukset
app-view-scheduled = Ajastetut
app-view-drafts = Luonnokset
app-view-sent = Lähetetyt
app-view-done = Valmiit
app-view-all-mail = Kaikki viestit
app-view-important = Tärkeät
app-view-spam = Roskaposti
app-view-trash = Roskakori
app-view-search = Haku
# A label whose name is not known yet.
app-view-label = Tunniste

## Search fields.

app-search-placeholder = Hae viesteistä
app-finder-placeholder = Hae viesteistä, henkilöistä ja aiheista
app-palette-placeholder = Kirjoita komento, postilaatikko tai hakusanoja
app-label-name = Tunnisteen nimi

## Notices.

app-list-changed = Lista muuttui sillä välin, joten mitään ei tehty.
# { $whose } is the account’s address.
app-other-sign-in-expired = Tilin { $whose } kirjautuminen vanheni. Vaihda siihen, niin voit yhdistää uudelleen.
app-another-sign-in-expired = Toisen tilin kirjautuminen vanheni. Vaihda siihen, niin voit yhdistää uudelleen.
app-microsoft-expired = Microsoft-kirjautumisesi vanheni. Kirjaudu uudelleen jatkaaksesi.
app-password-refused = Palvelin ei enää hyväksy tämän tilin salasanaa. Kirjaudu uudelleen jatkaaksesi.
app-token-refused = Palvelin ei enää hyväksy tämän tilin API-tunnusta. Kirjaudu uudelleen jatkaaksesi.
app-google-expired = Google-kirjautumisesi vanheni. Yhdistä uudelleen jatkaaksesi.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Poistetaanko pysyvästi?
       *[other] Poistetaanko { $n } pysyvästi?
    }
app-delete-forever-body = Ne poistetaan palvelimelta lopullisesti. Tätä ei voi kumota.
app-delete-forever = Poista pysyvästi
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Sallitaanko { $name }?
app-allow-assistant-body = { $name } haluaa käyttää Nimbran avustajatyökaluja. Se pääsee vain tileille, jotka otat käyttöön kohdassa Asetukset › Avustajat MCP, ja Nimbra kysyy sinulta ennen kuin mitään lähetetään. Sen lukemat viestit menevät avustajan palveluntarjoajalle.
app-allow-assistant = Salli
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Lähetetäänkö { $name } -avustajan viesti?
app-assistant-send-body = { $name } kirjoitti tämän viestin osoitteesta { $account }. Lähetä se sellaisenaan tai muokkaa sitä ensin. Voit vielä kumota muutaman sekunnin ajan lähettämisen jälkeen.
app-assistant-send = Lähetä
app-assistant-edit = Muokkaa
app-assistant-send-new = uusi
app-assistant-send-from = Lähettäjä
app-assistant-send-to = Vastaanottaja
app-assistant-send-cc = Kopio
app-assistant-send-bcc = Piilokopio
app-assistant-send-subject = Aihe
app-assistant-send-files = Tiedostot
app-assistant-sending = Lähetetään { $name } -avustajan viestiä…
app-assistant-unsent = Ei lähetetty. Luonnos on yhä Luonnoksissa.
app-full-access-title = Vielä yksi lupa
app-full-access-body = Pysyvä poistaminen vaatii Googlen täyden pääsyn sähköpostiin, jota Nimbra ei pyydä ennen kuin sitä tarvitaan. Google avautuu selaimessa luvan antamista varten. Mitään ei poisteta ennen kuin annat sen.
app-full-access-continue = Jatka selaimessa
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Tyhjennetäänkö roskaposti?
       *[trash] Tyhjennetäänkö roskakori?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Kaikki roskapostin viestit poistetaan palvelimelta lopullisesti. Tätä ei voi kumota.
           *[other] Kaikki roskapostin viestit poistetaan palvelimelta lopullisesti kaikilta { $n } tililtä. Tätä ei voi kumota.
        }
       *[trash] { $n ->
            [one] Kaikki roskakorin viestit poistetaan palvelimelta lopullisesti. Tätä ei voi kumota.
           *[other] Kaikki roskakorin viestit poistetaan palvelimelta lopullisesti kaikilta { $n } tililtä. Tätä ei voi kumota.
        }
    }
app-empty-bin = { $bin ->
        [spam] Tyhjennä roskaposti
       *[trash] Tyhjennä roskakori
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Poistetaanko ”{ $name }”?
app-delete-folder-body = Se on kansio tämän tilin palvelimella: se poistetaan sisältämineen viesteineen.
app-delete-label-body = Tunniste poistetaan Gmailista. Viestit, joissa se oli, pysyvät paikallaan.
app-delete-proton-label-body = Tunniste poistetaan Proton Mailista. Viestit, joissa se oli, pysyvät paikallaan.
app-delete-proton-folder-body = Kansio poistetaan Proton Mailista. Sen viestit jäävät kansioon ”Kaikki viestit”.
app-delete-folder = Poista kansio
app-delete-label = Poista tunniste
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Se poistetaan tältä tililtä:
       *[other] Se on { $n } tilillä. Valitse, miltä tileiltä se poistetaan:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Kirjaudu uudelleen
app-status-sign-in = Kirjaudu sisään
app-status-microsoft-ended = Microsoft päätti tämän tilin kirjautumisen. Nimbra avaa Microsoftin selaimessa, jotta voit kirjautua uudelleen.
app-status-waiting-microsoft = Odotetaan Microsoftia
app-status-waiting-google = Odotetaan Googlea
app-status-finish-in-browser = Viimeistele kirjautuminen selaimessa ja palaa sitten tänne.
app-status-google-app-password = Google ei enää hyväksy tämän tilin sovellussalasanaa. Kirjaudu uudelleen uudella salasanalla.
app-status-jmap-password = Palvelin ei enää hyväksy tämän tilin salasanaa. Kirjaudu uudelleen tai käytä sovellussalasanaa tai API-avainta, jos palvelin tarjoaa niitä.
app-status-jmap-token = Palvelin ei enää hyväksy tämän tilin API-tunnusta. Kirjaudu uudelleen uudella tunnuksella.
app-status-own-servers = Sähköpostipalvelin ei enää hyväksy tämän tilin salasanaa. Kirjaudu uudelleen tai käytä sovellussalasanaa, jos tilillä on kaksivaiheinen kirjautuminen.
app-status-connect = Yhdistä postilaatikkosi
app-status-first-gmail = Lisää Gmail Google-tilisi sovellussalasanalla tai mikä tahansa muu osoite. Sähköpostisi pysyy salattuna tässä { -device }.
app-status-add-gmail = Lisää Gmail
app-status-google = Nimbra avaa Googlen selaimessa kirjautumista varten. Se voi lukea ja arkistoida viestejäsi ja lähettää kirjoittamasi viestit. Ennen kuin viestejä poistetaan pysyvästi, Googlelta pyydetään lupaasi.
app-status-connect-gmail = Yhdistä Gmail
app-status-failed = Jokin meni vikaan
app-status-try-again = Yritä uudelleen
app-status-waiting-secrets = { $os ->
        [macos] Odotetaan Avainnippua
        [windows] Odotetaan Tunnistetietojen hallintaa
       *[linux] Odotetaan avainnippua
    }
app-status-fetching = Haetaan saapuneita viestejä
app-status-few-seconds = Tämä kestää muutaman sekunnin.
app-welcome-private = Nimbra kirjautuu palveluntarjoajasi kautta. Sähköpostisi pysyy salattuna tässä { -device }.
app-status-other-address = Käytä toista osoitetta
app-google-before = Kirjauduitko aiemmin Googlella?
app-use-google-sign-in = Käytä Google-kirjautumista
app-google-stuck = Jumissa Googlen sivulla?
app-use-app-password = Käytä sovellussalasanaa

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Ilmoitukset toimivat.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] { $n } uusi viesti lisää
       *[other] { $n } uutta viestiä lisää
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Ei vielä vastausta
app-mailbox-back-from-snooze = Palasi torkusta
app-mailbox-not-checked = { $n ->
        [one] { $n } tili jäi tarkistamatta. Muut näytetään.
       *[other] { $n } tiliä jäi tarkistamatta. Muut näytetään.
    }
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Luonnosta ei poistettu: { $error }
app-mailbox-account-offline = Tili on offline-tilassa. Muutos tehdään, kun se palaa.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Lisää tili, jolta viesti lähetetään, tai kopioi raportti.
app-diagnostics-composing = Viimeistele tai sulje kirjoittamasi viesti ja yritä sitten uudelleen.
app-diagnostics-not-opened = Viestiä ei voitu avata. Kopioi raportti.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Mitä tapahtui, ja mitä olit tekemässä?{"\u000A"}{"\u000A"}{"\u000A"}Diagnostiikkaraportti on liitteenä. Siinä ei ole viestejä, osoitteita eikä salasanoja.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Ehdottaa osoitteita, löytää henkilöitä haussa ja näyttää heidän kuvansa tämän Macin yhteystiedoista. Mitään ei lähetetä minnekään.
app-contacts-restricted = Applen Yhteystiedot ei ole käytettävissä tässä Macissa.
app-contacts-denied = Nimbralla ei ole lupaa lukea yhteystietojasi. Voit sallia sen Järjestelmäasetuksissa.
app-contacts-not-asked = Nimbra tarvitsee luvan lukea yhteystietojasi.
app-contacts-waiting = Odotetaan, että macOS kysyy sinulta lupaa.
app-contacts-not-read = Yhteystietojasi ei voitu lukea.
app-contacts-reading = Luetaan yhteystietojasi.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Tässä Macissa ei ole yhteystietoja, joilla on sähköpostiosoite.
        [one] { $count } yhteystieto, jolla on sähköpostiosoite.
       *[other] { $count } yhteystietoa, joilla on sähköpostiosoite.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Tallessa alkaen: { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Täydennetään: { $count } keskustelu tähän mennessä
       *[other] Täydennetään: { $count } keskustelua tähän mennessä
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Ladataan viestejä: { $count } keskustelu jäljellä
       *[other] Ladataan viestejä: { $count } keskustelua jäljellä
    }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Lataukset

## The loading screen, while the first load waits for the server.

app-loading-slow = Sähköpostipalvelimen vastaus kestää: suuren postilaatikon lataus voi viedä ensimmäisellä kerralla muutaman minuutin. Nimbra yrittää itse uudelleen, sinun ei tarvitse tehdä mitään.
app-loading-rate-limited = Sähköpostipalvelu pyysi Nimbraa hidastamaan hetkeksi. Se yrittää itse uudelleen, sinun ei tarvitse tehdä mitään.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit). { $account } is its address.
app-cooldown-card = Synkronointi keskeytetty tilillä { $account }: sähköpostipalvelun raja täyttyi
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Yritetään uudelleen { $time } kuluttua
# The same, once the wait is over and it is being checked.
app-cooldown-now = Yritetään uudelleen…
# The notification when that starts.
app-cooldown-title = Synkronointi keskeytetty
app-cooldown-body = { $account } saavutti sähköpostipalvelunsa rajan. Nimbra yrittää itse uudelleen { $time } kuluttua.
