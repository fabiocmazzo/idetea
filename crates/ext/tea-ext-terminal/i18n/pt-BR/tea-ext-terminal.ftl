## Terminal
terminal-start-error = Terminal: não foi possível iniciar o shell: { $error }
terminal-persist-failed = Terminal: o shell abriu aqui, sem o `[terminal] persist` (pty-host: { $error })
cmd-terminal-focus = Terminal: abrir e focar
cmd-terminal-new = Terminal: novo terminal
cmd-terminal-close = Terminal: fechar o terminal
cmd-terminal-restart = Terminal: reiniciar o shell
terminal-ended-n = Terminal { $number } encerrado
terminal-link-copied = Endereço copiado (este tipo de link não abre pelo terminal): { $url }
terminal-link-failed = Não deu para abrir { $url }: { $error }
terminal-not-running = O shell não está rodando.
terminal-start = Iniciar terminal

## Tarefas
terminal-task-error = Tarefa: não foi possível iniciar: { $error }
terminal-tab-n = Terminal { $number }
terminal-close = Fechar o terminal
terminal-tab-task = Tarefa: { $name }
terminal-close-task = Fechar tarefa

## Terminais pedidos por agentes
terminal-tab-agent = Agente: { $title }
terminal-tab-request = { $count ->
    [one] Pedido de terminal
   *[other] { $count } pedidos de terminal
}
agent-request-notify = Um agente pede um terminal: { $title }. Veja no painel do terminal.
agent-request-auto = Pedido de terminal "{ $title }" rodando sem confirmar: está no [agents] allow do seu config ("{ $entry }").
agent-request-someone = Um agente
agent-request-title = { $who } pede um terminal: { $title }
agent-request-command = Comando (roda exatamente isto):
agent-request-cwd = Na pasta: { $cwd }
agent-request-worktree = Roda num worktree próprio: branch { $branch }, em { $path } (criado a partir do HEAD, se o branch não existir)
agent-worktree-kept = O worktree { $path } ficou: { $error }
agent-request-warning = Roda com as suas permissões, como se você digitasse. Permita só o que reconhece.
agent-request-allow = Permitir e rodar
agent-request-refuse = Recusar
agent-request-batch = { $count } pedidos de terminal esperando. Confira cada comando: "Permitir todos" roda exatamente os que estão nesta tela, cada um na sua aba.
agent-request-allow-all = Permitir todos ({ $count })
agent-request-refuse-all = Recusar todos
agent-done = Terminou com código { $code }. Enter fecha a aba.
run-bad-arg = idetea run: "{ $arg }" não vale.
run-usage = Uso: idetea run [--title T] [--name nome] [--cwd pasta] [--worktree branch] [--keep] [--no-wait] [--timeout segundos] -- <comando>; idetea run --wait <nome>...; idetea run --stop <nome>
run-busy = idetea run: já existe um pedido "{ $name }" (ou o status dele); escolha outro --name ou espere com idetea run --wait { $name }
run-asked = idetea run: pedido "{ $name }" no painel do terminal; esperando o usuário permitir e o comando terminar
run-exited = idetea run: "{ $name }" terminou com código { $code }
run-refused = idetea run: o usuário recusou "{ $name }"
run-invalid = idetea run: pedido "{ $name }" inválido: { $error }
run-ended = idetea run: "{ $name }" acabou sem código ({ $state })
run-branch = idetea run: o trabalho ficou no branch { $branch }
run-timeout = idetea run: o prazo acabou e "{ $name }" segue no terminal (idetea run --wait { $name } volta a esperar; --stop encerra)

