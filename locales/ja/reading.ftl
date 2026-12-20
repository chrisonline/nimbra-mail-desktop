# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = 完了
reading-delete = 削除
reading-mark-done = 完了にする
reading-snooze = スヌーズ
reading-star = スターを付ける
reading-remove-star = スターを外す
reading-add-label = ラベルを追加
reading-move-to = 移動
reading-move-to-trash = ゴミ箱に入れる
# In Drafts, the trash button deletes the draft.
reading-discard-draft = 下書きを破棄
reading-more-actions = その他のアクション
reading-back-to-list = リストに戻る
reading-toggle-list = メッセージリストを表示/非表示
reading-edit-draft = 下書きを編集
reading-edit-draft-tip = この下書きをエディタで開く
reading-previous-thread = 前の会話
reading-next-thread = 次の会話

## A message's header

reading-reply-to-message = このメッセージに返信
reading-reply-all-to-message = このメッセージに全員返信
reading-forward-message = このメッセージを転送
reading-text-size = 文字サイズ
reading-message-actions = このメッセージのその他のアクション
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = { $when }まで
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = 宛先：{ $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = 宛先：{ $first }、{ $second }、ほか{ $n }人
reading-to-you = 宛先：自分
reading-to-undisclosed = 宛先：非公開の受信者
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = 自分
# The sender, when it is one of the user's own addresses without a name.
reading-me = 自分

## The details card under a message's header

reading-field-from = 差出人
reading-field-to = 宛先
reading-field-cc = Cc
reading-field-reply-to = 返信先
reading-field-date = 日付
# The header as text, copied by "Copy all": one line each.
reading-copied-from = 差出人：{ $value }
reading-copied-to = 宛先：{ $value }
reading-copied-cc = Cc：{ $value }
reading-copied-reply-to = 返信先：{ $value }
reading-copied-date = 日付：{ $value }
# A pill beside the user's own address.
reading-you = 自分
reading-copied = コピーしました
reading-copy-all = すべてコピー
reading-copy-address = アドレスをコピー
reading-copy-date = 日付をコピー
reading-code = 確認コード
reading-copy-code = コードをコピー

## Attachments

reading-quick-look = クイックルック
reading-show-in-folder = フォルダで表示
reading-add-to-calendar = カレンダーに追加
reading-event-all-day = 終日
reading-event-range = { $start } – { $end }
reading-event-cancelled = キャンセル済み
reading-event-join = 参加
reading-event-copy-phone = 番号をコピー
reading-saved = 保存済み
reading-save-ask = 保存…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = { $folder }に保存しました
reading-save-to = { $folder }に保存
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = ファイル
reading-attachments-need-account = 添付ファイルを扱うには、接続済みのアカウントが必要です。
reading-preview-failed = ファイルをプレビューできませんでした：{ $error }
reading-save-failed = 添付ファイルを保存できませんでした：{ $error }
reading-ask-save-failed = 保存先を確認できませんでした：{ $error }
reading-download-failed = 添付ファイルを取得できませんでした：{ $error }
reading-open-not-what-it-says = この添付ファイルは名前と中身が一致しないため、開きませんでした。
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder }が見つからないため、ダウンロードに保存しました。

## The thread

reading-remove-label = ラベルを外す
reading-in-trash-own-server = ゴミ箱にあります。一定期間後にメールサーバーが削除する場合があります。
reading-in-trash-gmail = ゴミ箱にあります。30日後にGmailが完全に削除します。
reading-restore = 復元
reading-in-spam = このメッセージは迷惑メールにあります。リンクや添付ファイルに注意してください。
reading-not-spam = 迷惑メールではない
reading-unsubscribe = 登録解除
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = 登録解除のためにブラウザで{ $host }を開きます
reading-unsubscribe-opens-page = 登録解除のためにブラウザでリストのページを開きます
reading-unsubscribe-prepares = 送信用の登録解除メールを用意します
reading-unsubscribe-invalid = このリストの登録解除アドレスは無効です。
reading-unsubscribe-busy = 作成中のメッセージを完了するか閉じてから、もう一度「登録解除」をクリックしてください。
reading-expand-all = すべて展開
reading-collapse-all = すべて折りたたむ
# The button on a reply's quoted history.
reading-quoted-show = 省略された内容を表示
reading-quoted-hide = 展開した内容を隠す
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
       *[other] ゴミ箱以外のメッセージ{ $n }件
    }
reading-aside-not-in-spam =
    { $n ->
       *[other] 迷惑メール以外のメッセージ{ $n }件
    }
reading-aside-deleted =
    { $n ->
       *[other] 削除済みのメッセージ{ $n }件
    }
