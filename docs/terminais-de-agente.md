# Terminais pedidos por agentes

Um agente pode pedir à IDE um terminal para rodar algo que o usuário precisa **ver e poder intervir**: outro
agente, um servidor de desenvolvimento, uma ferramenta interativa. O agente principal já roda processos sozinho; o
que o terminal da IDE dá é a tela, o teclado e o botão de fechar (RFC 0005, etapa 4).

## Pedido

O agente grava `.idetea/agents/<nome>.json` (nome: letras minúsculas, dígitos, `_` e `-`, até 64), por um
temporário e `mv`:

```json
{"format": "idetea-terminal", "version": 1, "title": "Revisor", "source": "claude",
 "command": "claude 'revise o último commit'", "cwd": "."}
```

- `command` (obrigatório, até 4000 caracteres) roda com `/bin/sh -c`: `&&`, pipes e variáveis funcionam.
  Caracteres de controle (menos quebra de linha e tab) são recusados: poderiam esconder parte do comando na tela.
- `cwd`: relativo à raiz do projeto (padrão: a raiz); precisa existir e ficar dentro do projeto.
- `title` (até 80) e `source` (até 40) só aparecem na tela.
- `ide` (desde a 0.17.0): o pid da IDE de onde o pedido saiu. Enquanto ela estiver aberta, as outras IDEs do mesmo
  projeto deixam o pedido para ela; se ela fechar sem tratar, qualquer uma atende. Quem roda numa aba da IDE acha o
  pid em `IDETEA_TERMINAL` (`<pid>-<id>`), e a raiz do projeto dessa IDE em `IDETEA_ROOT` (desde a 0.18.0). Só
  grave `ide` quando o pedido é para esse mesmo projeto: o `idetea run` e o `idetea agent` já fazem isso sozinhos.
- Campos desconhecidos (desde a 0.17.0) não invalidam o pedido: são ignorados, e a tela de confirmação diz quais.
  Até a 0.16.0, um campo desconhecido virava `invalid`.

## Confirmação

Cada pedido aparece inteiro no painel do terminal, numa aba **Pedido de terminal**: quem pede, o título, o
comando exato e a pasta, com **Permitir e rodar** e **Recusar**. O painel abre sozinho e um aviso aparece, mas
nada pega o teclado: um Enter digitado em outro lugar não permite nada.

O que aparece e o que roda saem da mesma cópia em memória. Se o arquivo é regravado enquanto espera, a tela mostra
a versão nova (e um clique na versão antiga não roda nada); regravar depois de permitido não muda o que roda.

Com **dois ou mais** pedidos esperando (desde a 0.22.0, [RFC 0029](rfc/0029-aprovacao-em-lote-dos-terminais.md)), a
aba lista todos, cada um inteiro e com os seus botões, e em cima **Permitir todos (N)** e **Recusar todos**. O
clique leva as cópias que estavam na tela: um pedido regravado depois, ou um que chegou depois, fica esperando. Cada
pedido permitido roda na sua aba, e o ponto da aba mostra o fim e o código.

