# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Готово
reading-delete = Видалити
reading-mark-done = Позначити як готове
reading-snooze = Відкласти
reading-star = Позначити зірочкою
reading-remove-star = Зняти зірочку
reading-add-label = Додати мітку
reading-move-to = Перемістити
reading-move-to-trash = Перемістити в кошик
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Відхилити чернетку
reading-more-actions = Інші дії
reading-back-to-list = Назад до списку
reading-toggle-list = Показати або сховати список листів
reading-edit-draft = Редагувати чернетку
reading-edit-draft-tip = Відкрити цю чернетку в редакторі
reading-previous-thread = Попередня розмова
reading-next-thread = Наступна розмова

## A message's header

reading-reply-to-message = Відповісти на цей лист
reading-reply-all-to-message = Відповісти всім на цей лист
reading-forward-message = Переслати цей лист
reading-text-size = Розмір тексту
reading-message-actions = Інші дії з цим листом
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = До { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = кому: { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = кому: { $first }, { $second } і ще { $n }
reading-to-you = кому: вам
reading-to-undisclosed = кому: приховані одержувачі
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = мені
# The sender, when it is one of the user's own addresses without a name.
reading-me = Я

## The details card under a message's header

reading-field-from = Від
reading-field-to = Кому
reading-field-cc = Копія
reading-field-reply-to = Відповідати
reading-field-date = Дата
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Від: { $value }
reading-copied-to = Кому: { $value }
reading-copied-cc = Копія: { $value }
reading-copied-reply-to = Відповідати: { $value }
reading-copied-date = Дата: { $value }
# A pill beside the user's own address.
reading-you = Ви
reading-copied = Скопійовано
reading-copy-all = Копіювати все
reading-copy-address = Копіювати адресу
reading-copy-date = Копіювати дату
reading-code = Код підтвердження
reading-copy-code = Копіювати код

## Attachments

reading-quick-look = Швидкий перегляд
reading-show-in-folder = Показати в папці
reading-add-to-calendar = Додати до календаря
reading-event-all-day = Увесь день
reading-event-range = { $start } – { $end }
reading-event-cancelled = Скасовано
reading-event-join = Приєднатися
reading-event-copy-phone = Копіювати номер
reading-saved = Збережено
reading-save-ask = Зберегти…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Збережено в «{ $folder }»
reading-save-to = Зберегти в «{ $folder }»
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = ФАЙЛ
reading-attachments-need-account = Для вкладень потрібен підключений обліковий запис.
reading-preview-failed = Не вдалося переглянути файл: { $error }
reading-save-failed = Не вдалося зберегти вкладення: { $error }
reading-ask-save-failed = Не вдалося запитати, куди зберегти: { $error }
reading-download-failed = Не вдалося отримати вкладення: { $error }
reading-open-not-what-it-says = Вміст вкладення не відповідає його назві, тому його не відкрито.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = Папки «{ $folder }» немає, тому файл збережено в «Завантаження».

## The thread

reading-remove-label = Вилучити мітку
reading-in-trash-own-server = У кошику. Ваш поштовий сервер може видалити його через деякий час.
reading-in-trash-gmail = У кошику. Gmail остаточно видаляє його через 30 днів.
reading-restore = Відновити
reading-in-spam = Цей лист у «Спамі». Будьте обережні з його посиланнями та вкладеннями.
reading-not-spam = Не спам
reading-unsubscribe = Відписатися
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Відкриває { $host } у браузері, щоб відписатися
reading-unsubscribe-opens-page = Відкриває сторінку розсилки в браузері, щоб відписатися
reading-unsubscribe-prepares = Готує лист для відписки, який ви надішлете
reading-unsubscribe-invalid = Адреса для відписки від цієї розсилки недійсна.
reading-unsubscribe-busy = Завершіть або закрийте те, що пишете, а потім знову натисніть «Відписатися».
reading-expand-all = Розгорнути все
reading-collapse-all = Згорнути все
# The button on a reply's quoted history.
reading-quoted-show = Показати обрізаний вміст
reading-quoted-hide = Сховати розгорнутий вміст
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } лист не в кошику
        [few] { $n } листи не в кошику
        [many] { $n } листів не в кошику
       *[other] { $n } листа не в кошику
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } лист не в «Спамі»
        [few] { $n } листи не в «Спамі»
        [many] { $n } листів не в «Спамі»
       *[other] { $n } листа не в «Спамі»
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } видалений лист
        [few] { $n } видалені листи
        [many] { $n } видалених листів
       *[other] { $n } видаленого листа
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } лист у «Спамі»
        [few] { $n } листи у «Спамі»
        [many] { $n } листів у «Спамі»
       *[other] { $n } листа у «Спамі»
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } лист у кошику або «Спамі»
        [few] { $n } листи у кошику або «Спамі»
        [many] { $n } листів у кошику або «Спамі»
       *[other] { $n } листа у кошику або «Спамі»
    }
