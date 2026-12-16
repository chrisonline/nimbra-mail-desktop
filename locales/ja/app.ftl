# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = 表示
app-cancel = キャンセル
app-settings-window = 設定

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = { -secrets }からサインイン情報を読み取れませんでした。何も削除されておらず、サインインしたままです。もう一度お試しください。{ $os ->
        [linux] デスクトップ
       *[other] { -os }
    }から確認された場合は、アクセスを許可してください。
app-keychain-waiting = { $os ->
        [linux] デスクトップ
       *[other] { -os }
    }がパスワードまたは許可を求めている可能性があります。別のウインドウの後ろに隠れているかもしれません。応答があり次第、Nimbraは続行します。
app-store-unavailable = この{ -device }に保存されたデータを開けませんでした。何も削除されていません。{ $os ->
        [macos] キーチェーン
        [windows] 資格情報マネージャー
       *[linux] キーリング
    }へのアクセスを許可して、Nimbraを開き直してください。
app-keyring-unavailable = サインイン情報を保存または読み取れません。キーリングが起動しませんでした。GNOME Keyring、KWallet、KeePassXC など Secret Service を提供するキーリングをインストールまたは起動してから、もう一度お試しください。

## Mailbox names, as titles.

app-view-all-inboxes = すべての受信ボックス
app-view-inbox = 受信ボックス
app-view-primary = メイン
app-view-updates = 新着
app-view-promotions = プロモーション
app-view-social = ソーシャル
app-view-starred = スター付き
app-view-snoozed = スヌーズ中
app-view-reminders = リマインダー
app-view-scheduled = 送信予定
app-view-drafts = 下書き
app-view-sent = 送信済み
app-view-done = 完了
app-view-all-mail = すべてのメール
app-view-important = 重要
app-view-spam = 迷惑メール
app-view-trash = ゴミ箱
app-view-search = 検索
# A label whose name is not known yet.
app-view-label = ラベル

## Search fields.

app-search-placeholder = メールを検索
app-finder-placeholder = メール、人、件名を検索
app-palette-placeholder = コマンド、メールボックス、検索語を入力
app-label-name = ラベル名

## Notices.

app-list-changed = その間にリストが変わったため、何も実行されませんでした。
# { $whose } is the account’s address.
app-other-sign-in-expired = { $whose }のサインインの有効期限が切れました。そのアカウントに切り替えて、もう一度接続してください。
app-another-sign-in-expired = 別のアカウントのサインインの有効期限が切れました。そのアカウントに切り替えて、もう一度接続してください。
app-microsoft-expired = Microsoftのサインインの有効期限が切れました。続けるには、もう一度サインインしてください。
app-password-refused = サーバーがこのアカウントのパスワードを受け付けなくなりました。続けるには、もう一度サインインしてください。
app-token-refused = サーバーがこのアカウントのAPIトークンを受け付けなくなりました。続けるには、もう一度サインインしてください。
app-google-expired = Googleのサインインの有効期限が切れました。続けるには、もう一度接続してください。

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
       *[other] { $n }件を完全に削除しますか？
    }
app-delete-forever-body = サーバーから完全に削除されます。この操作は取り消せません。
app-delete-forever = 完全に削除
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = { $name }を許可しますか？
app-allow-assistant-body = { $name }がNimbraのアシスタントツールを使おうとしています。アクセスできるのは「設定 › アシスタント MCP」でオンにしたアカウントだけで、何かを送信する前には必ずNimbraが確認します。読み取られたメールは、そのアシスタントの提供元に送られます。
app-allow-assistant = 許可
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = { $name }の代わりに送信しますか？
app-assistant-send-body = { $name }が{ $account }から送るメッセージを作成しました。そのまま送信するか、先に編集してください。送信後も数秒間は取り消せます。
app-assistant-send = 送信
app-assistant-edit = 編集
app-assistant-send-new = 新規
app-assistant-send-from = 差出人
app-assistant-send-to = 宛先
app-assistant-send-cc = Cc
app-assistant-send-bcc = Bcc
app-assistant-send-subject = 件名
app-assistant-send-files = ファイル
app-assistant-sending = { $name }の代わりに送信中…
app-assistant-unsent = 送信されていません。下書きは「下書き」に残っています。
app-full-access-title = もう1つ許可が必要です
app-full-access-body = 完全に削除するには、Googleのメールへのフルアクセスが必要です。Nimbraは必要になるまでこの許可を求めません。許可するためにブラウザでGoogleが開きます。許可するまで何も削除されません。
app-full-access-continue = ブラウザで続ける
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] 迷惑メールを空にしますか？
       *[trash] ゴミ箱を空にしますか？
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [1] 迷惑メール内のすべてがサーバーから完全に削除されます。この操作は取り消せません。
           *[other] { $n }個すべてのアカウントで、迷惑メール内のすべてがサーバーから完全に削除されます。この操作は取り消せません。
        }
       *[trash] { $n ->
            [1] ゴミ箱内のすべてがサーバーから完全に削除されます。この操作は取り消せません。
           *[other] { $n }個すべてのアカウントで、ゴミ箱内のすべてがサーバーから完全に削除されます。この操作は取り消せません。
        }
    }
