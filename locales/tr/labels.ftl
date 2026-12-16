# Labels and folders: making, editing, deleting, applying them, and blocking senders.

# Notices after deleting a label (or, on a server of its own, a folder).
labels-folder-deleted = Klasör silindi.
labels-label-deleted = Etiket silindi.

# Deleting a label every account has: under each account, what deleting it there does.
labels-delete-folder-detail = Bir klasör: içindeki postalar da silinir.
labels-delete-label-detail = Etiketin olduğu postalar kalır.

labels-need-connection = Etiketler için bağlı bir hesap gerekir.
labels-one-account = Bir etiket tek bir hesaba aittir: etiketlemek için tek bir hesaptan görüşmeler seçin.
labels-leaving-offline = Buradan gelen kutusuna taşımak için bağlantı gerekir.

## The sheet that makes or edits a label or folder

# Placeholders of its name field.
labels-folder-name = Klasör adı
labels-label-name = Etiket adı
# Its titles.
labels-edit-folder = Klasörü düzenle
labels-edit-label = Etiketi düzenle
labels-new-folder = Yeni klasör
labels-new-label = Yeni etiket
# The line under the sheet's fields, saying where the label or folder is made or changed.
labels-sheet-rename-every = Bulunduğu her hesapta, posta sunucularında da yeniden adlandırılır. İçindeki etiketler de onunla taşınır.
labels-sheet-new-every = Henüz bulunmadığı her hesapta oluşturulur: posta sunucularında ve Gmail’de.
labels-sheet-rename-folder = Posta sunucunuzda da yeniden adlandırılır ve taşınır. İçindeki klasörler de onunla taşınır.
labels-sheet-rename-server = Posta sunucunuzda da yeniden adlandırılır ve taşınır. İçindeki etiketler de onunla taşınır.
labels-sheet-new-jmap = Etiketler posta sunucunuzda tutulur: orada da oluşturulur.
labels-sheet-new-server = Posta sunucunuzda da oluşturulur.
labels-sheet-rename-gmail = Gmail’de de değiştirilir. İçindeki etiketler de onunla taşınır.
labels-sheet-new-gmail-apply = Bu görüşmeye ve Gmail’in etiket listesine eklenir.
labels-sheet-new-gmail = Gmail’in etiket listesine eklenir.
labels-cancel = Vazgeç
labels-save = Kaydet
labels-create = Oluştur
# The sheet's fields: which account it is made in, its color, and the label it goes inside.
labels-account = Hesap
labels-all-accounts = Tüm hesaplar
labels-color = Renk
labels-color-kept-here = Rengi bu bilgisayarda tutulur.
labels-color-kept-partly = Rengini Gmail tutar; diğer hesaplar için bu bilgisayarda tutulur.
labels-nest-under = Şunun altına yerleştir
labels-no-parent-folder = Üst klasör yok
labels-no-parent-label = Üst etiket yok
labels-proton-folders = Klasörler
labels-proton-labels = Etiketler

## Notices after making or applying a label. { $name } is the label's name.

labels-created = “{ $name }” oluşturuldu.
labels-labelled = “{ $name }” etiketi uygulandı.
labels-every-account-has = Tüm hesaplarda “{ $name }” zaten var.
labels-created-everywhere = “{ $name }” tüm hesaplarda oluşturuldu.
# { $refused } lists the accounts that refused it, each "address: the server's error".
labels-not-created = “{ $name }” oluşturulmadı. { $refused }
labels-created-not-everywhere = “{ $name }” oluşturuldu, ancak şuralarda değil: { $refused }

## Blocking senders. { $name } is the sender's name or address.

labels-block-one-sender = Bir seferde tek bir göndereni engelleyin.
labels-block-open-first = Göndereni engellemek için görüşmeyi açın.
labels-unblock-offline = Engeli kaldırmak için bağlantı gerekir.
labels-unblocked = Engeli kaldırıldı: { $name }
labels-blocked = Engellendi: { $name }
# The Undo pill after moving a conversation out of Blocked, which unblocks its sender too.
labels-moved-unblocked = Gelen kutusuna taşındı. Gönderenin engeli kaldırıldı.
