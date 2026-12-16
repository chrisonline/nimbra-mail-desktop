# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Kansio poistettu.
labels-label-deleted = Tunniste poistettu.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = Kansio: myös sen viestit poistetaan.
labels-delete-label-detail = Viestit, joissa se oli, säilyvät.

labels-need-connection = Tunnisteet vaativat yhdistetyn tilin.
labels-one-account = Tunniste kuuluu yhdelle tilille: valitse keskustelut yhdeltä tililtä, jotta voit lisätä niihin tunnisteen.
labels-leaving-offline = Saapuneisiin siirtäminen täältä vaatii yhteyden.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Kansion nimi
labels-label-name = Tunnisteen nimi
# Its titles.
labels-edit-folder = Muokkaa kansiota
labels-edit-label = Muokkaa tunnistetta
labels-new-folder = Uusi kansio
labels-new-label = Uusi tunniste
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = Nimetään uudelleen jokaisella tilillä, jolla se on, myös niiden sähköpostipalvelimilla. Sen sisällä olevat tunnisteet siirtyvät mukana.
labels-sheet-new-every = Luodaan jokaiselle tilille, jolla sitä ei vielä ole: niiden sähköpostipalvelimille ja Gmailiin.
labels-sheet-rename-folder = Nimetään uudelleen ja siirretään myös sähköpostipalvelimellasi. Sen sisällä olevat kansiot siirtyvät mukana.
labels-sheet-rename-server = Nimetään uudelleen ja siirretään myös sähköpostipalvelimellasi. Sen sisällä olevat tunnisteet siirtyvät mukana.
labels-sheet-new-jmap = Tunnisteet säilytetään sähköpostipalvelimellasi: se luodaan myös sinne.
labels-sheet-new-server = Se luodaan myös sähköpostipalvelimellesi.
labels-sheet-rename-gmail = Muutetaan myös Gmailissa. Sen sisällä olevat tunnisteet siirtyvät mukana.
labels-sheet-new-gmail-apply = Se lisätään tähän keskusteluun ja Gmailin tunnistelistaan.
labels-sheet-new-gmail = Se lisätään Gmailin tunnistelistaan.
labels-cancel = Peruuta
labels-save = Tallenna
labels-create = Luo
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Tili
labels-all-accounts = Kaikki tilit
labels-color = Väri
labels-color-kept-here = Sen väri säilytetään tällä tietokoneella.
labels-color-kept-partly = Gmail säilyttää sen värin. Muilla tileillä se säilytetään tällä tietokoneella.
labels-nest-under = Sijoita kohteen alle
labels-no-parent-folder = Ei yläkansiota
labels-no-parent-label = Ei ylätunnistetta
labels-proton-folders = Kansiot
labels-proton-labels = Tunnisteet

## Notices after making or applying a label. { $name } is the label's name.

labels-created = Luotu ”{ $name }”.
labels-labelled = Tunniste lisätty: ”{ $name }”.
labels-every-account-has = Kaikilla tileillä on jo ”{ $name }”.
labels-created-everywhere = Luotu ”{ $name }” kaikille tileille.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = Tunnistetta ”{ $name }” ei luotu. { $refused }
labels-created-not-everywhere = Luotu ”{ $name }”, mutta ei näille: { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Estä yksi lähettäjä kerrallaan.
labels-block-open-first = Avaa keskustelu estääksesi sen lähettäjän.
labels-unblock-offline = Eston poistaminen vaatii yhteyden.
labels-unblocked = Esto poistettu: { $name }
labels-blocked = Estetty: { $name }
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = Siirretty saapuneisiin. Lähettäjän esto poistettu.
