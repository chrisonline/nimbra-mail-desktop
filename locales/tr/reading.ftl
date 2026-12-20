# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Bitti
reading-delete = Sil
reading-mark-done = Bitti olarak işaretle
reading-snooze = Ertele
reading-star = Yıldızla
reading-remove-star = Yıldızı kaldır
reading-add-label = Etiket ekle
reading-move-to = Taşı
reading-move-to-trash = Çöp kutusuna taşı
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Taslağı sil
reading-more-actions = Diğer eylemler
reading-back-to-list = Listeye dön
reading-toggle-list = İleti listesini göster veya gizle
reading-edit-draft = Taslağı düzenle
reading-edit-draft-tip = Bu taslağı düzenleyicide aç
reading-previous-thread = Önceki görüşme
reading-next-thread = Sonraki görüşme

## A message's header

reading-reply-to-message = Bu iletiyi yanıtla
reading-reply-all-to-message = Bu iletide tümünü yanıtla
reading-forward-message = Bu iletiyi ilet
reading-text-size = Metin boyutu
reading-message-actions = Bu ileti için diğer eylemler
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Bitiş: { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = kime: { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = kime: { $first }, { $second } ve { $n } kişi daha
reading-to-you = kime: siz
reading-to-undisclosed = kime: gizli alıcılar
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = ben
# The sender, when it is one of the user's own addresses without a name.
reading-me = Ben

## The details card under a message's header

reading-field-from = Kimden
reading-field-to = Kime
reading-field-cc = Bilgi
reading-field-reply-to = Yanıt adresi
reading-field-date = Tarih
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Kimden: { $value }
reading-copied-to = Kime: { $value }
reading-copied-cc = Bilgi: { $value }
reading-copied-reply-to = Yanıt adresi: { $value }
reading-copied-date = Tarih: { $value }
# A pill beside the user's own address.
reading-you = Siz
reading-copied = Kopyalandı
reading-copy-all = Tümünü kopyala
reading-copy-address = Adresi kopyala
reading-copy-date = Tarihi kopyala
reading-code = Doğrulama kodu
reading-copy-code = Kodu kopyala

## Attachments

reading-quick-look = Hızlı Bakış
reading-show-in-folder = Klasörde Göster
reading-add-to-calendar = Takvime ekle
reading-event-all-day = Tüm gün
reading-event-range = { $start } – { $end }
reading-event-cancelled = İptal edildi
reading-event-join = Katıl
reading-event-copy-phone = Numarayı kopyala
reading-saved = Kaydedildi
reading-save-ask = Kaydet…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = { $folder } klasörüne kaydedildi
reading-save-to = { $folder } klasörüne kaydet
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = DOSYA
reading-attachments-need-account = Ekler için bağlı bir hesap gerekir.
reading-preview-failed = Dosya önizlenemedi: { $error }
reading-save-failed = Ek kaydedilemedi: { $error }
reading-ask-save-failed = Nereye kaydedileceği sorulamadı: { $error }
reading-download-failed = Ek alınamadı: { $error }
reading-open-not-what-it-says = Bu ekin içeriği adıyla uyuşmadığı için açılmadı.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } klasörü bulunamadığı için İndirilenler’e kaydedildi.

## The thread

reading-remove-label = Etiketi kaldır
reading-in-trash-own-server = Çöp Kutusu’nda. Posta sunucunuz bir süre sonra silebilir.
reading-in-trash-gmail = Çöp Kutusu’nda. Gmail 30 gün sonra kalıcı olarak siler.
reading-restore = Geri yükle
reading-in-spam = Bu ileti Spam’de. Bağlantılarına ve eklerine dikkat edin.
reading-not-spam = Spam değil
reading-unsubscribe = Abonelikten çık
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Abonelikten çıkmak için tarayıcınızda { $host } adresini açar
reading-unsubscribe-opens-page = Abonelikten çıkmak için listenin sayfasını tarayıcınızda açar
reading-unsubscribe-prepares = Göndermeniz için bir abonelikten çıkma e-postası hazırlar
reading-unsubscribe-invalid = Bu listenin abonelikten çıkma adresi geçerli değil.
reading-unsubscribe-busy = Yazdığınızı bitirin veya kapatın, sonra Abonelikten çık’a yeniden tıklayın.
reading-expand-all = Tümünü genişlet
reading-collapse-all = Tümünü daralt
# The button on a reply's quoted history.
reading-quoted-show = Kırpılan içeriği göster
reading-quoted-hide = Genişletilen içeriği gizle
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] Çöp Kutusu’nda olmayan { $n } ileti
       *[other] Çöp Kutusu’nda olmayan { $n } ileti
    }
reading-aside-not-in-spam =
    { $n ->
        [one] Spam’de olmayan { $n } ileti
       *[other] Spam’de olmayan { $n } ileti
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } silinmiş ileti
       *[other] { $n } silinmiş ileti
    }
