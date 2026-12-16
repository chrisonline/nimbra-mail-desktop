# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Переглянути
app-cancel = Скасувати
app-settings-window = Параметри

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra не вдалося прочитати ваші дані входу із { -secrets }. Нічого не видалено, і ви досі в системі. Спробуйте ще раз і дозвольте доступ, якщо { $os ->
        [linux] ваш робочий стіл
       *[other] { -os }
    } попросить.
app-keychain-waiting = { $os ->
        [linux] Ваш робочий стіл
       *[other] { -os }
    } може просити ваш пароль або дозвіл, можливо, за іншим вікном. Nimbra продовжить, щойно отримає відповідь.
app-store-unavailable = Nimbra не вдалося відкрити дані, які вона зберігає на цьому { -device }. Нічого не видалено. Дозвольте доступ до { $os ->
        [macos] Зв’язки ключів
        [windows] Диспетчера облікових даних
       *[linux] в’язки ключів
    } і знову відкрийте Nimbra.
app-keyring-unavailable = Nimbra не може зберегти чи прочитати ваш вхід: в’язка ключів не запустилася. Установіть або запустіть в’язку, що підтримує Secret Service, наприклад GNOME Keyring, KWallet чи KeePassXC, і спробуйте ще раз.

## Mailbox names, as titles.

app-view-all-inboxes = Усі вхідні
app-view-inbox = Вхідні
app-view-primary = Основні
app-view-updates = Оновлення
app-view-promotions = Промоакції
app-view-social = Соцмережі
app-view-starred = Із зірочкою
app-view-snoozed = Відкладені
app-view-reminders = Нагадування
app-view-scheduled = Заплановані
app-view-drafts = Чернетки
app-view-sent = Надіслані
app-view-done = Готові
app-view-all-mail = Уся пошта
app-view-important = Важливі
app-view-spam = Спам
app-view-trash = Кошик
app-view-search = Пошук
# A label whose name is not known yet.
app-view-label = Мітка

## Search fields.

app-search-placeholder = Пошук у пошті
app-finder-placeholder = Пошук листів, людей і тем
app-palette-placeholder = Введіть команду, скриньку або слова для пошуку
app-label-name = Назва мітки

## Notices.

app-list-changed = Тим часом список змінився, тож нічого не зроблено.
# { $whose } is the account’s address.
app-other-sign-in-expired = Термін дії входу для { $whose } минув. Перейдіть до нього, щоб підключитися знову.
app-another-sign-in-expired = Термін дії входу для іншого облікового запису минув. Перейдіть до нього, щоб підключитися знову.
app-microsoft-expired = Термін дії вашого входу Microsoft минув. Увійдіть знову, щоб продовжити.
app-password-refused = Сервер більше не приймає пароль цього облікового запису. Увійдіть знову, щоб продовжити.
app-token-refused = Сервер більше не приймає токен API цього облікового запису. Увійдіть знову, щоб продовжити.
app-google-expired = Термін дії вашого входу Google минув. Підключіться знову, щоб продовжити.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Видалити назавжди { $n } розмову?
        [few] Видалити назавжди { $n } розмови?
        [many] Видалити назавжди { $n } розмов?
       *[other] Видалити назавжди { $n } розмови?
    }
