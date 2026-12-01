# RFC 0030 — A mensagem inicial do agente

- **Status:** aprovada no painel em 2026-12-01; ver [Decisões](#decisões). **Implementada** (ver
  [Andamento](#andamento)).
- **Continua:** [RFC 0016](0016-lancador-de-agentes-e-memoria-do-projeto.md) (o lançador) e
  [RFC 0024](0024-terminais-de-agente-muitos-e-retomaveis.md) (retomar a conversa).

Marcadores: **[Fato]** conferido no código ou no `--help` do agente instalado; **[Referência]** pela documentação do
agente, não conferido aqui; **[Recomendação]** proposta, ainda não decidida.

## Resumo

O agente aberto pelo lançador já lê as instruções do painel: o Claude Code lê o `CLAUDE.md`, o Codex lê o
`AGENTS.md`. Mas ele só usa o painel quando precisa perguntar algo, e muitas vezes pergunta no terminal mesmo. Na
primeira vez de cada agente num projeto, a IDE passa a mandar uma mensagem curta junto com o comando, para que ele
comece pelo painel e confirme por lá que entendeu. Isso funciona como um aperto de mão: no primeiro minuto você vê
que o protocolo funciona.

## O que existe hoje

- **[Fato]** O lançador (`Ctrl+Shift+A`, `launch_agent` em `tea-ext-terminal`) roda o comando do agente numa aba
  de agente, na raiz ou num worktree. Não manda nada para o agente.
- **[Fato]** O `Ctrl+L` cola texto na aba de agente. Numa aba que acabou de abrir, ele espera a tela ficar parada
  (`PASTE_QUIET`, 1,2 s, até `PASTE_MAX_WAIT`, 20 s).
- **[Fato]** A tabela dos agentes conhecidos fica em `tea_core::coding_agents` (claude, codex, gemini, opencode,
  aider, cursor-agent), com `with_new_session` e `resume_command`. A retomada nunca abre uma conversa nova.
- **[Fato]** "Interfaces: ensinar os agentes deste projeto" grava o bloco de instruções no `AGENTS.md` e no
  `CLAUDE.md`. `teach::block_version` diz se o bloco existe e de qual versão é.

## Proposta

### 1. Quando

Na **primeira vez de cada agente em cada projeto** (decisão 1). A IDE guarda quais agentes já receberam a mensagem
no estado do projeto, ao lado das abas salvas (`$XDG_STATE_HOME/idetea/terminals/…`), pelo nome do binário
(`claude`, `codex`, ou o nome do lançador próprio). Isso fica fora do git e é de cada máquina.

A mensagem não vai:

- ao **retomar** uma conversa (o agente já passou por ela);
- nos terminais que **outro agente pede** (`idetea run`, `idetea agent`): quem pede escreve o próprio comando.

Uma entrada na paleta, "Agentes: mandar a mensagem inicial na próxima vez que abrir", esquece essa marca para o projeto.

### 2. Como: como argumento do comando

Escolhido no painel (decisão 2). A mensagem vai como argumento: a sessão abre interativa, já com ela. Isso não
depende de tempo, e um agente que antes pergunta se você confia na pasta (o Claude Code faz isso na primeira vez)
segura a mensagem até você responder, em vez de receber um Enter colado no lugar errado.

| agente | como | conferido |
| --- | --- | --- |
| Claude Code | `claude [opções] "<mensagem>"` | **[Fato]** `Usage: claude [options] [command] [prompt]` |
| Codex | `codex [opções] "<mensagem>"` | **[Fato]** `[PROMPT] Optional user prompt to start the session` |
| OpenCode | `opencode --prompt "<mensagem>"` | **[Fato]** `--prompt string  Prompt to use` |
| Gemini CLI | `gemini -i "<mensagem>"` (`--prompt-interactive`) | **[Referência]** não instalado aqui |
| Cursor Agent | `cursor-agent "<mensagem>"` | **[Referência]** não instalado aqui |
| Aider | não tem: `--message` roda uma vez e sai | — |

- A mensagem vai como uma palavra só, entre aspas simples para o shell (como o `quote` do `idetea run`).
- O Claude Code já recebe `--session-id` do `with_new_session`; a mensagem vai no fim, depois das opções.
- **Lançadores próprios:** `[agents.launchers]` ganha `prompt`, com `{}` no lugar da mensagem:
  `"Meu agente" = { command = "meu-agente", prompt = "meu-agente --ask {}" }`.
- **Sem jeito de passar por argumento** (Aider, lançador sem `prompt`): a mensagem é colada pelo mecanismo do
  `Ctrl+L`, **sem Enter**. Você lê e envia.

### 3. O texto

Curto, no idioma da IDE (uma chave `agent-first-message` nos 8 idiomas), por exemplo:

> Você está rodando num terminal da IDE TEA. Siga as instruções do painel Interfaces que estão no
> CLAUDE.md/AGENTS.md deste projeto: daqui em diante, faça perguntas e entregue testes manuais pelo painel
> (`idetea ask`). Para começar, confirme pelo painel que está pronto e diga em uma linha o que entendeu do projeto.

`[agents] first_message = "…"` no config do usuário troca o texto. Uma string vazia desliga a mensagem. No config
do projeto o campo é ignorado, como o `allow`: um projeto não escreve o que vai no terminal dos seus agentes.

### 4. Projeto sem instruções

Se o projeto não tem o bloco no `AGENTS.md`/`CLAUDE.md` (`block_version` dá `None`), o lançador mostra uma linha
acima dos botões, "Este projeto ainda não ensina o painel aos agentes", com o botão **Ensinar e abrir**. Ele grava
o bloco e então abre o agente com a mensagem. Abrir sem ensinar continua possível; nesse caso a mensagem não vai,
porque pediria para seguir instruções que não existem.

### 5. Na tela

A aba do agente mostra, na primeira linha (pelo `preamble` do `iced_term`, que o programa nunca recebe), algo como
"Mensagem inicial enviada ao agente (a primeira vez neste projeto). Config: `[agents] first_message`." Assim nada
vai escondido.

## Alternativas

- **Colar sempre, com Enter.** Funciona com qualquer agente, mas o Enter pode cair numa pergunta do agente (a
  confiança na pasta, a escolha de tema na primeira vez). Recusada no painel.
- **`--append-system-prompt` do Claude Code.** **[Fato]** Existe e não cria uma mensagem visível. Mas é só do
  Claude, e não dá o aperto de mão: o agente só "sabe", e nada acontece até você pedir algo.
- **Em toda conversa nova.** Garante o painel sempre, mas gasta um turno a cada vez. Recusada no painel.

## Riscos

- **O agente responde no terminal em vez do painel.** É o que a mensagem tenta evitar. Se acontecer, o resultado é
  o mesmo de hoje, não um defeito.
- **Mudança na linha de comando dos agentes.** Os argumentos estão na tabela de `coding_agents`, com teste. Um
  agente que mude o jeito de receber a mensagem quebra só a mensagem, não a abertura da aba: se o agente sair com
  erro em até 15 s, a IDE avisa e aponta o `prompt` do lançador, como já faz com a retomada.
- **Texto do usuário no shell.** O `first_message` vai para o comando por `quote`, nunca interpolado sem aspas.

## Tamanho

**[Recomendação]** Pequeno: a tabela de argumentos em `coding_agents` com testes, a marca no estado salvo, o
`prompt` nos lançadores, a linha do "ensinar" no lançador, a chave nos 8 idiomas e a documentação
(`docs/terminais-de-agente.md`, `docs/features*.md`).

## Decisões

Aprovadas no painel em 2026-12-01:

1. **Quando:** na primeira vez de cada agente em cada projeto.
2. **Como:** como argumento do comando; colar sem Enter quando o agente não aceita argumento.
3. **Projeto sem instruções:** o aviso no lançador, com o botão **Ensinar e abrir**.
4. **Texto:** o padrão proposto em [O texto](#3-o-texto).

## Andamento

**2026-12-01:** implementada.

- `tea_core::coding_agents::{with_message, shell_word, intro_key}`, com testes; `CoreEvent::LaunchAgent` ganhou
  `intro: Option<Intro>`. A extensão do terminal roda o comando com a mensagem, mas guarda na aba o comando sem ela
  (a retomada usa esse).
- **O item 4 já existia:** o lançador perguntava antes se gravava as instruções (*Gravar e abrir*, *Só abrir*, *Não
  perguntar neste projeto*). Ficou como estava; a mensagem só vai quando as instruções estão no projeto (desta
  versão ou de uma IDE mais nova).
- No Windows a mensagem vai entre aspas duplas para o `cmd.exe`, sem `"`, `%` e quebras de linha.
- **Ficou de fora:** o aviso quando um agente sai com erro logo depois de receber a mensagem (o risco de mudança na
  linha de comando dos agentes). A primeira linha da aba mostra o comando inteiro que rodou.