app-empty-bin = { $bin ->
        [spam] 迷惑メールを空にする
       *[trash] ゴミ箱を空にする
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = 「{ $name }」を削除しますか？
app-delete-folder-body = このアカウントのサーバー上のフォルダです。中のメールも一緒に削除されます。
app-delete-label-body = ラベルはGmailから削除されます。ラベルが付いていたメールはそのまま残ります。
app-delete-proton-label-body = ラベルはProton Mailから削除されます。ラベルが付いていたメールはそのまま残ります。
app-delete-proton-folder-body = フォルダはProton Mailから削除されます。中のメールは「すべてのメール」に残ります。
app-delete-folder = フォルダを削除
app-delete-label = ラベルを削除
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [1] このアカウントから削除されます：
       *[other] { $n }個のアカウントにあります。削除するアカウントを選んでください：
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = もう一度サインイン
app-status-sign-in = サインイン
app-status-microsoft-ended = Microsoftがこのアカウントのサインインを終了しました。もう一度サインインするために、ブラウザでMicrosoftが開きます。
app-status-waiting-microsoft = Microsoftを待っています
app-status-waiting-google = Googleを待っています
app-status-finish-in-browser = ブラウザでサインインを完了してから、ここに戻ってきてください。
app-status-google-app-password = Googleがこのアカウントのアプリパスワードを受け付けなくなりました。新しいアプリパスワードでもう一度サインインしてください。
app-status-jmap-password = サーバーがこのアカウントのパスワードを受け付けなくなりました。もう一度サインインするか、サーバーが発行している場合はアプリパスワードかAPIキーを使ってください。
app-status-jmap-token = サーバーがこのアカウントのAPIトークンを受け付けなくなりました。新しいトークンでもう一度サインインしてください。
app-status-own-servers = メールサーバーがこのアカウントのパスワードを受け付けなくなりました。もう一度サインインするか、2段階認証を使っている場合はアプリパスワードを使ってください。
app-status-connect = 受信ボックスを接続
app-status-first-gmail = Googleアカウントのアプリパスワードを使ってGmailを、またはほかのアドレスを追加します。メールは暗号化され、この{ -device }に保存されます。
app-status-add-gmail = Gmailを追加
app-status-google = サインインするために、ブラウザでGoogleが開きます。Nimbraはメールを読んでアーカイブし、作成したメールを送信できます。メールを完全に削除するときは、先にGoogleに許可を求めます。
app-status-connect-gmail = Gmailを接続
app-status-failed = 問題が起きました
app-status-try-again = もう一度試す
app-status-waiting-secrets = { $os ->
        [macos] キーチェーンを待っています
        [windows] 資格情報マネージャーを待っています
       *[linux] キーリングを待っています
    }
app-status-fetching = 受信ボックスを取得しています
app-status-few-seconds = 数秒かかります。
app-welcome-private = Nimbraはプロバイダ経由でサインインします。メールは暗号化され、この{ -device }に保存されます。
app-status-other-address = 別のアドレスを使う
app-google-before = 以前Googleでサインインしましたか？
app-use-google-sign-in = Googleサインインを使う
app-google-stuck = Googleのページから進めませんか？
app-use-app-password = アプリパスワードを使う

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = 通知は正常に動作しています。
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
       *[other] ほかに{ $n }件の新着メッセージ
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = まだ返信がありません
app-mailbox-back-from-snooze = スヌーズから戻りました
app-mailbox-not-checked = { $n ->
       *[other] { $n }個のアカウントを確認できませんでした。残りを表示しています。
    }
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = 下書きは削除されませんでした：{ $error }
app-mailbox-account-offline = そのアカウントはオフラインです。オンラインに戻ると変更が反映されます。

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = 送信元のアカウントを追加するか、代わりにレポートをコピーしてください。
app-diagnostics-composing = 作成中のメッセージを完了するか閉じてから、もう一度お試しください。
app-diagnostics-not-opened = メッセージを開けませんでした。代わりにレポートをコピーしてください。
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    何が起きましたか？そのとき何をしていましたか？{"\u000A"}{"\u000A"}{"\u000A"}診断レポートを添付しています。メール、アドレス、パスワードは含まれていません。

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = このMacの連絡先から、アドレスを候補に表示し、検索で人を見つけ、写真を表示します。どこにも送信されません。
app-contacts-restricted = このMacではApple連絡先を利用できません。
app-contacts-denied = Nimbraは連絡先の読み取りを許可されていません。システム設定で許可できます。
app-contacts-not-asked = Nimbraが連絡先を読み取るには、許可が必要です。
app-contacts-waiting = macOSがアクセスの許可を求めるのを待っています。
app-contacts-not-read = 連絡先を読み取れませんでした。
app-contacts-reading = 連絡先を読み取っています。
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] このMacにはメールアドレスのある連絡先がありません。
       *[other] メールアドレスのある連絡先：{ $count }件。
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = { $date }まで保存済み
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
       *[other] 取得中：これまでに{ $count }件の会話
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
       *[other] メッセージをダウンロード中：残り{ $count }件の会話
    }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = ダウンロード

## The loading screen, while the first load waits for the server.

app-loading-slow = メールサーバーの応答に時間がかかっています。大きなメールボックスでは、初回に数分かかることがあります。Nimbraは自動的に再試行するので、操作は必要ありません。
app-loading-rate-limited = メールサービスから、少し速度を落とすよう求められました。自動的に再試行するので、操作は必要ありません。

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit). { $account } is its address.
app-cooldown-card = { $account } の同期を一時停止中：メールサービスの上限に達しました
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = { $time } 後に再試行
# The same, once the wait is over and it is being checked.
app-cooldown-now = 再試行中…
# The notification when that starts.
app-cooldown-title = 同期を一時停止しました
app-cooldown-body = { $account } がメールサービスの上限に達しました。Nimbraは { $time } 後に自動的に再試行します。
