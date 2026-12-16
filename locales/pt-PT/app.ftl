# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Ver
app-cancel = Cancelar
app-settings-window = Definições

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = O Nimbra não conseguiu ler o início de sessão do { -secrets }. Nada foi eliminado e a sessão continua iniciada. Tente novamente e permita o acesso se { $os ->
        [linux] o ambiente de trabalho
       *[other] o { -os }
    } o pedir.
app-keychain-waiting = { $os ->
        [linux] O ambiente de trabalho
       *[other] O { -os }
    } pode estar a pedir a palavra-passe ou uma autorização, talvez atrás de outra janela. O Nimbra continua assim que tiver resposta.
app-store-unavailable = O Nimbra não conseguiu abrir o que guarda neste { -device }. Nada foi eliminado. Permita o acesso { $os ->
        [macos] ao Porta-chaves
        [windows] ao Gestor de Credenciais
       *[linux] ao porta-chaves
    } e volte a abrir o Nimbra.
app-keyring-unavailable = O Nimbra não consegue guardar nem ler o seu início de sessão: o porta-chaves não arrancou. Instale ou inicie um que ofereça o Secret Service, como GNOME Keyring, KWallet ou KeePassXC, e tente novamente.

## Mailbox names, as titles.

app-view-all-inboxes = Todas as caixas de entrada
app-view-inbox = Caixa de entrada
app-view-primary = Principal
app-view-updates = Atualizações
app-view-promotions = Promoções
app-view-social = Social
app-view-starred = Com estrela
app-view-snoozed = Adiados
app-view-reminders = Lembretes
app-view-scheduled = Agendados
app-view-drafts = Rascunhos
app-view-sent = Enviados
app-view-done = Concluídos
app-view-all-mail = Todo o correio
app-view-important = Importante
app-view-spam = Spam
app-view-trash = Lixo
app-view-search = Pesquisa
# A label whose name is not known yet.
app-view-label = Etiqueta

## Search fields.

app-search-placeholder = Pesquisar no correio
app-finder-placeholder = Pesquisar correio, pessoas e assuntos
app-palette-placeholder = Escreva um comando, uma caixa ou palavras a pesquisar
app-label-name = Nome da etiqueta

## Notices.

app-list-changed = A lista mudou entretanto, por isso nada foi feito.
# { $whose } is the account’s address.
app-other-sign-in-expired = A sessão de { $whose } expirou. Mude para essa conta para voltar a ligar.
app-another-sign-in-expired = A sessão de outra conta expirou. Mude para essa conta para voltar a ligar.
app-microsoft-expired = A sessão da Microsoft expirou. Inicie sessão novamente para continuar.
app-password-refused = O servidor deixou de aceitar a palavra-passe desta conta. Inicie sessão novamente para continuar.
app-token-refused = O servidor deixou de aceitar o token de API desta conta. Inicie sessão novamente para continuar.
app-google-expired = A sessão da Google expirou. Volte a ligar para continuar.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Eliminar definitivamente?
       *[other] Eliminar { $n } definitivamente?
    }
app-delete-forever-body = São eliminadas do servidor para sempre. Não é possível desfazer.
app-delete-forever = Eliminar definitivamente
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Permitir { $name }?
app-allow-assistant-body = { $name } quer usar as ferramentas de assistente do Nimbra. Só pode aceder às contas que ativar em Definições › Assistentes MCP, e o Nimbra pergunta-lhe antes de enviar seja o que for. O e-mail que ler vai para o fornecedor desse assistente.
app-allow-assistant = Permitir
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Enviar por { $name }?
app-assistant-send-body = { $name } escreveu esta mensagem a partir de { $account }. Envie-a tal como está ou edite-a primeiro. Ainda pode desfazer durante alguns segundos depois de enviar.
app-assistant-send = Enviar
app-assistant-edit = Editar
app-assistant-send-new = novo
app-assistant-send-from = De
app-assistant-send-to = Para
app-assistant-send-cc = Cc
app-assistant-send-bcc = Bcc
app-assistant-send-subject = Assunto
app-assistant-send-files = Ficheiros
app-assistant-sending = A enviar por { $name }…
app-assistant-unsent = Não enviado. O rascunho continua em Rascunhos.
app-full-access-title = Mais uma autorização
app-full-access-body = Eliminar definitivamente exige acesso total ao correio da Google, que o Nimbra só pede quando é preciso. A Google abre no navegador para o autorizar; nada é eliminado até o fazer.
app-full-access-continue = Continuar no navegador
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Esvaziar o Spam?
       *[trash] Esvaziar o Lixo?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Tudo o que está no Spam é eliminado do servidor para sempre. Não é possível desfazer.
           *[other] Tudo o que está no Spam é eliminado do servidor para sempre, nas { $n } contas. Não é possível desfazer.
        }
       *[trash] { $n ->
            [one] Tudo o que está no Lixo é eliminado do servidor para sempre. Não é possível desfazer.
           *[other] Tudo o que está no Lixo é eliminado do servidor para sempre, nas { $n } contas. Não é possível desfazer.
        }
    }
app-empty-bin = { $bin ->
        [spam] Esvaziar o Spam
       *[trash] Esvaziar o Lixo
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Eliminar “{ $name }”?
app-delete-folder-body = É uma pasta no servidor desta conta: é eliminada com o correio que contém.
app-delete-label-body = A etiqueta é removida do Gmail. O correio que a tinha fica onde está.
app-delete-proton-label-body = A etiqueta é removida do Proton Mail. O correio que a tinha fica onde está.
app-delete-proton-folder-body = A pasta é removida do Proton Mail. O correio que contém fica em “Todo o correio”.
app-delete-folder = Eliminar pasta
app-delete-label = Eliminar etiqueta
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] É removida desta conta:
       *[other] { $n } contas têm esta etiqueta. Escolha de quais a remover:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Iniciar sessão novamente