reading-aside-in-spam =
    { $n ->
       *[other] 迷惑メール内のメッセージ{ $n }件
    }
reading-aside-in-trash-or-spam =
    { $n ->
       *[other] ゴミ箱または迷惑メール内のメッセージ{ $n }件
    }
reading-aside-show = 表示
reading-message-deleted = 削除済み
reading-message-in-spam = 迷惑メール内
reading-aside-hide = 隠す
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
       *[other] 非表示のメッセージ{ $n }件
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = 差出人：{ $names }
reading-senders-two = { $a }、{ $b }
reading-senders-three = { $a }、{ $b }、{ $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
       *[other] { $a }、{ $b }、ほか{ $n }人
    }

## A message's body

reading-long-message = このメッセージは長いため、残りは表示されていません。
reading-show-whole-message = メッセージ全体を表示
reading-images-hidden = プライバシー保護のため、リモート画像は非表示になっています。
reading-load-images = 画像を読み込む
reading-images-off = リーダー表示では画像が非表示になっています。
reading-show-images = 画像を表示
reading-images-shown = リーダー表示で画像を表示しています。
reading-hide-images = 画像を非表示
reading-images-always-from = { $sender } は常に読み込む
reading-images-unverified = Nimbra はこの送信者を確認できませんでした。
reading-images-failed = このメールは送信者の確認に合格しなかったため、画像は自動では読み込まれません。
# An image that is not shown, with its description.
reading-image-alt = 画像：{ $alt }
reading-no-content = 内容なし
reading-load-failed = このメッセージを読み込めませんでした。
reading-show-failed = このメッセージを表示できませんでした。
reading-try-again = もう一度試す
# The AI summary over a thread, and how many messages it sums up.
reading-brief = 要約
reading-brief-from =
    { $n ->
       *[other] { $n }件のメッセージから
    }

## Notices

reading-no-html = このメッセージには表示できるHTML版がありません。
reading-original-unavailable = このシステムではオリジナル表示を利用できません。
reading-still-loading = メッセージをまだ読み込み中です。しばらくしてからもう一度お試しください。

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = { $date }にNimbraからプリント
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
       *[other] 会話 · { $n }件のメッセージ
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = メッセージ { $place }/{ $n }
reading-print-message = メッセージ
reading-print-no-subject = （件名なし）
# Who a printed message went to; { $names } is a list of names.
reading-print-to = 宛先：{ $names }
reading-print-cc = Cc：{ $names }
reading-print-opened-pdf = このデスクトップには印刷ダイアログがないため、PDF として開きました。そこから印刷してください。
reading-print-failed = 印刷の準備ができませんでした。しばらくしてからもう一度お試しください。

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = このメッセージは大きすぎるため、ここには表示できません。

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = 署名済み
reading-smime-signed-encrypted = 署名・暗号化済み
reading-smime-unverified = 署名未検証
reading-smime-mismatch = 署名者が不一致
reading-smime-invalid = 署名が無効
reading-smime-encrypted = 暗号化済み
reading-smime-locked = 復号できません
reading-smime-trusted-detail = 署名は有効で、証明書は信頼されています。メッセージは署名後に変更されていません。
reading-smime-unverified-detail = 署名は有効ですが、証明書の発行元はこの{ -device }で信頼されていません。
reading-smime-mismatch-detail = 署名は有効ですが、証明書は差出人とは別のアドレスのものです。
reading-smime-invalid-detail = メッセージが署名後に変更されたか、署名が破損しています。
reading-smime-encrypted-detail = このメッセージはあなた宛てに暗号化され、この{ -device }で復号されました。
reading-smime-locked-detail = このメッセージは、この{ -device }にない証明書宛てに暗号化されています。読むには、設定で証明書を読み込んでください。

reading-view-eml = ソースを表示
reading-source-title = メッセージのソース
reading-source-tab-full = メッセージ全体
reading-source-tab-headers = ヘッダー
reading-source-copy-eml = ソースをコピー
reading-source-copy-headers = ヘッダーをコピー
reading-source-save-eml = ソースを保存
reading-source-loading = ソースを読み込んでいます…
reading-source-unavailable = このメッセージのソースは利用できません。
reading-source-failed = ソースを読み込めませんでした: { $error }
reading-source-truncated = 表示を軽快に保つため、最初の 256 KB のみ表示しています。全体には「ソースをコピー」または「ソースを保存」を使ってください。
reading-source-too-large = このメッセージは 10 MB を超えるため、クリップボードにコピーしませんでした。「ソースを保存」を使ってください。
reading-source-copied = ソースをコピーしました
reading-source-saved = { $name } を保存しました
