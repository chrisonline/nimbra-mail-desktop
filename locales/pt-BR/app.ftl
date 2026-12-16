# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Ver
app-cancel = Cancelar
app-settings-window = Ajustes

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = O Nimbra não conseguiu ler seu login no { -secrets }. Nada foi excluído e você continua conectado. Tente de novo e permita o acesso se { $os ->
        [linux] o seu ambiente de trabalho
       *[other] o { -os }
    } pedir.
app-keychain-waiting = { $os ->
        [linux] Seu ambiente de trabalho
       *[other] O { -os }
    } pode estar pedindo sua senha ou uma permissão, talvez atrás de outra janela. O Nimbra continua assim que tiver uma resposta.
app-store-unavailable = O Nimbra não conseguiu abrir o que guarda neste { -device }. Nada foi excluído. Permita o acesso { $os ->
        [macos] às Chaves
        [windows] ao Gerenciador de Credenciais
       *[linux] ao chaveiro
    } e abra o Nimbra de novo.
app-keyring-unavailable = O Nimbra não consegue guardar nem ler o seu login: o chaveiro não iniciou. Instale ou inicie um que ofereça o Secret Service, como GNOME Keyring, KWallet ou KeePassXC, e tente novamente.

## Mailbox names, as titles.

app-view-all-inboxes = Todas as caixas
app-view-inbox = Caixa de Entrada
app-view-primary = Principal
app-view-updates = Atualizações
app-view-promotions = Promoções
app-view-social = Social
app-view-starred = Com estrela
app-view-snoozed = Adiados
app-view-reminders = Lembretes
app-view-scheduled = Programados
app-view-drafts = Rascunhos
app-view-sent = Enviados
app-view-done = Concluídos
app-view-all-mail = Todos os e-mails
app-view-important = Importantes
app-view-spam = Spam
app-view-trash = Lixeira
app-view-search = Busca
# A label whose name is not known yet.
app-view-label = Marcador

## Search fields.

app-search-placeholder = Buscar e-mails
app-finder-placeholder = Buscar e-mails, pessoas e assuntos
app-palette-placeholder = Digite um comando, uma caixa ou palavras para buscar
app-label-name = Nome do marcador

## Notices.

app-list-changed = A lista mudou nesse meio-tempo, então nada foi feito.
# { $whose } is the account’s address.
app-other-sign-in-expired = O login de { $whose } expirou. Mude para essa conta para conectar de novo.
app-another-sign-in-expired = O login de outra conta expirou. Mude para ela para conectar de novo.
app-microsoft-expired = Seu login da Microsoft expirou. Entre de novo para continuar.
app-password-refused = O servidor deixou de aceitar a senha desta conta. Entre de novo para continuar.
app-token-refused = O servidor deixou de aceitar o token de API desta conta. Entre de novo para continuar.
app-google-expired = Seu login do Google expirou. Conecte de novo para continuar.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Excluir para sempre?
       *[other] Excluir { $n } para sempre?
    }
app-delete-forever-body = Elas são excluídas do servidor para sempre. Não é possível desfazer.
app-delete-forever = Excluir para sempre
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Permitir { $name }?
app-allow-assistant-body = { $name } quer usar as ferramentas de assistente do Nimbra. Ele só acessa as contas que você ativar em Ajustes › Assistentes MCP, e o Nimbra pergunta antes de enviar qualquer coisa. Os e-mails que ele lê vão para o provedor desse assistente.
app-allow-assistant = Permitir
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Enviar por { $name }?
app-assistant-send-body = { $name } escreveu esta mensagem de { $account }. Envie como está ou edite antes. Você ainda pode desfazer por alguns segundos depois de enviar.
app-assistant-send = Enviar
app-assistant-edit = Editar
app-assistant-send-new = novo
app-assistant-send-from = De
app-assistant-send-to = Para
app-assistant-send-cc = Cc
app-assistant-send-bcc = Cco
app-assistant-send-subject = Assunto
app-assistant-send-files = Arquivos
app-assistant-sending = Enviando por { $name }…
app-assistant-unsent = Não enviado. O rascunho continua em Rascunhos.
app-full-access-title = Mais uma permissão
app-full-access-body = Excluir permanentemente exige o acesso completo do Google aos e-mails, que o Nimbra só pede quando precisa. O Google abre no seu navegador para permitir; nada é excluído até você permitir.
app-full-access-continue = Continuar no navegador
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Esvaziar o Spam?
       *[trash] Esvaziar a Lixeira?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Tudo no Spam é excluído do servidor para sempre. Não é possível desfazer.
           *[other] Tudo no Spam é excluído do servidor para sempre, nas { $n } contas. Não é possível desfazer.
        }
       *[trash] { $n ->
            [one] Tudo na Lixeira é excluído do servidor para sempre. Não é possível desfazer.
           *[other] Tudo na Lixeira é excluído do servidor para sempre, nas { $n } contas. Não é possível desfazer.
        }
    }