## Estado das abas (RFC 0024)
terminal-state-running = Rodando
terminal-state-unseen = Saída nova desde a última vez que você viu
terminal-state-attention = Pediu sua atenção (permissão ou resposta)
terminal-state-exited = Terminou com o código { $code }
terminal-state-bell = Tocou o sino
terminal-state-turn-done = Terminou a vez e espera você
cmd-terminal-next = Terminal: próxima aba
cmd-terminal-prev = Terminal: aba anterior
cmd-terminal-goto = Terminal: ir para…
cmd-terminal-next-attention = Terminal: próxima aba esperando você
cmd-terminal-rename = Terminal: renomear a aba
terminal-no-attention = Nenhuma aba de terminal pede atenção.
terminal-goto-placeholder = Ir para a aba de terminal…
terminal-rename-placeholder = Nome da aba
terminal-rename-reset = Voltar ao nome padrão
terminal-rename-to = Renomear para
terminal-close-running-title = Fechar a aba?
terminal-close-running = { $name } ainda está rodando. Fechar a aba encerra o processo.
terminal-close-running-yes = Fechar e encerrar
terminal-close-running-no = Cancelar
cmd-terminal-find = Terminal: buscar
terminal-find-placeholder = Buscar no terminal (Enter: mais antiga)
terminal-find-older = Mais antiga (acima)
terminal-find-newer = Mais nova (abaixo)
terminal-find-none = Nada encontrado
terminal-find-close = Fechar a busca
cmd-terminal-split = Terminal: dividir (ou juntar)
cmd-terminal-to-editor = Terminal: mover para o editor
cmd-terminal-to-panel = Terminal: mover para o painel
cmd-terminal-runs = Terminal: execuções (o que os terminais estão rodando)
cmd-terminal-resume = Terminal: retomar agentes da sessão anterior
cmd-terminal-orphans = Terminal: terminais da sessão anterior ainda rodando
terminal-resume-nothing = Nenhum agente da sessão anterior esperando.
terminal-resume-title = Retomar os agentes?
terminal-resume-message = { $count ->
    [one] Um agente estava aberto quando a IDE fechou: { $names }.
   *[other] { $count } agentes estavam abertos quando a IDE fechou: { $names }.
}
terminal-resume-all = Retomar todos
terminal-resume-pick = Escolher…
terminal-resume-none = Não
terminal-resume-pick-placeholder = Agente para retomar…
terminal-resume-same = mesma conversa
terminal-resume-new = conversa nova
terminal-resume-failed = Não deu para retomar a conversa de { $title } (código { $code }). Abra uma conversa nova em "Agentes: iniciar…" (Ctrl+Shift+A).
terminal-orphans-title = Terminais da sessão anterior
terminal-orphans-message = { $count ->
    [one] 1 terminal de uma sessão anterior continua rodando: { $names }.
   *[other] { $count } terminais de uma sessão anterior continuam rodando: { $names }.
}
terminal-orphans-attach = Reconectar
terminal-orphans-kill = Encerrar
terminal-orphans-leave = Deixar rodando
terminal-orphans-unnamed = terminal { $id }
terminal-orphans-nothing = Nenhum terminal da sessão anterior está rodando sem aba.
terminal-other-host = { $count ->
    [one] 1 terminal deste projeto roda num host de outra versão da IDE (idetea { $ide }, pid { $pid }).
   *[other] { $count } terminais deste projeto rodam num host de outra versão da IDE (idetea { $ide }, pid { $pid }).
} Esta versão não os religa; eles seguem até terminar. `idetea status` os lista.
terminal-previous-session = — sessão anterior, { $when } —
agent-request-ignored = Campos que esta versão não conhece (ignorados): { $fields }
agent-intro-sent = Mensagem inicial enviada ao agente (a primeira vez dele neste projeto). Troque o texto em [agents] first_message.
agent-intro-pasted = Mensagem inicial colada no agente, sem Enter (a primeira vez dele neste projeto): confira e envie. Troque o texto em [agents] first_message.
terminal-menu-to-panel = Mover para o painel
terminal-menu-rename = Renomear
terminal-to-editor-tip = Mover para uma aba do editor
terminal-nothing-to-move = Não há terminal no painel para mover.
terminal-not-in-editor = A aba com o foco no editor não é um terminal.

# Painel de execuções (RFC 0031)
runs-title = Execuções
runs-count = { $count ->
    [one] 1 em execução
   *[other] { $count } em execução
}
runs-bar-tip = O que os terminais estão rodando
runs-loading = Lendo os processos…
runs-empty = Nenhum terminal está rodando nada além do shell ou do agente.
runs-closed = De terminais fechados
runs-outside = Fora da árvore (saíram do terminal, mas vieram dele)
runs-col-cmd = Comando
runs-col-time = Tempo
runs-col-cpu = CPU
runs-col-mem = Memória
runs-go = Ir para o terminal
runs-stop = Parar
runs-stop-all = Parar tudo o que este terminal está rodando
runs-stop-all-title = Parar tudo em { $name }?
runs-stop-all-text = { $count ->
    [one] 1 execução recebe SIGTERM, junto com os processos filhos. O shell ou o agente continua.
   *[other] { $count } execuções recebem SIGTERM, junto com os processos filhos. O shell ou o agente continua.
}
runs-stop-outside-title = Parar um processo fora da árvore?
runs-stop-outside-text = { $cmd } saiu da árvore do terminal (por exemplo com nohup ou setsid). Ele e os processos filhos recebem SIGTERM.
runs-stop-confirm = Parar
runs-stop-cancel = Cancelar
runs-stopping = parando…
runs-force = Forçar
runs-copy = Copiar o comando
runs-open-port = Abrir no navegador
runs-open-failed = Não deu para abrir o navegador: { $error }