app-delete-forever-body = Їх буде остаточно видалено із сервера. Цю дію не можна скасувати.
app-delete-forever = Видалити назавжди
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Дозволити застосунку { $name }?
app-allow-assistant-body = Застосунок { $name } хоче використовувати інструменти асистента Nimbra. Він матиме доступ лише до облікових записів, які ви ввімкнете в «Параметри › Асистенти MCP», а перед будь-яким надсиланням Nimbra запитає вас. Пошта, яку він прочитає, передається провайдеру цього асистента.
app-allow-assistant = Дозволити
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Надіслати лист від асистента { $name }?
app-assistant-send-body = Асистент { $name } написав цей лист з адреси { $account }. Надішліть його як є або спершу відредагуйте. Ще кілька секунд після надсилання його можна скасувати.
app-assistant-send = Надіслати
app-assistant-edit = Редагувати
app-assistant-send-new = новий
app-assistant-send-from = Від
app-assistant-send-to = Кому
app-assistant-send-cc = Копія
app-assistant-send-bcc = Прихована копія
app-assistant-send-subject = Тема
app-assistant-send-files = Файли
app-assistant-sending = Надсилання листа від асистента { $name }…
app-assistant-unsent = Не надіслано. Чернетка залишилася в «Чернетках».
app-full-access-title = Ще один дозвіл
app-full-access-body = Для остаточного видалення потрібен повний доступ до пошти Google, який Nimbra не запитує, доки він не знадобиться. Google відкриється у вашому браузері, щоб ви могли його надати; нічого не буде видалено, доки ви цього не зробите.
app-full-access-continue = Продовжити в браузері
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Очистити «Спам»?
       *[trash] Очистити кошик?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Усе в «Спамі» буде остаточно видалено із сервера. Цю дію не можна скасувати.
           *[other] Усе в «Спамі» буде остаточно видалено із сервера в усіх облікових записах ({ $n }). Цю дію не можна скасувати.
        }
       *[trash] { $n ->
            [one] Усе в кошику буде остаточно видалено із сервера. Цю дію не можна скасувати.
           *[other] Усе в кошику буде остаточно видалено із сервера в усіх облікових записах ({ $n }). Цю дію не можна скасувати.
        }
    }
