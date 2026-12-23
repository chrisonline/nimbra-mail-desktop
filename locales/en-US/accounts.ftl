# Accounts: signing in and out, adding and removing them, and their pictures.

accounts-convert-jmap = Switch to JMAP
accounts-convert-wait = Finish drafts and pending changes first.
accounts-convert-later = Clear schedules and snoozes first.
accounts-convert-failed = Couldn’t switch. IMAP is unchanged.
accounts-convert-busy = The last switch is still finishing. Try again in a moment.
accounts-convert-restart = Restart Nimbra to finish the last switch, then try again.
accounts-convert-save = Switch interrupted. IMAP data kept.
accounts-check-jmap = Check for JMAP
accounts-checking-jmap = Checking for JMAP…
accounts-jmap-missing = This server doesn’t offer JMAP.
accounts-jmap-unreachable = Couldn’t reach the server to check for JMAP.
accounts-jmap-found = This server also offers JMAP.
accounts-protocol = Protocol

accounts-no-microsoft = This account signs in with Microsoft, which is not set up on this { -device } (NIMBRA_MICROSOFT_CLIENT_ID).
accounts-google-not-set-up = Adding a Gmail account needs the Google sign-in set up first.
accounts-sign-in-other = Sign in to the other account in your browser.
# { $error } is what went wrong, as the engine or server said it.
accounts-not-added = No account was added: { $error }
accounts-already-there = That account is already in Nimbra.
accounts-picture-not-yet = Nimbra can’t keep a picture for this account yet. Try again in a moment.
# The button of the file picker for an account’s picture.
accounts-choose = Choose
accounts-continues-in-browser = Nimbra continues in its main window and your browser.
accounts-allow-profile = Allow your profile in your browser, then come back.
accounts-photo-not-added = The photo was not added: { $error }
accounts-allow-deletion = Allow permanent deletion in your browser, then come back.
accounts-nothing-deleted = Nothing was deleted: { $error }
accounts-cleared = Cleared the mail kept on this { -device }. It is downloaded again as needed.
accounts-still-sending = A message from this account is still being sent. Sign out again in a moment.
# { $email } is the account’s address.
accounts-removed = Removed { $email }. Its mail was removed from this { -device }.
# { $email } is the account’s address.
accounts-turned-off = Turned off { $email }. Turn it on again in Settings › Accounts.
accounts-still-sending-off = A message from this account is still being sent. Turn it off again in a moment.
accounts-signed-out-other = Signed out of that account. Its mail was removed from this { -device }.
accounts-signed-out = Signed out. The mail kept on this { -device } was removed.
accounts-picture-not-opened = Nimbra could not open that file. Choose another picture.
accounts-picture-not-read = Nimbra could not read that file. Choose another picture.

## Adding an account, or signing in to one again: the cards and the form.

accounts-private = Private by default.
accounts-add-inbox = Add an inbox
accounts-add-another-inbox = Add another inbox
accounts-another-address = Another address
accounts-close = Close
# Settings › Accounts, the page the form is on: the back link and the page’s title.
accounts-accounts = Accounts
accounts-add-account = Add account
accounts-card-google = Gmail and Google Workspace. Sign in on Google’s page.
accounts-card-google-app-password = Gmail, with an app password from your Google Account.
accounts-card-microsoft = Outlook.com, Hotmail and Microsoft 365. Sign in on Microsoft’s page.
accounts-card-proton = Proton Mail without Bridge. Your mail is decrypted on this { -device }.
accounts-card-other = Fastmail, iCloud, Zoho or your own domain. Nimbra finds the servers.
accounts-fastmail-title = Fastmail signs in with an API token
accounts-fastmail-body = Make one in Fastmail’s settings with access to Mail, and to Email submission so Nimbra can send. Your password stays with Fastmail.
accounts-jmap-title = This server has JMAP
accounts-jmap-body = Sign in with your password. Where your provider makes app passwords or API keys, one of those works too.
# Proton's form, over its fields: first, then what Proton asks for besides, one at a time.
accounts-proton-title = Nimbra opens Proton Mail without Bridge
accounts-proton-body = Your password isn’t sent: Proton only gets proof that you know it. Your mail is decrypted on this { -device }.
accounts-proton-human-title = Proton wants to know you’re a person
accounts-proton-human-body = Solve the CAPTCHA on Proton’s page, then come back and go on here.
accounts-proton-human-open = Open Proton’s page
accounts-proton-owner-title = Proton checks that this account is yours
# $to: where Proton sent the code, an address or number, partly hidden.
accounts-proton-owner-body = Proton sent a code to { $to }. Type it here.
accounts-proton-owner-type = Type the code Proton sent you.
accounts-proton-wrong-owner-code = That code didn’t work. Proton sent you a new one.
accounts-proton-code-title = Two-step sign-in
accounts-proton-code-body = Type the code your authenticator app shows for Proton.
accounts-proton-code = Code
accounts-proton-mailbox-title = This mailbox has its own password
accounts-proton-mailbox-body = Your Proton account uses two passwords. Type the second one, which unlocks your mail.
accounts-proton-mailbox = Mailbox password
accounts-proton-wrong-password = Proton didn’t take this address and password. Check both and try again.
accounts-proton-wrong-code = That code didn’t work. Type the one showing now.
accounts-proton-wrong-mailbox-password = That password doesn’t unlock this mailbox. Try again.
accounts-proton-security-key = This account signs in with a security key only, which Nimbra can’t use yet. Add an authenticator app in Proton’s settings, then try again.
# A JMAP server only DNS names, of another organization than the address. $asked: the
# address's domain; $name: the server. Its button is accounts-certificate-use-host.
accounts-jmap-foreign = The JMAP server listed for { $asked } is { $name }, which belongs to another organization. Someone may be posing as your provider to get your password. Continue with that server only if your provider gave it to you.
accounts-make-api-token = Make an API token
accounts-google-review-title = Google is still reviewing Nimbra
accounts-google-review-body = Until then, add Gmail with an app password. It takes a minute and needs 2-Step Verification on.
accounts-make-app-password = Make an app password
accounts-make-app-specific-password = Make an app-specific password
accounts-step-by-step = Step by step
# Under the form: another way to sign in to the same address.
accounts-rather-imap = Rather use IMAP?
accounts-use-password-instead = Use a password instead
accounts-use-imap-instead = Use IMAP instead
accounts-takes-tokens = This server also takes API tokens.
accounts-use-token-instead = Use an API token instead
accounts-has-jmap = This server also has JMAP.
accounts-use-jmap-instead = Use JMAP instead
accounts-manual-prompt = Know your server settings?
accounts-manual-setup = Set up manually

