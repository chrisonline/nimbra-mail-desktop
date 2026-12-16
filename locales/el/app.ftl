# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Προβολή
app-cancel = Ακύρωση
app-settings-window = Ρυθμίσεις

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Το Nimbra δεν μπόρεσε να διαβάσει τη σύνδεσή σας από { -secrets }. Δεν διαγράφηκε τίποτα και παραμένετε συνδεδεμένοι. Δοκιμάστε ξανά και επιτρέψτε την πρόσβαση αν τη ζητήσει { $os ->
        [linux] η επιφάνεια εργασίας σας
       *[other] το σύστημα { -os }
    }.
app-keychain-waiting = { $os ->
        [linux] Η επιφάνεια εργασίας σας
       *[other] Το σύστημα { -os }
    } ίσως ζητά το συνθηματικό ή την άδειά σας, πιθανόν πίσω από άλλο παράθυρο. Το Nimbra συνεχίζει μόλις λάβει απάντηση.
app-store-unavailable = Το Nimbra δεν μπόρεσε να ανοίξει όσα φυλάσσει σε αυτόν τον { -device }. Δεν διαγράφηκε τίποτα. Επιτρέψτε την πρόσβαση { $os ->
        [macos] στην Κλειδοθήκη
        [windows] στη Διαχείριση διαπιστευτηρίων
       *[linux] στην κλειδοθήκη
    } και ανοίξτε ξανά το Nimbra.
app-keyring-unavailable = Το Nimbra δεν μπορεί να αποθηκεύσει ή να διαβάσει τη σύνδεσή σας: η κλειδοθήκη δεν ξεκίνησε. Εγκαταστήστε ή ξεκινήστε μία που προσφέρει το Secret Service, όπως GNOME Keyring, KWallet ή KeePassXC, και δοκιμάστε ξανά.

## Mailbox names, as titles.

app-view-all-inboxes = Όλα τα εισερχόμενα
app-view-inbox = Εισερχόμενα
app-view-primary = Κύρια
app-view-updates = Ενημερώσεις
app-view-promotions = Προωθήσεις
app-view-social = Κοινωνικά
app-view-starred = Με αστέρι
app-view-snoozed = Σε αναβολή
app-view-reminders = Υπενθυμίσεις
app-view-scheduled = Προγραμματισμένα
app-view-drafts = Πρόχειρα
app-view-sent = Απεσταλμένα
app-view-done = Ολοκληρωμένα
app-view-all-mail = Όλα τα μηνύματα
app-view-important = Σημαντικά
app-view-spam = Ανεπιθύμητα
app-view-trash = Κάδος
app-view-search = Αναζήτηση
# A label whose name is not known yet.
app-view-label = Ετικέτα

## Search fields.

app-search-placeholder = Αναζήτηση μηνυμάτων
app-finder-placeholder = Αναζήτηση μηνυμάτων, ατόμων και θεμάτων
app-palette-placeholder = Πληκτρολογήστε εντολή, γραμματοκιβώτιο ή λέξεις για αναζήτηση
app-label-name = Όνομα ετικέτας

## Notices.

app-list-changed = Η λίστα άλλαξε στο μεταξύ, οπότε δεν έγινε τίποτα.
# { $whose } is the account’s address.
app-other-sign-in-expired = Η σύνδεση για το { $whose } έληξε. Μεταβείτε σε αυτόν τον λογαριασμό για να συνδεθείτε ξανά.
app-another-sign-in-expired = Η σύνδεση ενός άλλου λογαριασμού έληξε. Μεταβείτε σε αυτόν για να συνδεθείτε ξανά.
app-microsoft-expired = Η σύνδεσή σας στη Microsoft έληξε. Συνδεθείτε ξανά για να συνεχίσετε.
app-password-refused = Ο διακομιστής δεν δέχεται πια το συνθηματικό αυτού του λογαριασμού. Συνδεθείτε ξανά για να συνεχίσετε.
app-token-refused = Ο διακομιστής δεν δέχεται πια το διακριτικό API αυτού του λογαριασμού. Συνδεθείτε ξανά για να συνεχίσετε.
app-google-expired = Η σύνδεσή σας στην Google έληξε. Συνδεθείτε ξανά για να συνεχίσετε.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Οριστική διαγραφή;
       *[other] Οριστική διαγραφή { $n } συζητήσεων;
    }