app-empty-bin = { $bin ->
        [spam] Esvaziar Spam
       *[trash] Esvaziar Lixeira
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Excluir “{ $name }”?
app-delete-folder-body = É uma pasta no servidor desta conta: ela é excluída com os e-mails que contém.
app-delete-label-body = O marcador é removido do Gmail. Os e-mails que o tinham ficam onde estão.
app-delete-proton-label-body = O marcador é removido do Proton Mail. Os e-mails que o tinham ficam onde estão.
app-delete-proton-folder-body = A pasta é removida do Proton Mail. Os e-mails nela ficam em “Todos os e-mails”.
app-delete-folder = Excluir pasta
app-delete-label = Excluir marcador
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Ele é removido desta conta:
       *[other] { $n } contas têm este marcador. Escolha de quais removê-lo:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Entrar de novo
app-status-sign-in = Entrar
app-status-microsoft-ended = A Microsoft encerrou o login desta conta. O Nimbra abre a Microsoft no seu navegador para você entrar de novo.
app-status-waiting-microsoft = Aguardando a Microsoft
app-status-waiting-google = Aguardando o Google
app-status-finish-in-browser = Termine de entrar no seu navegador e depois volte aqui.
app-status-google-app-password = O Google deixou de aceitar a senha de app desta conta. Entre de novo com uma nova.
app-status-jmap-password = O servidor deixou de aceitar a senha desta conta. Entre de novo ou use uma senha de app ou chave de API, se o servidor oferecer.
app-status-jmap-token = O servidor deixou de aceitar o token de API desta conta. Entre de novo com um novo.
app-status-own-servers = O servidor de e-mail deixou de aceitar a senha desta conta. Entre de novo ou use uma senha de app se a conta tiver verificação em duas etapas.
app-status-connect = Conecte sua caixa de entrada
app-status-first-gmail = Adicione o Gmail com uma senha de app da sua Conta do Google, ou qualquer outro endereço. Seus e-mails ficam neste { -device }, criptografados.
app-status-add-gmail = Adicionar Gmail
app-status-google = O Nimbra abre o Google no seu navegador para você entrar. Ele pode ler e arquivar seus e-mails e enviar o que você escreve. Para excluir e-mails para sempre, ele pede sua permissão ao Google antes.
app-status-connect-gmail = Conectar Gmail
app-status-failed = Algo deu errado
app-status-try-again = Tentar de novo
app-status-waiting-secrets = { $os ->
        [macos] Aguardando as Chaves
        [windows] Aguardando o Gerenciador de Credenciais
       *[linux] Aguardando o chaveiro
    }
app-status-fetching = Buscando sua caixa de entrada
app-status-few-seconds = Isso leva alguns segundos.
app-welcome-private = O Nimbra entra pelo seu provedor. Seus e-mails ficam neste { -device }, criptografados.
app-status-other-address = Usar outro endereço
app-google-before = Já entrou com o Google antes?
app-use-google-sign-in = Usar login do Google
app-google-stuck = Travou na página do Google?
app-use-app-password = Usar uma senha de app

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = As notificações estão funcionando.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] Mais { $n } mensagem nova
       *[other] Mais { $n } mensagens novas
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Ainda sem resposta
app-mailbox-back-from-snooze = De volta do adiamento
app-mailbox-not-checked = { $n ->
        [one] { $n } conta não pôde ser verificada; mostrando as outras.
       *[other] { $n } contas não puderam ser verificadas; mostrando as outras.
    }
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = O rascunho não foi excluído: { $error }
app-mailbox-account-offline = Essa conta está offline. A alteração é feita quando ela voltar.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Adicione uma conta para enviar o e-mail, ou copie o relatório.
app-diagnostics-composing = Termine ou feche a mensagem que está escrevendo e tente de novo.
app-diagnostics-not-opened = Não foi possível abrir a mensagem. Copie o relatório.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    O que aconteceu e o que você estava fazendo?{"\u000A"}{"\u000A"}{"\u000A"}O relatório de diagnóstico está anexado. Ele não contém e-mails, endereços nem senhas.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Sugere endereços, encontra pessoas na busca e mostra suas fotos, a partir dos contatos deste Mac. Nada é enviado para lugar nenhum.
app-contacts-restricted = O app Contatos da Apple não está disponível neste Mac.
app-contacts-denied = O Nimbra não tem permissão para ler seus contatos. Você pode permitir em Ajustes do Sistema.
app-contacts-not-asked = O Nimbra precisa da sua permissão para ler seus contatos.
app-contacts-waiting = Aguardando o macOS pedir seu acesso.
app-contacts-not-read = Não foi possível ler seus contatos.
app-contacts-reading = Lendo seus contatos.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Nenhum contato com endereço de e-mail neste Mac.
        [one] { $count } contato com endereço de e-mail.
       *[other] { $count } contatos com endereço de e-mail.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Guardados até { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Completando: { $count } conversa até agora
       *[other] Completando: { $count } conversas até agora
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Baixando mensagens: falta { $count } conversa
       *[other] Baixando mensagens: faltam { $count } conversas
    }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Downloads

## The loading screen, while the first load waits for the server.

app-loading-slow = O servidor de e-mail está demorando para responder: uma caixa grande pode levar alguns minutos na primeira vez. O Nimbra continua tentando sozinho; você não precisa fazer nada.
app-loading-rate-limited = O serviço de e-mail pediu ao Nimbra para ir mais devagar por um momento. Ele continua tentando sozinho; você não precisa fazer nada.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit). { $account } is its address.
app-cooldown-card = Sincronização pausada para { $account }: limite do serviço de e-mail atingido
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Tentando de novo em { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Tentando de novo…
# The notification when that starts.
app-cooldown-title = Sincronização pausada
app-cooldown-body = { $account } atingiu o limite do seu serviço de e-mail. O Nimbra tenta de novo sozinho em { $time }.