app-status-sign-in = Iniciar sessão
app-status-microsoft-ended = A Microsoft terminou a sessão desta conta. O Nimbra abre a Microsoft no navegador para iniciar sessão novamente.
app-status-waiting-microsoft = À espera da Microsoft
app-status-waiting-google = À espera da Google
app-status-finish-in-browser = Termine o início de sessão no navegador e depois volte aqui.
app-status-google-app-password = A Google deixou de aceitar a palavra-passe de app desta conta. Inicie sessão novamente com uma nova.
app-status-jmap-password = O servidor deixou de aceitar a palavra-passe desta conta. Inicie sessão novamente, ou use uma palavra-passe de app ou chave de API, se o servidor as criar.
app-status-jmap-token = O servidor deixou de aceitar o token de API desta conta. Inicie sessão novamente com um novo.
app-status-own-servers = O servidor de correio deixou de aceitar a palavra-passe desta conta. Inicie sessão novamente, ou use uma palavra-passe de app se a conta tiver verificação em dois passos.
app-status-connect = Ligue a sua caixa de entrada
app-status-first-gmail = Adicione o Gmail com uma palavra-passe de app da Conta Google, ou qualquer outro endereço. O correio fica neste { -device }, encriptado.
app-status-add-gmail = Adicionar Gmail
app-status-google = O Nimbra abre a Google no navegador para iniciar sessão. Pode ler e arquivar o correio e enviar o que escrever. Eliminar correio definitivamente pede primeiro autorização à Google.
app-status-connect-gmail = Ligar o Gmail
app-status-failed = Algo correu mal
app-status-try-again = Tentar novamente
app-status-waiting-secrets = { $os ->
        [macos] À espera do Porta-chaves
        [windows] À espera do Gestor de Credenciais
       *[linux] À espera do porta-chaves
    }
app-status-fetching = A obter a caixa de entrada
app-status-few-seconds = Demora alguns segundos.
app-welcome-private = O Nimbra inicia sessão no seu fornecedor. O correio fica neste { -device }, encriptado.
app-status-other-address = Usar outro endereço
app-google-before = Já iniciou sessão com a Google?
app-use-google-sign-in = Usar início de sessão Google
app-google-stuck = Preso na página da Google?
app-use-app-password = Usar palavra-passe de app

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = As notificações estão a funcionar.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] Mais { $n } mensagem nova
       *[other] Mais { $n } mensagens novas
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Ainda sem resposta
app-mailbox-back-from-snooze = De volta do adiamento
app-mailbox-not-checked = { $n ->
        [one] Não foi possível verificar { $n } conta; a mostrar as restantes.
       *[other] Não foi possível verificar { $n } contas; a mostrar as restantes.
    }
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = O rascunho não foi eliminado: { $error }
app-mailbox-account-offline = Essa conta está sem ligação. A alteração é feita quando voltar.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Adicione uma conta a partir da qual enviar, ou copie o relatório.
app-diagnostics-composing = Termine ou feche a mensagem que está a escrever e tente novamente.
app-diagnostics-not-opened = Não foi possível abrir a mensagem. Copie o relatório.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    O que aconteceu e o que estava a fazer?{"\u000A"}{"\u000A"}{"\u000A"}O relatório de diagnóstico vai em anexo. Não contém correio, endereços nem palavras-passe.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Sugere endereços, encontra pessoas na pesquisa e mostra as fotografias delas, a partir dos contactos deste Mac. Nada é enviado para lado nenhum.
app-contacts-restricted = Os Contactos da Apple não estão disponíveis neste Mac.
app-contacts-denied = O Nimbra não tem permissão para ler os contactos. Pode autorizá-lo nas Definições do Sistema.
app-contacts-not-asked = O Nimbra precisa de autorização para ler os contactos.
app-contacts-waiting = À espera de que o macOS peça acesso.
app-contacts-not-read = Não foi possível ler os contactos.
app-contacts-reading = A ler os contactos.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Nenhum contacto com endereço de e-mail neste Mac.
        [one] { $count } contacto com endereço de e-mail.
       *[other] { $count } contactos com endereço de e-mail.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Guardado até { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] A preencher: { $count } conversa até agora
       *[other] A preencher: { $count } conversas até agora
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] A transferir mensagens: falta { $count } conversa
       *[other] A transferir mensagens: faltam { $count } conversas
    }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Transferências

## The loading screen, while the first load waits for the server.

app-loading-slow = O servidor de correio está a demorar a responder: uma caixa grande pode levar alguns minutos da primeira vez. O Nimbra continua a tentar sozinho; não é preciso fazer nada.
app-loading-rate-limited = O serviço de correio pediu ao Nimbra que abrandasse por um momento. Continua a tentar sozinho; não é preciso fazer nada.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit). { $account } is its address.
app-cooldown-card = Sincronização em pausa para { $account }: limite do serviço de correio atingido
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Nova tentativa dentro de { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = A tentar novamente…
# The notification when that starts.
app-cooldown-title = Sincronização em pausa
app-cooldown-body = { $account } atingiu o limite do seu serviço de correio. O Nimbra tenta novamente sozinho dentro de { $time }.