reading-aside-show = Показати
reading-message-deleted = Видалено
reading-message-in-spam = У спамі
reading-aside-hide = Сховати
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } прихований лист
        [few] { $n } приховані листи
        [many] { $n } прихованих листів
       *[other] { $n } прихованого листа
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = від { $names }
reading-senders-two = { $a } і { $b }
reading-senders-three = { $a }, { $b } і { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } і ще { $n } відправник
        [few] { $a }, { $b } і ще { $n } відправники
        [many] { $a }, { $b } і ще { $n } відправників
       *[other] { $a }, { $b } і ще { $n } відправника
    }

## A message's body

reading-long-message = Цей лист довгий, тому решту не показано.
reading-show-whole-message = Показати весь лист
reading-images-hidden = Віддалені зображення приховано для захисту вашої приватності.
reading-load-images = Завантажити зображення
reading-images-off = Зображення приховано в режимі читача.
reading-show-images = Показати зображення
reading-images-shown = Зображення показано в режимі читача.
reading-hide-images = Приховати зображення
reading-images-always-from = Завжди від { $sender }
reading-images-unverified = Nimbra не вдалося перевірити цього відправника.
reading-images-failed = Цей лист не пройшов перевірку відправника, тому його зображення не завантажаться автоматично.
# An image that is not shown, with its description.
reading-image-alt = Зображення: { $alt }
reading-no-content = Немає вмісту
reading-load-failed = Не вдалося завантажити цей лист.
reading-show-failed = Не вдалося показати цей лист.
reading-try-again = Спробувати ще раз
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Коротко
reading-brief-from =
    { $n ->
        [one] з { $n } листа
        [few] з { $n } листів
        [many] з { $n } листів
       *[other] з { $n } листа
    }

## Notices

reading-no-html = Цей лист не має HTML-версії для показу.
reading-original-unavailable = Перегляд оригіналу недоступний у цій системі.
reading-still-loading = Лист ще завантажується. Спробуйте ще раз за мить.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Надруковано з Nimbra { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Розмова · { $n } лист
        [few] Розмова · { $n } листи
        [many] Розмова · { $n } листів
       *[other] Розмова · { $n } листа
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Лист { $place } з { $n }
reading-print-message = Лист
reading-print-no-subject = (без теми)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = кому: { $names }
reading-print-cc = копія: { $names }
reading-print-opened-pdf = На цій стільниці немає вікна друку, тож відкрився PDF. Надрукуйте його звідти.
reading-print-failed = Не вдалося підготувати сторінки до друку. Спробуйте ще раз за мить.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Цей лист завеликий, щоб показати його тут.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } Б
reading-size-kb = { $size } КБ
reading-size-mb = { $size } МБ
reading-size-gb = { $size } ГБ
reading-size-tb = { $size } ТБ
reading-smime-signed = Підписано
reading-smime-signed-encrypted = Підписано й зашифровано
reading-smime-unverified = Підпис не перевірено
reading-smime-mismatch = Підписувач не збігається
reading-smime-invalid = Недійсний підпис
reading-smime-encrypted = Зашифровано
reading-smime-locked = Не вдається розшифрувати
reading-smime-trusted-detail = Підпис дійсний, і його сертифікат є довіреним. Лист не змінювався відтоді, як його підписали.
reading-smime-unverified-detail = Підпис дійсний, але його сертифікат видав центр, якому на цьому { -device } не довіряють.
reading-smime-mismatch-detail = Підпис дійсний, але його сертифікат видано для іншої адреси, а не для адреси відправника.
reading-smime-invalid-detail = Лист змінився після підписання, або підпис пошкоджено.
reading-smime-encrypted-detail = Цей лист зашифровано для вас і розшифровано на цьому { -device }.
reading-smime-locked-detail = Цей лист зашифровано для сертифіката, якого немає на цьому { -device }. Імпортуйте його в Параметрах, щоб прочитати лист.

reading-view-eml = Показати вихідний код
reading-source-title = Вихідний код листа
reading-source-tab-full = Увесь лист
reading-source-tab-headers = Заголовки
reading-source-copy-eml = Копіювати вихідний код
reading-source-copy-headers = Копіювати заголовки
reading-source-save-eml = Зберегти вихідний код
reading-source-loading = Завантаження вихідного коду…
reading-source-unavailable = Вихідний код недоступний для цього листа.
reading-source-failed = Не вдалося завантажити вихідний код: { $error }
reading-source-truncated = Показано перші 256 КБ, щоб перегляд працював плавно. Використовуйте Копіювати вихідний код або Зберегти вихідний код для всього листа.
reading-source-too-large = Цей лист більший за 10 МБ, тому його не скопійовано до буфера обміну. Використовуйте Зберегти вихідний код.
reading-source-copied = Вихідний код скопійовано
reading-source-saved = Збережено: { $name }