## The form’s fields and buttons.

accounts-email = Email
accounts-password = Password
accounts-app-password = App password
accounts-api-token = API token
accounts-user-name = User name
accounts-jmap-server = JMAP server
accounts-incoming = Incoming (IMAP)
accounts-outgoing = Outgoing (SMTP)
accounts-port = Port
accounts-security = Security
accounts-smtp-own-login = Use a different login for the outgoing server (SMTP)
accounts-password-hint = Password or app password
accounts-username-hint = Usually your address
# The Gmail form’s app password field.
accounts-app-password-hint = 16 letters from Google
accounts-token-hint = Paste the token here
accounts-secret-hint = Password, app password or API key
accounts-back = Back
accounts-help = Help
accounts-checking = Checking…
accounts-add = Add

## What the form says under its fields.

accounts-finish-microsoft = Finish signing in with Microsoft in your browser…
accounts-checking-token = Finding the server and checking the token…
accounts-checking-jmap-password = Finding the server and checking the password…
accounts-checking-password = Finding the servers and checking the password…
accounts-checking-proton = Signing in to Proton…
accounts-kept-proton = Kept in { $os ->
        [macos] your keychain
        [windows] Windows Credential Manager
       *[linux] your login keyring
    }: what unlocks your mail, not your password.
accounts-kept-token = Kept in { $os ->
        [macos] your Mac’s keychain
        [windows] Windows Credential Manager
       *[linux] your login keyring
    }. Revoke it at Fastmail any time.
accounts-kept-jmap = Kept in { $os ->
        [macos] your keychain
        [windows] Windows Credential Manager
       *[linux] your login keyring
    }. Two-step sign-in needs an app password or API key.
accounts-kept-password = Kept in { $os ->
        [macos] your Mac’s keychain
        [windows] Windows Credential Manager
       *[linux] your login keyring
    }. Two-step sign-in needs an app password.

## What went wrong while adding an account.