app-delete-forever-body = Διαγράφονται οριστικά από τον διακομιστή. Αυτό δεν αναιρείται.
app-delete-forever = Οριστική διαγραφή
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Να επιτραπεί το { $name };
app-allow-assistant-body = Το { $name } θέλει να χρησιμοποιήσει τα εργαλεία βοηθών του Nimbra. Έχει πρόσβαση μόνο στους λογαριασμούς που ενεργοποιείτε στις Ρυθμίσεις › Βοηθοί MCP, και το Nimbra σάς ρωτά πριν σταλεί οτιδήποτε. Τα μηνύματα που διαβάζει πηγαίνουν στον πάροχο αυτού του βοηθού.
app-allow-assistant = Να επιτρέπεται
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Αποστολή για το { $name };
app-assistant-send-body = Το { $name } έγραψε αυτό το μήνυμα από τη διεύθυνση { $account }. Στείλτε το όπως είναι ή επεξεργαστείτε το πρώτα. Μπορείτε να το αναιρέσετε για λίγα δευτερόλεπτα μετά την αποστολή.
app-assistant-send = Αποστολή
app-assistant-edit = Επεξεργασία
app-assistant-send-new = νέος
app-assistant-send-from = Από
app-assistant-send-to = Προς
app-assistant-send-cc = Κοιν.
app-assistant-send-bcc = Κρυφή κοιν.
app-assistant-send-subject = Θέμα
app-assistant-send-files = Αρχεία
app-assistant-sending = Αποστολή για το { $name }…
app-assistant-unsent = Δεν στάλθηκε. Το πρόχειρο είναι ακόμη στα Πρόχειρα.
app-full-access-title = Μία ακόμη άδεια
app-full-access-body = Η οριστική διαγραφή χρειάζεται πλήρη πρόσβαση στην αλληλογραφία Google, την οποία το Nimbra δεν ζητά μέχρι να χρειαστεί. Η Google ανοίγει στο πρόγραμμα περιήγησης για να την επιτρέψετε· τίποτα δεν διαγράφεται μέχρι να το κάνετε.
app-full-access-continue = Συνέχεια στο πρόγραμμα περιήγησης
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Άδειασμα ανεπιθύμητων;
       *[trash] Άδειασμα κάδου;
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Όλα τα ανεπιθύμητα διαγράφονται οριστικά από τον διακομιστή. Αυτό δεν αναιρείται.
           *[other] Όλα τα ανεπιθύμητα διαγράφονται οριστικά από τον διακομιστή, και στους { $n } λογαριασμούς. Αυτό δεν αναιρείται.
        }
       *[trash] { $n ->
            [one] Όλα όσα βρίσκονται στον Κάδο διαγράφονται οριστικά από τον διακομιστή. Αυτό δεν αναιρείται.
           *[other] Όλα όσα βρίσκονται στον Κάδο διαγράφονται οριστικά από τον διακομιστή, και στους { $n } λογαριασμούς. Αυτό δεν αναιρείται.
        }
    }