app-empty-bin = { $bin ->
        [spam] Очистити «Спам»
       *[trash] Очистити кошик
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Видалити «{ $name }»?
app-delete-folder-body = Це папка на сервері цього облікового запису: її буде видалено разом із поштою в ній.
app-delete-label-body = Мітку буде вилучено з Gmail. Листи з нею залишаться там, де є.
app-delete-proton-label-body = Мітку буде вилучено з Proton Mail. Листи з нею залишаться там, де є.
app-delete-proton-folder-body = Папку буде вилучено з Proton Mail. Листи в ній залишаться в «Усій пошті».
app-delete-folder = Видалити папку
app-delete-label = Видалити мітку
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [1] Її буде вилучено з цього облікового запису:
       *[other] Вона є в кількох облікових записах ({ $n }). Виберіть, з яких її вилучити:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Увійти знову
app-status-sign-in = Увійти
app-status-microsoft-ended = Microsoft завершив вхід для цього облікового запису. Nimbra відкриє Microsoft у браузері, щоб увійти знову.
app-status-waiting-microsoft = Очікування Microsoft
app-status-waiting-google = Очікування Google
app-status-finish-in-browser = Завершіть вхід у браузері, а потім поверніться сюди.
app-status-google-app-password = Google більше не приймає пароль застосунку цього облікового запису. Увійдіть знову з новим.
app-status-jmap-password = Сервер більше не приймає пароль цього облікового запису. Увійдіть знову або використайте пароль застосунку чи ключ API, якщо сервер їх створює.
app-status-jmap-token = Сервер більше не приймає токен API цього облікового запису. Увійдіть знову з новим.
app-status-own-servers = Поштовий сервер більше не приймає пароль цього облікового запису. Увійдіть знову або використайте пароль застосунку, якщо в обліковому записі ввімкнено двоетапний вхід.
app-status-connect = Підключіть свою скриньку
app-status-first-gmail = Додайте Gmail із паролем застосунку з облікового запису Google або будь-яку іншу адресу. Ваша пошта залишається на цьому { -device }, зашифрована.
app-status-add-gmail = Додати Gmail
app-status-google = Nimbra відкриє Google у браузері для входу. Вона зможе читати й архівувати вашу пошту та надсилати те, що ви пишете. Перед остаточним видаленням листів Nimbra спершу попросить дозволу в Google.
app-status-connect-gmail = Підключити Gmail
app-status-failed = Щось пішло не так
app-status-try-again = Спробувати ще раз
app-status-waiting-secrets = { $os ->
        [macos] Очікування Зв’язки ключів
        [windows] Очікування Диспетчера облікових даних
       *[linux] Очікування в’язки ключів
    }
app-status-fetching = Завантаження вхідних
app-status-few-seconds = Це займе кілька секунд.
app-welcome-private = Nimbra входить через вашого провайдера. Ваша пошта залишається на цьому { -device }, зашифрована.
app-status-other-address = Використати іншу адресу
app-google-before = Уже входили через Google?
app-use-google-sign-in = Увійти через Google
app-google-stuck = Застрягли на сторінці Google?
app-use-app-password = Використати пароль застосунку

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Сповіщення працюють.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] Ще { $n } новий лист
        [few] Ще { $n } нові листи
        [many] Ще { $n } нових листів
       *[other] Ще { $n } нового листа
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Відповіді ще немає
app-mailbox-back-from-snooze = Повернулося з відкладених
app-mailbox-not-checked = { $n ->
        [one] Не вдалося перевірити { $n } обліковий запис; показано решту.
        [few] Не вдалося перевірити { $n } облікові записи; показано решту.
        [many] Не вдалося перевірити { $n } облікових записів; показано решту.
       *[other] Не вдалося перевірити { $n } облікового запису; показано решту.
    }
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Чернетку не видалено: { $error }
app-mailbox-account-offline = Цей обліковий запис офлайн. Зміну буде внесено, коли він повернеться.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Додайте обліковий запис, з якого надсилати пошту, або скопіюйте звіт.
app-diagnostics-composing = Завершіть або закрийте лист, який пишете, а потім спробуйте ще раз.
app-diagnostics-not-opened = Не вдалося відкрити лист. Скопіюйте звіт.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Що сталося і що ви робили?{"\u000A"}{"\u000A"}{"\u000A"}Звіт діагностики вкладено. У ньому немає листів, адрес чи паролів.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Пропонує адреси, знаходить людей у пошуку й показує їхні фото з контактів на цьому Mac. Нічого нікуди не надсилається.
app-contacts-restricted = Контакти Apple недоступні на цьому Mac.
app-contacts-denied = Nimbra не має дозволу читати ваші контакти. Його можна надати в Системних параметрах.
app-contacts-not-asked = Nimbra потрібен ваш дозвіл, щоб читати контакти.
app-contacts-waiting = Очікування, поки macOS запитає у вас доступ.
app-contacts-not-read = Не вдалося прочитати ваші контакти.
app-contacts-reading = Читання ваших контактів.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] На цьому Mac немає контактів з адресою електронної пошти.
        [one] { $count } контакт з адресою електронної пошти.
        [few] { $count } контакти з адресою електронної пошти.
        [many] { $count } контактів з адресою електронної пошти.
       *[other] { $count } контакту з адресою електронної пошти.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Збережено пошту з: { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Заповнення: поки { $count } розмова
        [few] Заповнення: поки { $count } розмови
        [many] Заповнення: поки { $count } розмов
       *[other] Заповнення: поки { $count } розмови
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Завантаження листів: залишилася { $count } розмова
        [few] Завантаження листів: залишилося { $count } розмови
        [many] Завантаження листів: залишилося { $count } розмов
       *[other] Завантаження листів: залишилося { $count } розмови
    }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Завантаження

## The loading screen, while the first load waits for the server.

app-loading-slow = Поштовий сервер довго відповідає: велика скринька вперше може завантажуватися кілька хвилин. Nimbra сама продовжує спроби; від вас нічого не потрібно.
app-loading-rate-limited = Поштова служба попросила Nimbra на мить пригальмувати. Вона сама продовжує спроби; від вас нічого не потрібно.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit). { $account } is its address.
app-cooldown-card = Синхронізацію { $account } призупинено: досягнуто ліміту поштової служби
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Повтор через { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Повторна спроба…
# The notification when that starts.
app-cooldown-title = Синхронізацію призупинено
app-cooldown-body = { $account } досяг ліміту своєї поштової служби. Nimbra сама повторить спробу через { $time }.