accounts-servers-not-found = Nimbra could not find this account’s servers. Check them above.
accounts-whole-address = Type your whole email address.
accounts-paste-token = Paste the API token.
accounts-type-password = Type the account’s password.
accounts-smtp-login-missing = Type the outgoing server’s username and password.
accounts-smtp-login-refused = The outgoing (SMTP) server did not take its username and password.
# { $provider } is a provider’s name, such as Yahoo.
accounts-oauth-missing = { $provider } accounts need { $provider }’s own sign-in, which Nimbra does not have yet.
accounts-microsoft-off = Signing in with Microsoft is off in this preview copy.
accounts-microsoft-unreachable = Microsoft’s mail server could not be reached. Check the connection and try again.
accounts-no-jmap = Nimbra could not find a JMAP server for this address. Check the address, or add it under Another address with a password.
accounts-jmap-not-found = Nimbra could not find a JMAP server for this address. Enter its address above, or switch to IMAP.
accounts-jmap-server-missing = Type the JMAP server’s address.
accounts-jmap-server-https = The JMAP server must use HTTPS.
accounts-jmap-server-invalid = That is not a valid JMAP server address.
accounts-google-app-password-only = Type an app password from your Google Account. Nimbra can’t use Google sign-in for new accounts yet.
accounts-server-unreachable = The server could not be reached. Check the connection and try again.
accounts-icloud-custom-domain = iCloud signs in an address on your own domain with your iCloud address, not this one. Type it as the User name below (it ends in @icloud.com, @me.com or @mac.com) and use an app-specific password from account.apple.com.
accounts-use-app-password-google = Use an app password from your Google Account, not your Google password.
accounts-use-app-password-yahoo = Yahoo takes only an app password here, not your Yahoo password. Make one in Yahoo’s Account security settings and paste it in.
accounts-use-app-password-aol = AOL takes only an app password here, not your AOL password. Make one in AOL’s Account security settings and paste it in.
accounts-use-app-password-apple = iCloud takes only an app-specific password here, not your Apple Account password. Make one at account.apple.com, under Sign-In and Security, and paste it in.
# Put after accounts-server-refused’s first sentence. { $said } is the server’s own words.
accounts-server-said = {" "}It said: “{ $said }”.
# { $which } is "incoming" (IMAP) or "outgoing" (SMTP); { $reason } is accounts-server-said, or nothing.
accounts-server-refused = { $which ->
        [incoming] The incoming (IMAP) server did not take that password.{ $reason } Check that IMAP is on for the account, and with two-step sign-in, use an app password.
       *[outgoing] The outgoing (SMTP) server did not take that password.{ $reason } Check that IMAP is on for the account, and with two-step sign-in, use an app password.
    }
accounts-server-not-reached = { $which ->
        [incoming] The incoming (IMAP) server could not be reached. Check its name and port.
       *[outgoing] The outgoing (SMTP) server could not be reached. Check its name and port.
    }
# { $error } is what went wrong, as the engine or server said it.
accounts-server-error = { $which ->
        [incoming] The incoming (IMAP) server: { $error }
       *[outgoing] The outgoing (SMTP) server: { $error }
    }
accounts-port-number = { $which ->
        [incoming] The incoming port is a number, such as 993 or 465.
       *[outgoing] The outgoing port is a number, such as 993 or 465.
    }
accounts-already-with-google = That address is already in Nimbra, with Google.
# The certificate a server showed is for another name: { $name } is a name it is for, that works. { $which } is "incoming" (IMAP) or "outgoing" (SMTP).
accounts-certificate-other-name = { $which ->
        [incoming] The incoming (IMAP) server’s certificate is for another name: { $name }. Nimbra can use that name, and checks the certificate as usual.
       *[outgoing] The outgoing (SMTP) server’s certificate is for another name: { $name }. Nimbra can use that name, and checks the certificate as usual.
    }
# The same, but { $name } is a name of another organisation than the server asked for, { $asked }: its host, or an attacker. The button only fills in the name.
accounts-certificate-foreign-name = { $which ->
        [incoming] The incoming (IMAP) server for { $asked } showed a certificate for { $name }, which belongs to another organization. Someone may be posing as your provider to get your password. Continue with that name only if your provider gave it to you.
       *[outgoing] The outgoing (SMTP) server for { $asked } showed a certificate for { $name }, which belongs to another organization. Someone may be posing as your provider to get your password. Continue with that name only if your provider gave it to you.
    }
# A server on this computer (a program such as Proton Mail Bridge) has a certificate of its own. { $fingerprint } is its SHA-256 fingerprint.
accounts-certificate-local = { $which ->
        [incoming] The incoming (IMAP) server on this computer ({ $host }) has a certificate of its own, as Proton Mail Bridge does. Trust it only if you set up such a program. SHA-256: { $fingerprint }
       *[outgoing] The outgoing (SMTP) server on this computer ({ $host }) has a certificate of its own, as Proton Mail Bridge does. Trust it only if you set up such a program. SHA-256: { $fingerprint }
    }
# The button under accounts-certificate-other-name and accounts-certificate-foreign-name.
accounts-certificate-use-host = Use { $name }
# The button under accounts-certificate-local.
accounts-certificate-trust = Trust this certificate
# Screen readers: the names of the server fields that repeat a label (Port, Security,
# and the outgoing server's own User name and Password), with the server they are for.
accounts-incoming-port-a11y = Port, Incoming (IMAP)
accounts-outgoing-port-a11y = Port, Outgoing (SMTP)
accounts-incoming-security-a11y = Security, Incoming (IMAP)
accounts-outgoing-security-a11y = Security, Outgoing (SMTP)
accounts-outgoing-user-name-a11y = User name, Outgoing (SMTP)
accounts-outgoing-password-a11y = Password, Outgoing (SMTP)