app-empty-bin = { $bin ->
        [spam] Άδειασμα ανεπιθύμητων
       *[trash] Άδειασμα κάδου
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Διαγραφή «{ $name }»;
app-delete-folder-body = Είναι φάκελος στον διακομιστή αυτού του λογαριασμού: διαγράφεται μαζί με τα μηνύματα που περιέχει.
app-delete-label-body = Η ετικέτα αφαιρείται από το Gmail. Τα μηνύματα που την είχαν μένουν εκεί που είναι.
app-delete-proton-label-body = Η ετικέτα αφαιρείται από το Proton Mail. Τα μηνύματα που την είχαν μένουν εκεί που είναι.
app-delete-proton-folder-body = Ο φάκελος αφαιρείται από το Proton Mail. Τα μηνύματα που περιέχει μένουν στα «Όλα τα μηνύματα».
app-delete-folder = Διαγραφή φακέλου
app-delete-label = Διαγραφή ετικέτας
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Αφαιρείται από αυτόν τον λογαριασμό:
       *[other] Την έχουν { $n } λογαριασμοί. Επιλέξτε από ποιους θα αφαιρεθεί:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Συνδεθείτε ξανά
app-status-sign-in = Σύνδεση
app-status-microsoft-ended = Η Microsoft τερμάτισε τη σύνδεση αυτού του λογαριασμού. Το Nimbra ανοίγει τη Microsoft στο πρόγραμμα περιήγησης για να συνδεθείτε ξανά.
app-status-waiting-microsoft = Αναμονή για τη Microsoft
app-status-waiting-google = Αναμονή για την Google
app-status-finish-in-browser = Ολοκληρώστε τη σύνδεση στο πρόγραμμα περιήγησης και επιστρέψτε εδώ.
app-status-google-app-password = Η Google δεν δέχεται πια το συνθηματικό εφαρμογής αυτού του λογαριασμού. Συνδεθείτε ξανά με νέο.
app-status-jmap-password = Ο διακομιστής δεν δέχεται πια το συνθηματικό αυτού του λογαριασμού. Συνδεθείτε ξανά ή χρησιμοποιήστε συνθηματικό εφαρμογής ή κλειδί API, αν ο διακομιστής τα παρέχει.
app-status-jmap-token = Ο διακομιστής δεν δέχεται πια το διακριτικό API αυτού του λογαριασμού. Συνδεθείτε ξανά με νέο.
app-status-own-servers = Ο διακομιστής αλληλογραφίας δεν δέχεται πια το συνθηματικό αυτού του λογαριασμού. Συνδεθείτε ξανά ή χρησιμοποιήστε συνθηματικό εφαρμογής, αν ο λογαριασμός έχει σύνδεση σε δύο βήματα.
app-status-connect = Συνδέστε τα εισερχόμενά σας
app-status-first-gmail = Προσθέστε το Gmail με συνθηματικό εφαρμογής από τον Λογαριασμό Google σας ή οποιαδήποτε άλλη διεύθυνση. Τα μηνύματά σας μένουν σε αυτόν τον { -device }, κρυπτογραφημένα.
app-status-add-gmail = Προσθήκη Gmail
app-status-google = Το Nimbra ανοίγει την Google στο πρόγραμμα περιήγησης για σύνδεση. Μπορεί να διαβάζει και να αρχειοθετεί τα μηνύματά σας και να στέλνει ό,τι γράφετε. Για οριστική διαγραφή ζητά πρώτα την άδειά σας από την Google.
app-status-connect-gmail = Σύνδεση Gmail
app-status-failed = Κάτι πήγε στραβά
app-status-try-again = Δοκιμάστε ξανά
app-status-waiting-secrets = { $os ->
        [macos] Αναμονή για την Κλειδοθήκη
        [windows] Αναμονή για τη Διαχείριση διαπιστευτηρίων
       *[linux] Αναμονή για την κλειδοθήκη
    }
app-status-fetching = Λήψη των εισερχομένων σας
app-status-few-seconds = Χρειάζεται λίγα δευτερόλεπτα.
app-welcome-private = Το Nimbra συνδέεται μέσω του παρόχου σας. Τα μηνύματά σας μένουν σε αυτόν τον { -device }, κρυπτογραφημένα.
app-status-other-address = Χρήση άλλης διεύθυνσης
app-google-before = Είχατε συνδεθεί με Google στο παρελθόν;
app-use-google-sign-in = Χρήση σύνδεσης Google
app-google-stuck = Κολλήσατε στη σελίδα της Google;
app-use-app-password = Χρήση συνθηματικού εφαρμογής

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Οι γνωστοποιήσεις λειτουργούν.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] { $n } ακόμη νέο μήνυμα
       *[other] { $n } ακόμη νέα μηνύματα
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Καμία απάντηση ακόμη
app-mailbox-back-from-snooze = Επιστροφή από αναβολή
app-mailbox-not-checked = { $n ->
        [one] Δεν ήταν δυνατός ο έλεγχος { $n } λογαριασμού· εμφανίζονται οι υπόλοιποι.
       *[other] Δεν ήταν δυνατός ο έλεγχος { $n } λογαριασμών· εμφανίζονται οι υπόλοιποι.
    }
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Το πρόχειρο δεν διαγράφηκε: { $error }
app-mailbox-account-offline = Αυτός ο λογαριασμός είναι εκτός σύνδεσης. Η αλλαγή θα γίνει όταν επανέλθει.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Προσθέστε έναν λογαριασμό για να στείλετε μήνυμα ή αντιγράψτε την αναφορά.
app-diagnostics-composing = Ολοκληρώστε ή κλείστε το μήνυμα που γράφετε και δοκιμάστε ξανά.
app-diagnostics-not-opened = Δεν ήταν δυνατό το άνοιγμα του μηνύματος. Αντιγράψτε την αναφορά.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Τι συνέβη και τι κάνατε εκείνη τη στιγμή;{"\u000A"}{"\u000A"}{"\u000A"}Η αναφορά διαγνωστικών επισυνάπτεται. Δεν περιέχει μηνύματα, διευθύνσεις ή συνθηματικά.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Προτείνει διευθύνσεις, βρίσκει άτομα στην αναζήτηση και δείχνει τις φωτογραφίες τους, από τις επαφές αυτού του Mac. Δεν στέλνεται τίποτα πουθενά.
app-contacts-restricted = Οι Επαφές Apple δεν είναι διαθέσιμες σε αυτόν τον Mac.
app-contacts-denied = Το Nimbra δεν έχει άδεια να διαβάζει τις επαφές σας. Μπορείτε να την επιτρέψετε στις Ρυθμίσεις συστήματος.
app-contacts-not-asked = Το Nimbra χρειάζεται την άδειά σας για να διαβάζει τις επαφές σας.
app-contacts-waiting = Αναμονή για το macOS να σας ζητήσει πρόσβαση.
app-contacts-not-read = Δεν ήταν δυνατή η ανάγνωση των επαφών σας.
app-contacts-reading = Ανάγνωση των επαφών σας.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Καμία επαφή με διεύθυνση email σε αυτόν τον Mac.
        [one] { $count } επαφή με διεύθυνση email.
       *[other] { $count } επαφές με διεύθυνση email.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Φυλάσσονται έως: { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Συμπλήρωση: { $count } συζήτηση μέχρι στιγμής
       *[other] Συμπλήρωση: { $count } συζητήσεις μέχρι στιγμής
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Λήψη μηνυμάτων: απομένει { $count } συζήτηση
       *[other] Λήψη μηνυμάτων: απομένουν { $count } συζητήσεις
    }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Λήψεις

## The loading screen, while the first load waits for the server.

app-loading-slow = Ο διακομιστής αλληλογραφίας αργεί να απαντήσει: ένα μεγάλο γραμματοκιβώτιο μπορεί να χρειαστεί μερικά λεπτά την πρώτη φορά. Το Nimbra συνεχίζει να προσπαθεί μόνο του· δεν χρειάζεται να κάνετε τίποτα.
app-loading-rate-limited = Η υπηρεσία αλληλογραφίας ζήτησε από το Nimbra να επιβραδύνει για λίγο. Συνεχίζει να προσπαθεί μόνο του· δεν χρειάζεται να κάνετε τίποτα.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit). { $account } is its address.
app-cooldown-card = Ο συγχρονισμός του { $account } σε παύση: εξαντλήθηκε το όριο της υπηρεσίας αλληλογραφίας
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Νέα προσπάθεια σε { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Νέα προσπάθεια…
# The notification when that starts.
app-cooldown-title = Ο συγχρονισμός σε παύση
app-cooldown-body = Ο λογαριασμός { $account } έφτασε το όριο της υπηρεσίας αλληλογραφίας του. Το Nimbra θα ξαναπροσπαθήσει μόνο του σε { $time }.
