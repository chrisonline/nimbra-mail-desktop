# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Папку видалено.
labels-label-deleted = Мітку видалено.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = Це папка: пошту в ній теж буде видалено.
labels-delete-label-detail = Листи з цією міткою залишаться.

labels-need-connection = Для міток потрібен підключений обліковий запис.
labels-one-account = Мітка належить одному обліковому запису: виберіть розмови з одного облікового запису, щоб додати мітку.
labels-leaving-offline = Щоб перемістити звідси у «Вхідні», потрібне з’єднання.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Назва папки
labels-label-name = Назва мітки
# Its titles.
labels-edit-folder = Змінити папку
labels-edit-label = Змінити мітку
labels-new-folder = Нова папка
labels-new-label = Нова мітка
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = Перейменовується в кожному обліковому записі, де вона є, і на їхніх поштових серверах. Вкладені мітки переміщуються разом із нею.
labels-sheet-new-every = Створюється в кожному обліковому записі, де її ще немає: на їхніх поштових серверах і в Gmail.
labels-sheet-rename-folder = Перейменовується й переміщується і на вашому поштовому сервері. Вкладені папки переміщуються разом із нею.
labels-sheet-rename-server = Перейменовується й переміщується і на вашому поштовому сервері. Вкладені мітки переміщуються разом із нею.
labels-sheet-new-jmap = Мітки зберігаються на вашому поштовому сервері: її буде створено й там.
labels-sheet-new-server = Її буде створено й на вашому поштовому сервері.
labels-sheet-rename-gmail = Змінюється і в Gmail. Вкладені мітки переміщуються разом із нею.
labels-sheet-new-gmail-apply = Її буде додано до цієї розмови й до списку міток Gmail.
labels-sheet-new-gmail = Її буде додано до списку міток Gmail.
labels-cancel = Скасувати
labels-save = Зберегти
labels-create = Створити
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Обліковий запис
labels-all-accounts = Усі облікові записи
labels-color = Колір
labels-color-kept-here = Її колір зберігається на цьому комп’ютері.
labels-color-kept-partly = Gmail зберігає її колір; інші облікові записи зберігають його на цьому комп’ютері.
labels-nest-under = Вкласти в
labels-no-parent-folder = Без батьківської папки
labels-no-parent-label = Без батьківської мітки
labels-proton-folders = Папки
labels-proton-labels = Мітки

## Notices after making or applying a label. { $name } is the label's name.

labels-created = Створено «{ $name }».
labels-labelled = Додано мітку «{ $name }».
labels-every-account-has = «{ $name }» уже є в кожному обліковому записі.
labels-created-everywhere = «{ $name }» створено в кожному обліковому записі.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = «{ $name }» не створено. { $refused }
labels-created-not-everywhere = «{ $name }» створено, але не в { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Блокуйте по одному відправнику.
labels-block-open-first = Відкрийте розмову, щоб заблокувати її відправника.
labels-unblock-offline = Для розблокування потрібне з’єднання.
labels-unblocked = { $name } розблоковано
labels-blocked = { $name } заблоковано
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = Переміщено у «Вхідні». Відправника розблоковано.