reading-aside-in-spam =
    { $n ->
        [one] Spam’de { $n } ileti
       *[other] Spam’de { $n } ileti
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] Çöp Kutusu’nda veya Spam’de { $n } ileti
       *[other] Çöp Kutusu’nda veya Spam’de { $n } ileti
    }
reading-aside-show = Göster
reading-message-deleted = Silindi
reading-message-in-spam = Spam’de
reading-aside-hide = Gizle
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } gizli ileti
       *[other] { $n } gizli ileti
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = gönderen: { $names }
reading-senders-two = { $a } ve { $b }
reading-senders-three = { $a }, { $b } ve { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } ve { $n } kişi daha
       *[other] { $a }, { $b } ve { $n } kişi daha
    }

## A message's body

reading-long-message = Bu ileti uzun olduğu için geri kalanı gösterilmiyor.
reading-show-whole-message = İletinin tamamını göster
reading-images-hidden = Gizliliğinizi korumak için uzak resimler gizlendi.
reading-load-images = Resimleri yükle
reading-images-off = Okuyucu görünümünde resimler gizli.
reading-show-images = Resimleri göster
reading-images-shown = Okuyucu görünümünde resimler gösteriliyor.
reading-hide-images = Resimleri gizle
reading-images-always-from = Her zaman: { $sender }
reading-images-unverified = Nimbra bu göndereni doğrulayamadı.
reading-images-failed = Bu e-posta göndereninin denetiminden geçemedi, bu yüzden görselleri otomatik olarak yüklenmeyecek.
# An image that is not shown, with its description.
reading-image-alt = Resim: { $alt }
reading-no-content = İçerik yok
reading-load-failed = Bu ileti yüklenemedi.
reading-show-failed = Bu ileti gösterilemedi.
reading-try-again = Yeniden dene
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Özet
reading-brief-from =
    { $n ->
        [one] { $n } iletiden
       *[other] { $n } iletiden
    }

## Notices

reading-no-html = Bu iletinin gösterilecek bir HTML sürümü yok.
reading-original-unavailable = Orijinal görünüm bu sistemde kullanılamıyor.
reading-still-loading = İleti hâlâ yükleniyor. Birazdan yeniden deneyin.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Nimbra’dan yazdırıldı: { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Görüşme · { $n } ileti
       *[other] Görüşme · { $n } ileti
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = İleti { $place } / { $n }
reading-print-message = İleti
reading-print-no-subject = (konu yok)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = kime: { $names }
reading-print-cc = bilgi: { $names }
reading-print-opened-pdf = Bu masaüstünde yazdırma penceresi yok, bu yüzden PDF olarak açıldı. Oradan yazdırın.
reading-print-failed = Sayfalar yazdırmaya hazırlanamadı. Birazdan yeniden deneyin.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Bu ileti burada gösterilemeyecek kadar büyük.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = İmzalı
reading-smime-signed-encrypted = İmzalı ve şifreli
reading-smime-unverified = İmza doğrulanmadı
reading-smime-mismatch = İmzalayan eşleşmiyor
reading-smime-invalid = İmza geçersiz
reading-smime-encrypted = Şifreli
reading-smime-locked = Şifre çözülemiyor
reading-smime-trusted-detail = İmza geçerli ve sertifikası güvenilir. İleti imzalandığından beri değişmedi.
reading-smime-unverified-detail = İmza geçerli, ancak sertifikası bu { -device } tarafından güvenilmeyen bir yetkiliden geliyor.
reading-smime-mismatch-detail = İmza geçerli, ancak sertifikası gönderenin adresi için değil, başka bir adres için.
reading-smime-invalid-detail = İleti imzalandıktan sonra değişti ya da imza bozuk.
reading-smime-encrypted-detail = Bu ileti sizin için şifrelendi ve bu { -device } üzerinde şifresi çözüldü.
reading-smime-locked-detail = Bu ileti, bu { -device } üzerinde olmayan bir sertifika için şifrelenmiş. Okumak için sertifikayı Ayarlar’da içe aktarın.

reading-view-eml = Kaynağı görüntüle
reading-source-title = İleti kaynağı
reading-source-tab-full = İletinin tamamı
reading-source-tab-headers = Üstbilgiler
reading-source-copy-eml = Kaynağı kopyala
reading-source-copy-headers = Üstbilgileri kopyala
reading-source-save-eml = Kaynağı kaydet
reading-source-loading = Kaynak yükleniyor…
reading-source-unavailable = Bu ileti için kaynak kullanılamıyor.
reading-source-failed = Kaynak yüklenemedi: { $error }
reading-source-truncated = Görüntüleyicinin akıcı kalması için ilk 256 KB gösteriliyor. İletinin tamamı için Kaynağı kopyala veya Kaynağı kaydet kullanın.
reading-source-too-large = Bu ileti 10 MB boyutundan büyük olduğu için panoya kopyalanmadı. Bunun yerine Kaynağı kaydet kullanın.
reading-source-copied = Kaynak kopyalandı
reading-source-saved = { $name } kaydedildi