Fora da lista `[agents] allow` do seu config (ver [Comandos que rodam sem confirmar](#comandos-que-rodam-sem-confirmar)), todo pedido é confirmado.

## Status

A IDE grava `.idetea/agents/<nome>.status.json`:

```json
{"format": "idetea-terminal-status", "version": 1, "state": "exited", "ide": 12345, "code": 0}
```

| `state` | quando |
| --- | --- |
| `pending` | a IDE viu o pedido e espera o usuário |
| `running` | permitido; rodando numa aba **Agente: <título>** |
| `exited` | terminou; `code` é o código de saída (gravado pelo script do terminal, antes de esperar o Enter) |
| `refused` | o usuário recusou |
| `closed` | o usuário fechou a aba antes do fim |
| `invalid` | pedido com problema; `error` diz qual. Corrigir e gravar de novo |
| `lost` | rodava numa IDE que fechou |

`ide` é o pid da IDE que gravou. Com duas IDEs no mesmo projeto, a que viu primeiro fica com o pedido (a não ser
que o pedido diga a sua `ide`, acima); um
`pending` ou `running` de uma IDE que já fechou é tratado de novo (pergunta outra vez, ou vira `lost`).

## Pela linha de comando: `idetea run`

O jeito fácil ([RFC 0006](rfc/0006-ide-como-cli-para-agentes.md)): uma chamada escreve o pedido, espera o fim e limpa.

```sh
idetea run --title "Servidor" -- npm run dev
idetea run --title "Revisor" --worktree agente/revisao -- "claude -p 'Review the last commit. Write to \$IDETEA_ANSWER.'"
```

- Depois de `--`: um argumento só é a linha de shell inteira; vários são palavras, cada uma posta entre aspas.
- Imprime a resposta (`IDETEA_ANSWER`) no stdout e o que aconteceu no stderr. Sai com o código do comando, ou
  **5** (recusado), **6** (fechado ou perdido), **2** (pedido inválido ou uso errado), **4** (`--timeout` vencido;
  o terminal segue).
- Limpa na ordem certa: o pedido, e só depois o status e a resposta. `--keep` deixa tudo.
- `--no-wait` só pede (imprime o nome); `--wait <nome>` espera depois; `--stop <nome>` encerra.
- Um lote (desde a 0.22.0): um `--no-wait` por comando, depois `--wait a b c`. Os pedidos aparecem juntos na tela;
  ele espera cada um na ordem (com um `--timeout` só para todos), diz o fim de cada um no stderr, põe a resposta de
  cada um no stdout depois de `==> nome <==` e sai com o primeiro código diferente de 0 (ou 0).
- Um nome que já tem pedido ou status é recusado (não troca o pedido de outro agente).

## Um agente pede algo a outro (worktree e resposta)

Etapa 5 da RFC 0005. O pedido aceita `"worktree": "<branch>"`:

```json
{"format": "idetea-terminal", "version": 1, "title": "Revisor", "source": "Claude", "worktree": "agente/revisao",
 "command": "claude -p 'Review the last commit. Write your findings to the file in $IDETEA_ANSWER.'"}
```

- Ao permitir, a IDE cria um worktree do git em `.idetea/worktrees/<nome>` com esse branch: um branch novo a partir
  do HEAD, ou o que já existe. Se a pasta já é um worktree com o mesmo branch, reusa; com outro branch, o pedido
  vira `invalid`. O `cwd` vale dentro do worktree (a mesma pasta relativa). A pasta `.idetea/worktrees/` ganha um
  `.gitignore` com `*`: o projeto não vê os worktrees no `git status`.
- A tela de confirmação mostra o branch e a pasta.
- Todo comando de pedido recebe `IDETEA_ANSWER`: o caminho de `.idetea/agents/<nome>.answer.md`, na raiz do projeto
  (não no worktree). É onde o ajudante escreve a resposta; quem pediu lê depois do `exited`.
- O status (`running` e `exited`) traz `"answer"` e, com worktree, `"worktree"` e `"branch"` (caminhos relativos à
  raiz).
- Apagar o pedido encerra o terminal e tira o worktree com `git worktree remove` (se o comando já terminou, isso
  espera o usuário fechar a aba), **sem** `--force`: com mudanças
  por commitar ou arquivos novos, o git recusa, o worktree fica e a IDE avisa. O branch fica sempre. O código do
  ajudante entra pelo fluxo de sempre (teste manual e aprovação antes do merge).
- Isso só acontece com a IDE aberta: um pedido apagado com a IDE fechada deixa o worktree (tire com
  `git worktree remove .idetea/worktrees/<nome>`).

Quem espera quem (a fila de cada agente no painel) fica para quando o uso pedir.

## Estado da aba e sinais dos agentes

RFC 0024, M1.1. Cada aba do terminal mostra um ponto com o estado: rodando (saída nos últimos 2 s), saída nova não
vista, pediu atenção, e o fim com o código (verde ou vermelho). Na aba que está na tela, só o fim aparece.

"Pediu atenção" vem do sino (`\a`) ou de um sinal do agente:

- Toda aba recebe `IDETEA_TERMINAL=<pid da IDE>-<id do terminal>` no ambiente.
- `idetea mascot attention` e `idetea mascot celebrating` (chamados pelos hooks `Notification` e `Stop` que o
  `idetea mascot setup-hooks` instala para o Claude Code), rodando com essa variável, gravam também
  `.idetea/terminals/<valor>.json`: `{"format": "idetea-terminal-signal", "version": 1, "signal": "asked"}` (ou
  `"turn-done"`).
- A IDE dona do pid lê o arquivo, apaga e marca a aba: "pediu sua atenção" ou "terminou a vez e espera você".
- O valor só vale com dígitos (`^\d+-\d+$`); outro valor é ignorado, então o nome do arquivo não sai da pasta. A
  pasta ganha um `.gitignore` com `*`.

Um agente que não usa os hooks do mascote pode gravar o mesmo arquivo (pelo temporário e `mv`), ou tocar o sino.

## Na área do editor

RFC 0024. Um terminal pode sair do painel e virar uma aba do editor, ao lado do código e com toda a altura: o lugar
de um agente com quem se conversa por muito tempo. O processo é o mesmo; só muda onde aparece.

- *Terminal: mover para o editor* (ou o botão ↗ na barra do painel) leva o terminal da tela; *Terminal: mover para o
  painel*, ou o menu da aba, traz de volta. O menu da aba também renomeia.
- A aba tem o ponto do estado (rodando, esperando você, terminou), entra no editor dividido e no `Ctrl+PgUp/PgDn`.
- Fechar a aba encerra o terminal; um agente ou uma tarefa rodando pergunta antes. *Fechar outras/todas/salvas* não
  mexem nas abas de terminal.
- O lançador (`Ctrl+Shift+A`) mostra cada agente também "· no editor". Com `[agents] open_in = "editor"` no config do
  usuário, o padrão vira o editor e a lista oferece "· no painel".
- `Ctrl+L` cola primeiro no agente de uma aba do editor que está à vista (o código de um lado, o agente do outro).
- Ao reabrir a IDE, cada terminal volta onde estava (`editor` no arquivo das abas).

## O que cada terminal está rodando (painel de execuções)

RFC 0031. Um agente roda comandos por conta própria (a ferramenta de shell dele), sem passar pela IDE. O painel
*Execuções* (o ícone de árvore, ou *Terminal: execuções*) mostra esses processos, por terminal, na ordem das abas.

- **De onde vem:** a árvore de processos a partir do programa de cada aba. Numa tarefa ou num agente, o script da IDE
  (`sh -c …` e o subshell do `eval`) não aparece: o cabeçalho do grupo é o comando.
- **Fora da árvore:** um processo que se desgrudou (`nohup … &`, `setsid`, um daemon) ainda tem no ambiente inicial o
  `IDETEA_TERMINAL` da aba, e aparece no grupo dela, separado. Se a aba já fechou, aparece em "De terminais
  fechados". Quem limpa o ambiente (`env -i`) escapa.
- **Colunas:** comando (completo na dica), tempo desde o início, CPU desde a leitura anterior, memória residente e
  portas TCP em escuta, que abrem `http://localhost:<porta>` no navegador.
- **Parar:** SIGTERM no processo e nos filhos dele. Se ainda estiver vivo 3 s depois, o botão vira *Forçar*
  (SIGKILL). Parar tudo de um terminal ou um processo fora da árvore pergunta antes; o shell ou o agente continua.
  Para o agente, é como um `Ctrl+C` no comando dele.
- **Custo:** com o painel na tela, uma leitura a cada 1,5 s. Fechado, só a contagem da barra de status, a cada 5 s, sem
  CPU, portas nem ambiente. O ambiente de cada processo é lido uma vez. O painel não fala com o pty-host.
- **O motivo de cada comando:** com os hooks do `idetea mascot setup-hooks`, o Claude Code chama
  `idetea hook pre-tool-use` antes de cada comando da ferramenta Bash. Numa aba da IDE, ele grava o comando e a
  descrição curta que o agente deu em `.idetea/terminals/commands/<valor>-<id da chamada>.json`
  (`{"format": "idetea-terminal-command", "version": 1, "command": "…", "description": "…", "at_ms": …}`). O painel
  acha o processo pelo texto (o shell que o agente abre leva o comando na linha de comando, às vezes entre aspas
  simples) e mostra a descrição, com o comando do agente ao lado no lugar da linha do shell. A nota é apagada quando
  o processo termina, ou depois de 10 minutos sem processo. Outro agente pode gravar o mesmo arquivo. Sem casar,
  a linha fica como antes.
- **Onde funciona:** Linux (`/proc`) e macOS (libproc; sem portas por enquanto). No Windows o painel não existe.
- **O que não aparece:** o que roda dentro de containers (só o `docker run`) e do outro lado de um `ssh`.

## Ao reabrir a IDE

RFC 0024, M2. As abas de terminal ficam em `$XDG_STATE_HOME/idetea/terminals/<pasta>-<hash>.toml`, gravado a cada
mudança. Ao reabrir:

- Os shells voltam sozinhos, com o nome dado, na pasta onde estavam (Linux e macOS; no Windows, na raiz). A aba
  que estava na tela e a divisão voltam como estavam.
- Os agentes abertos pelo lançador esperam "Retomar os agentes?" (*Retomar todos*, *Escolher…*, *Não*); a paleta
  "Terminal: retomar agentes da sessão anterior" mostra os que ficaram. Cada um volta na mesma pasta ou worktree.
- O Claude Code abre com `--session-id <uuid>` escolhido pela IDE e volta com `claude --resume <uuid>`; o Codex,
  com `codex resume --last` (a conversa mais recente daquela pasta). Um lançador do config do usuário pode dizer
  como retomar o seu agente, e isso vale também por cima do que a IDE sabe:

  ```toml
  [agents.launchers]
  "Meu agente" = { command = "meu-agente", resume = "meu-agente --continue" }
  ```

  Sem isso, os outros abrem uma conversa nova. Se a retomada sair com erro em até 15 s, a IDE avisa e aponta o
  lançador.
- Tarefas e terminais pedidos por agentes não voltam: o pedido vira `lost`, e quem pediu decide se pede de novo.

Com `[terminal] keep_scrollback = true`, as últimas 2 000 linhas de cada aba são gravadas ao fechar (fora do
projeto, só o usuário lê) e aparecem uma vez acima do prompt novo. Desligado por padrão: o terminal tem senhas e
tokens.

## A mensagem inicial

Desde a 0.23.0 ([RFC 0030](rfc/0030-mensagem-inicial-do-agente.md)). Na primeira vez de cada agente num projeto
que tem as instruções do painel no `AGENTS.md`/`CLAUDE.md`, o lançador (`Ctrl+Shift+A`) abre o agente com uma
mensagem curta: seguir as instruções do painel, perguntar e entregar testes por ele, e confirmar por lá que está
pronto.

- Vai como argumento: `claude "…"`, `codex "…"`, `cursor-agent "…"`, `opencode --prompt "…"`, `gemini -i "…"`. Um
  lançador próprio diz como, com `{}` no lugar da mensagem:

  ```toml
  [agents.launchers]
  "Outro" = { command = "outro", prompt = "outro --ask {}" }
  ```

- Sem jeito de passar por argumento (o Aider, um lançador sem `prompt`), a mensagem é colada quando a aba fica
  quieta, **sem Enter**: você confere e envia.
- A primeira linha da aba diz que a mensagem foi. O comando guardado para retomar fica sem ela, e uma conversa
  retomada nunca a recebe. Terminais pedidos por agentes (`idetea run`, `idetea agent`) também não.
- Quem já recebeu fica em `$XDG_STATE_HOME/idetea/agents-intro/` (fora do projeto), pelo binário (`claude`) ou pelo
  nome do lançador. "Agentes: mandar a mensagem inicial na próxima vez que abrir" esquece todos neste projeto.
- `[agents] first_message = "…"` no config do usuário troca o texto; `""` desliga. Como todo o `[agents]`, no config
  do projeto ele é ignorado.
- Sem as instruções no projeto, a mensagem não vai. O lançador já pergunta antes se grava as instruções
  (*Gravar e abrir*); com elas gravadas, a mensagem vai junto.

## Comandos que rodam sem confirmar

No config **do usuário** (`~/.config/idetea/config.toml`), uma lista de comandos que não precisam de confirmação:

```toml
[agents]
allow = ["npm run dev", "claude *"]
```

- `"comando exato"`: só esse comando, igual (espaços nas pontas não contam).
- `"começo *"`: o começo igual (palavra inteira) e, depois, só argumentos simples. O resto não pode ter
  `;`, `&`, `|`, `$`, crase, `<`, `>`, parênteses, chaves, `\` nem quebra de linha, então não dá para emendar outro comando, substituir nem
  redirecionar. `"*"` sozinho não libera nada. Cuidado com o que o próprio programa aceita: `"claude *"` também
  deixa passar `claude --dangerously-skip-permissions`.

O pedido permitido assim vai direto para `running`, numa aba "Agente: …", e a IDE avisa qual linha da lista o
deixou passar. A lista é lida de novo a cada pedido novo (não precisa reiniciar).

`[agents]` no config **do projeto** (`.idetea/config.toml`) é ignorado, com aviso: um agente escreve na pasta do
projeto e se daria permissão. O config do usuário também é um arquivo que um agente rodando com o seu usuário
consegue escrever; a lista protege contra um pedido escrito por engano ou por outro processo do projeto, não
contra um agente que já roda comandos livremente.

## Fim

- Apagar o pedido encerra o terminal (o jeito de o agente parar o que pediu). Se o comando já terminou, a aba
  fica com a saída e o código até o usuário fechar.
- Terminado, a aba mostra o código e fecha com Enter. O agente apaga o pedido e depois o status.
- Para pedir de novo com o mesmo nome, apagar os dois antes. Um pedido já tratado também volta a ser perguntado
  quando o status é apagado ou quando o pedido muda (o jeito de corrigir um `invalid`), mesmo que a IDE não tenha
  visto o arquivo sumir; só não volta enquanto roda nesta IDE ou enquanto outra IDE aberta cuida dele.

A pasta ganha um `.gitignore` com `*`: pedidos e status são da máquina, não do projeto.

As instruções para os agentes estão no bloco das interfaces (`crates/ext/tea-ext-ui/agents/instructions.md`,
seção "Running a command in an IDE terminal"), gravado pelo "ensinar os agentes".
