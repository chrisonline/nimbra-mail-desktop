# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Готово
reading-delete = Удалить
reading-mark-done = Отметить готовым
reading-snooze = Отложить
reading-star = Пометить
reading-remove-star = Снять пометку
reading-add-label = Добавить ярлык
reading-move-to = Переместить
reading-move-to-trash = Переместить в корзину
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Удалить черновик
reading-more-actions = Другие действия
reading-back-to-list = Назад к списку
reading-toggle-list = Показать или скрыть список писем
reading-edit-draft = Изменить черновик
reading-edit-draft-tip = Открыть этот черновик в редакторе
reading-previous-thread = Предыдущая цепочка
reading-next-thread = Следующая цепочка

## A message's header

reading-reply-to-message = Ответить на это письмо
reading-reply-all-to-message = Ответить всем на это письмо
reading-forward-message = Переслать это письмо
reading-text-size = Размер текста
reading-message-actions = Другие действия с этим письмом
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = До { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = кому: { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = кому: { $first }, { $second } и ещё { $n }
reading-to-you = вам
reading-to-undisclosed = скрытым получателям
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = мне
# The sender, when it is one of the user's own addresses without a name.
reading-me = Я

## The details card under a message's header

reading-field-from = От
reading-field-to = Кому
reading-field-cc = Копия
reading-field-reply-to = Ответ
reading-field-date = Дата
# The header as text, copied by "Copy all": one line each.
reading-copied-from = От: { $value }
reading-copied-to = Кому: { $value }
reading-copied-cc = Копия: { $value }
reading-copied-reply-to = Ответ: { $value }
reading-copied-date = Дата: { $value }
# A pill beside the user's own address.
reading-you = Вы
reading-copied = Скопировано
reading-copy-all = Скопировать всё
reading-copy-address = Скопировать адрес
reading-copy-date = Скопировать дату
reading-code = Код подтверждения
reading-copy-code = Скопировать код

## Attachments

reading-quick-look = Быстрый просмотр
reading-show-in-folder = Показать в папке
reading-add-to-calendar = Добавить в календарь
reading-event-all-day = Весь день
reading-event-range = { $start } – { $end }
reading-event-cancelled = Отменено
reading-event-join = Присоединиться
reading-event-copy-phone = Скопировать номер
reading-saved = Сохранено
reading-save-ask = Сохранить…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Сохранено в папку «{ $folder }»
reading-save-to = Сохранить в папку «{ $folder }»
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = ФАЙЛ
reading-attachments-need-account = Для вложений нужен подключённый аккаунт.
reading-preview-failed = Не удалось просмотреть файл: { $error }
reading-save-failed = Не удалось сохранить вложение: { $error }
reading-ask-save-failed = Не удалось спросить, куда сохранить: { $error }
reading-download-failed = Не удалось получить вложение: { $error }
reading-open-not-what-it-says = Содержимое вложения не совпадает с его названием, поэтому оно не открыто.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = Папки «{ $folder }» нет, поэтому файл сохранён в «Загрузки».

## The thread

reading-remove-label = Убрать ярлык
reading-in-trash-own-server = В корзине. Ваш почтовый сервер может удалить его через какое-то время.
reading-in-trash-gmail = В корзине. Gmail удалит его навсегда через 30 дней.
reading-restore = Восстановить
reading-in-spam = Это письмо в спаме. Будьте осторожны с его ссылками и вложениями.
reading-not-spam = Не спам
reading-unsubscribe = Отписаться
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Открывает { $host } в браузере, чтобы отписаться
reading-unsubscribe-opens-page = Открывает страницу рассылки в браузере, чтобы отписаться
reading-unsubscribe-prepares = Готовит письмо об отписке, которое вы отправите
reading-unsubscribe-invalid = Адрес для отписки от этой рассылки недействителен.
reading-unsubscribe-busy = Допишите или закройте то, что пишете, и снова нажмите «Отписаться».
reading-expand-all = Развернуть все
reading-collapse-all = Свернуть все
# The button on a reply's quoted history.
reading-quoted-show = Показать скрытое
reading-quoted-hide = Скрыть развёрнутое
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } письмо не в корзине
        [few] { $n } письма не в корзине
        [many] { $n } писем не в корзине
       *[other] { $n } письма не в корзине
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } письмо не в спаме
        [few] { $n } письма не в спаме
        [many] { $n } писем не в спаме
       *[other] { $n } письма не в спаме
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } удалённое письмо
        [few] { $n } удалённых письма
        [many] { $n } удалённых писем
       *[other] { $n } удалённого письма
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } письмо в спаме
        [few] { $n } письма в спаме
        [many] { $n } писем в спаме
       *[other] { $n } письма в спаме
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } письмо в корзине или спаме
        [few] { $n } письма в корзине или спаме
        [many] { $n } писем в корзине или спаме
       *[other] { $n } письма в корзине или спаме
    }
