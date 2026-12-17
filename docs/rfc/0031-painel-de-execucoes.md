# RFC 0031 — Painel de execuções: o que cada terminal está rodando

- **Status:** aprovada no painel em 2026-12-15, com as cinco recomendações (ver [Decisões](#decisões)).
- **Continua:** [RFC 0024](0024-terminais-de-agente-muitos-e-retomaveis.md) (muitos terminais de agente, o
  pty-host, o `IDETEA_TERMINAL` de cada aba) e [RFC 0029](0029-aprovacao-em-lote-dos-terminais.md) (os comandos que
  os agentes pedem pela IDE).

Marcadores: **[Fato]** conferido no código; **[Hipótese]** provável, não testado; **[Recomendação]** proposta,
ainda não decidida.

## Resumo

Um agente pode rodar comandos de dois jeitos. Pode **pedir** um terminal à IDE (`idetea run`, `idetea agent`,
`.idetea/agents/*.json`): aí você aprova, vê a aba e o status. Ou pode rodar **por conta própria**, pela ferramenta
de shell dele (`cargo test`, `npm run dev`, um script em segundo plano). Esses comandos não passam pela IDE: viram
processos filhos do agente, invisíveis até alguém rodar `ps` ou `lsof`.

Com vários agentes ao mesmo tempo (RFC 0024), isso deixa coisas para trás: o servidor de desenvolvimento que
ninguém derrubou, a porta 3000 ocupada, o teste travado, a memória acabando sem saber quem está gastando.

Esta RFC propõe um **painel de execuções**: para cada terminal da IDE, a árvore de processos que ele está rodando,
com o comando, o tempo, CPU, memória e portas abertas, e botões para ir ao terminal ou parar o processo. A base é a
árvore de processos do sistema, que vale para qualquer agente (Claude Code, Codex, um shell comum), sem depender de
o agente avisar nada.

## O que existe hoje

- **[Fato]** O pty-host (`crates/tea-pty-host`) segura os terminais quando `[terminal] persist = true` (o padrão
  desde a 0.24.0). Ele roda numa sessão própria (`setsid`, `unix.rs`), e o `list` do protocolo devolve o `pid` do
  programa de cada terminal. A extensão do terminal guarda esse pid (`host.rs`, `pid_of`).
- **[Fato]** Sem `persist`, o terminal é filho da própria IDE (`iced_term` com `alacritty_terminal::tty`).
- **[Fato]** Cada aba recebe `IDETEA_TERMINAL=<pid da IDE>-<id do terminal>` e `IDETEA_ROOT` no ambiente
  (`tab_hooks.rs`). Os hooks do Claude Code já usam a variável para marcar a aba ("pediu atenção", "terminou a
  vez"). Ela é herdada por todos os processos que o terminal dispara.
- **[Fato]** A IDE já lê dados de um processo pelo pid: `tea_core::os::process_cwd` (`/proc/<pid>/cwd` no Linux,
  `proc_pidinfo` no macOS), usado pela RFC 0025.
- **[Fato]** As extensões registram painéis com `Request::RegisterPanel { id, title, slot, visible }` e trocam o
  ícone com `Request::PanelIcon`. A barra de status é a extensão `tea-ext-statusbar`.
- **[Fato]** O pty-host recebe o código de saída de cada terminal por `next_child_event` (SIGCHLD) do
  `alacritty_terminal`, para os filhos diretos dele.

## Como achar o que cada terminal roda

### 1. A árvore de processos (base)

A partir do pid do programa de cada terminal, a IDE desce pela árvore:

- **Linux:** `/proc/<pid>/task/<tid>/children` lista os filhos. Se o kernel não tiver essa interface
  (`CONFIG_PROC_CHILDREN`), a alternativa é varrer `/proc/*/stat` e montar a árvore pelo `ppid`.
- **macOS:** `proc_listchildpids` (libproc).

De cada processo saem:

| dado | Linux | macOS |
| --- | --- | --- |
| comando | `/proc/<pid>/cmdline` | `sysctl KERN_PROCARGS2` |
| início | `stat` (campo 22, em ticks desde o boot) | `proc_pidinfo(PROC_PIDTBSDINFO)` |
| CPU | `stat` (utime + stime, diferença entre duas leituras) | `proc_pidinfo(PROC_PIDTASKINFO)` |
| memória | `status` (`VmRSS`) | `PROC_PIDTASKINFO` (`pti_resident_size`) |
| pasta | `cwd` (já existe) | já existe |
| primeiro plano | `tcgetpgrp` na pty, comparado ao `pgid` do processo | igual |

**[Fato]** Tudo isso é legível pelo mesmo usuário, sem privilégio.

### 2. Os que fogem da árvore: a variável da aba

Um processo que faz double fork (`nohup … &`, `setsid`, um daemon) passa a ser filho do init e some da árvore. Mas
ele continua com o ambiente que herdou, incluindo `IDETEA_TERMINAL`. Então a IDE pode varrer `/proc/*/environ` dos
processos do usuário e juntar ao terminal de origem os que têm a variável e já não aparecem na árvore.

- **[Recomendação]** Fazer essa varredura com menos frequência que a da árvore (a cada 10 s), porque ela lê todos os
  processos do usuário. Pela árvore, cada 1–2 s basta.
- **[Fato]** O `environ` é o ambiente **inicial** do processo. Quem limpa o próprio ambiente (`env -i`) escapa;
  quem só muda variáveis depois do início não.
- **[Hipótese]** O valor muda quando a IDE reabre um terminal do host (o pid da IDE no valor é o de quem abriu).
  O valor gravado (`saved.rs`, `host`) resolve: é comparado o valor que o terminal recebeu, não o atual.
- **macOS:** o `KERN_PROCARGS2` traz o ambiente junto com os argumentos, para processos do mesmo usuário.

### 3. Portas abertas

- **Linux:** os sockets em escuta (`st = 0A`) de `/proc/net/tcp` e `/proc/net/tcp6` têm um inode. Os
  `/proc/<pid>/fd/*` que apontam para `socket:[inode]` dizem de qual processo é a porta. Só os processos já
  encontrados nos passos 1 e 2 são lidos, não o sistema todo.
- **macOS:** `proc_pidinfo(PROC_PIDLISTFDS)` e `proc_pidfdinfo(PROC_PIDFDSOCKETINFO)`.
- **[Recomendação]** Mostrar a porta como link (`http://localhost:5173`), que abre no navegador como os links do
  terminal (RFC 0025).

### O que fica de fora

- **Containers:** o `docker run` é filho do terminal, mas o processo de verdade roda sob o `dockerd`. O painel
  mostra o `docker run`, não o que roda dentro. As portas publicadas pelo container também não aparecem pelo
  `/proc` do processo.
- **Máquina remota:** um `ssh` aparece; o que roda do outro lado, não.
- **Windows:** o pty-host ainda não existe lá (RFC 0024). Fica para quando existir, com Job Objects.
- **Quem pediu o quê dentro do mesmo terminal:** no terminal de um agente, a árvore não separa o que o agente
  disparou do que você digitou (num shell, tudo é seu). O painel não tenta adivinhar.

## O painel

### Onde

**[Recomendação]** Um painel novo, "Execuções", no mesmo lugar dos painéis de baixo (ao lado de Terminal e
Problemas), registrado pela extensão do terminal, que já conhece os terminais e seus pids. Com o painel fechado, um
contador na barra de status ("3 em execução") só quando houver processo além do shell e do agente.

### O que mostra

Agrupado por terminal, na ordem das abas:

```
▾ claude — revisão  (agente, aba 2)                    1,2 GB
    cargo test -p tea-ext-terminal        0:42   98%   640 MB
      └ tea_ext_terminal-3f2a…            0:40   97%   610 MB
    npm run dev                           12:03   1%   180 MB   :5173
▾ zsh  (aba 1)
    python -m http.server                 3:10    0%    22 MB   :8000
▸ Fora da árvore (IDETEA_TERMINAL da aba 2)
    vite --port 5174                      40:11   0%   150 MB   :5174
```

- O programa do terminal (o shell, o agente) é o cabeçalho do grupo, não uma linha.
- Os filhos aparecem recuados, com o comando completo na dica do mouse.
- O total de memória do grupo fica no cabeçalho. Ele mostra quem está pesando.
- Um processo cujo terminal já fechou fica num grupo "De terminais fechados", enquanto existir.

### O que dá para fazer

- **Ir para o terminal:** mostra a aba, no painel ou na área do editor.
- **Parar:** SIGTERM no processo e nos filhos dele; se depois de 3 s ainda houver algum, o botão vira
  "Forçar" (SIGKILL). **[Recomendação]** Sem confirmação para um processo filho; com confirmação para parar o grupo
  inteiro ou um processo "fora da árvore".
- **Copiar o comando.**
- **Abrir a porta** no navegador.

Parar um processo que o agente está esperando faz o comando dele falhar, e o agente vê isso como um erro comum. É o
mesmo que apertar `Ctrl+C` no terminal: não precisa de aviso especial.

### Custo

- **[Recomendação]** Ler o `/proc` só com o painel visível. Com ele fechado, a contagem da barra de status sai da
  árvore a cada 5 s, sem CPU, memória nem portas.
- **[Hipótese]** Com uns 10 terminais e algumas dezenas de processos, uma leitura da árvore com CPU e memória leva
  menos de 1 ms. A varredura do `environ` depende de quantos processos o usuário tem (algumas centenas num desktop
  comum).
- A leitura roda fora da thread da interface, numa tarefa que entrega o resultado por mensagem, como o git.
- O painel não fala com o pty-host para isso: o pid já está na extensão, e o `/proc` é lido direto. Assim não mexe
  no relógio de inatividade do host.

## Opções que ficaram de fora (ou para depois)

- **Hooks do agente** (`PreToolUse` do Claude Code). Diriam o *motivo* de cada comando ("rodando os testes"), mas
  só para quem tem hooks e só para o Claude Code. **[Recomendação]** Depois, como enfeite sobre a árvore: o hook
  grava `.idetea/terminals/<valor>.json` como já faz para atenção, e o painel usa a descrição quando houver.
- **Subreaper no pty-host** (`PR_SET_CHILD_SUBREAPER`). Os órfãos virariam filhos do host em vez do init, e
  ficariam na árvore. Mas o host passaria a ter de esperar por processos que não abriu (`waitpid(-1)`), e isso
  pode roubar o código de saída que o `alacritty_terminal` espera dos terminais. A variável da aba cobre quase o
  mesmo sem esse risco.
- **Um cgroup por terminal** (`systemd-run --user --scope`). Rastreia tudo com certeza, até double fork com o
  ambiente limpo, e permitiria limitar memória por agente. Mas depende de systemd, muda como o terminal é aberto e
  não existe no macOS. Fica como próximo passo se a variável se mostrar insuficiente.
- **Usar `sysinfo` (crate).** Cobre Linux, macOS e Windows, mas lê o sistema inteiro a cada atualização e não dá
  portas. **[Recomendação]** Código próprio, pequeno, em `tea_core::os`, ao lado do `process_cwd`.

## Decisões

Aprovadas no painel em 2026-12-15:

1. **Onde fica o painel:** um painel próprio, "Execuções", junto dos painéis de baixo.
2. **Contador na barra de status:** sim, só quando há processo além do shell e do agente.
3. **Processos fora da árvore** (pela variável da aba): já na primeira versão.
4. **Confirmação ao parar:** só para um grupo inteiro ou um processo fora da árvore; um processo filho para sem
   perguntar.
5. **macOS:** já na primeira versão, junto com o Linux.

## Etapas

1. `tea_core::os`: listar filhos, ler comando, início, CPU, memória e portas de um pid (Linux e macOS), com
   testes que sobem um processo filho e o encontram.
2. Extensão do terminal: a tarefa de leitura, o painel com a árvore, "Ir para o terminal" e "Parar".
3. A varredura pela variável da aba e o grupo "fora da árvore".
4. Portas e o contador na barra de status.
5. Documentação (`docs/features.md` nas línguas, `docs/terminais-de-agente.md`).

## Andamento

**Implementada em 2026-12-15** e publicada na 0.26.1, com as etapas 1 a 5:

- `tea_core::procs`: lista os processos do usuário (`/proc` no Linux; `proc_listallpids`, `proc_pidinfo` e
  `KERN_PROCARGS2` no macOS), lê uma variável do ambiente inicial, as portas TCP em escuta (só Linux) e manda sinais.
- `CoreEvent::PanelsVisible`: o núcleo avisa a extensão quando os painéis dela na tela mudam (por qualquer caminho).
  A leitura detalhada só roda com o painel visível.
- Extensão do terminal: `runs.rs` (a árvore, o "fora da árvore" e a leitura com a CPU anterior e o ambiente em cache)
  e `runs_panel.rs` (o painel, o contador da barra de status, Parar/Forçar, copiar e abrir a porta).
- Diferenças do texto acima: as portas no macOS ficaram para depois (o `libc` não traz o `socket_fdinfo`); o ícone
  é o de árvore (`ListTree`), porque os glifos `pulse` e `server-process` da fonte não estão mapeados no código.

**A descrição de cada comando (2026-12-16).** O `idetea mascot setup-hooks` instala também um `PreToolUse` com
`matcher: "Bash"` que chama `idetea hook pre-tool-use`. Ele lê a entrada do hook e, numa aba da IDE, grava o comando
e a `description` da chamada em `.idetea/terminals/commands/<valor>-<tool_use_id>.json` (`tab_commands.rs`). O hook
roda antes do processo nascer e não sabe o pid; o painel liga a nota ao processo pelo texto: o Claude Code roda cada
comando num `zsh -c … eval '<comando>' …`, então a linha de comando do shell contém o comando entre aspas simples
(com `'` escrito `'"'"'`). Cada nota casa com o primeiro processo da aba, na ordem da árvore, que nasceu depois dela
(com 2 s de folga) e traz o comando; a linha mostra a descrição e o comando do agente no lugar do embrulho. A nota é
apagada quando o processo some ou depois de 10 minutos sem casar (o comando pode esperar a permissão).

Ficou para depois: portas no macOS, subreaper, cgroup e Windows.