reading-aside-show = Показать
reading-message-deleted = Удалено
reading-message-in-spam = В спаме
reading-aside-hide = Скрыть
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } скрытое письмо
        [few] { $n } скрытых письма
        [many] { $n } скрытых писем
       *[other] { $n } скрытого письма
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = от: { $names }
reading-senders-two = { $a } и { $b }
reading-senders-three = { $a }, { $b } и { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } и ещё { $n }
        [few] { $a }, { $b } и ещё { $n }
        [many] { $a }, { $b } и ещё { $n }
       *[other] { $a }, { $b } и ещё { $n }
    }

## A message's body

reading-long-message = Это письмо длинное, поэтому оно показано не полностью.
reading-show-whole-message = Показать письмо целиком
reading-images-hidden = Внешние изображения скрыты для защиты вашей конфиденциальности.
reading-load-images = Загрузить изображения
reading-images-off = Изображения скрыты в режиме чтения.
reading-show-images = Показать изображения
reading-images-shown = Изображения показаны в режиме чтения.
reading-hide-images = Скрыть изображения
reading-images-always-from = Всегда от { $sender }
reading-images-unverified = Nimbra не удалось проверить этого отправителя.
reading-images-failed = Это письмо не прошло проверку отправителя, поэтому его изображения не загрузятся автоматически.
# An image that is not shown, with its description.
reading-image-alt = Изображение: { $alt }
reading-no-content = Нет содержимого
reading-load-failed = Не удалось загрузить это письмо.
reading-show-failed = Не удалось показать это письмо.
reading-try-again = Повторить
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Кратко
reading-brief-from =
    { $n ->
        [one] из { $n } письма
        [few] из { $n } писем
        [many] из { $n } писем
       *[other] из { $n } письма
    }

## Notices

reading-no-html = У этого письма нет HTML-версии.
reading-original-unavailable = Исходный вид недоступен в этой системе.
reading-still-loading = Письмо ещё загружается. Повторите чуть позже.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Напечатано из Nimbra: { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Цепочка · { $n } письмо
        [few] Цепочка · { $n } письма
        [many] Цепочка · { $n } писем
       *[other] Цепочка · { $n } письма
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Письмо { $place } из { $n }
reading-print-message = Письмо
reading-print-no-subject = (без темы)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = кому: { $names }
reading-print-cc = копия: { $names }
reading-print-opened-pdf = На этом рабочем столе нет окна печати, поэтому открылся PDF. Распечатайте его оттуда.
reading-print-failed = Не удалось подготовить страницы к печати. Повторите чуть позже.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Это письмо слишком большое, чтобы показать его здесь.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } Б
reading-size-kb = { $size } КБ
reading-size-mb = { $size } МБ
reading-size-gb = { $size } ГБ
reading-size-tb = { $size } ТБ
reading-smime-signed = Подписано
reading-smime-signed-encrypted = Подписано и зашифровано
reading-smime-unverified = Подпись не проверена
reading-smime-mismatch = Подписавший не совпадает
reading-smime-invalid = Подпись недействительна
reading-smime-encrypted = Зашифровано
reading-smime-locked = Не удаётся расшифровать
reading-smime-trusted-detail = Подпись действительна, и её сертификат считается доверенным. Письмо не менялось с момента подписи.
reading-smime-unverified-detail = Подпись действительна, но её сертификат выдан центром, которому на этом { -device } не доверяют.
reading-smime-mismatch-detail = Подпись действительна, но её сертификат выдан для другого адреса, а не для адреса отправителя.
reading-smime-invalid-detail = Письмо изменилось после подписи, или подпись повреждена.
reading-smime-encrypted-detail = Это письмо было зашифровано для вас и расшифровано на этом { -device }.
reading-smime-locked-detail = Это письмо зашифровано для сертификата, которого нет на этом { -device }. Импортируйте его в Настройках, чтобы прочитать письмо.

reading-view-eml = Показать исходный код
reading-source-title = Исходный код сообщения
reading-source-tab-full = Всё письмо
reading-source-tab-headers = Заголовки
reading-source-copy-eml = Копировать исходный код
reading-source-copy-headers = Копировать заголовки
reading-source-save-eml = Сохранить исходный код
reading-source-loading = Загрузка исходного кода…
reading-source-unavailable = Исходный код недоступен для этого сообщения.
reading-source-failed = Не удалось загрузить исходный код: { $error }
reading-source-truncated = Показаны первые 256 КБ, чтобы просмотр работал плавно. Используйте Копировать исходный код или Сохранить исходный код для всего письма.
reading-source-too-large = Это сообщение больше 10 МБ, поэтому оно не скопировано в буфер обмена. Используйте Сохранить исходный код.
reading-source-copied = Исходный код скопирован
reading-source-saved = Сохранено: { $name }
