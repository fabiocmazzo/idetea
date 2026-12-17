# IDE TEA : fonctionnalités et raccourcis

[English](features.md) · **Français** · [Deutsch](features.de.md) · [Italiano](features.it.md) · [日本語](features.ja.md) · [中文（简体）](features.zh-CN.md)

La liste complète, pour le lecteur technique. Pour la version courte, voir le [README](../README.fr.md).

> Avant la 1.0. Compilé et testé sous Linux, macOS (Apple Silicon) et Windows (x86_64).

## Éditeur

- Ouvrir un fichier par son nom (`Ctrl+P`) avec une recherche floue ; `main.rs:42` saute directement à la ligne.
- Aller à un symbole (fonction, type, méthode…) dans le fichier (`Ctrl+Shift+O`) ou dans le projet (`Ctrl+T`).
- Onglets avec un marqueur de modification ; ouvrir (`Ctrl+O`), enregistrer et enregistrer sous, avec la boîte de
  dialogue de fichiers du système.
- Coloration syntaxique pour environ 200 langages et types de fichiers (TOML, `.env`, INI, Dockerfile, TypeScript, Zig,
  [Ziex](https://ziex.dev) `.zx`…) ; thèmes clair et sombre (plus les thèmes d'iced : Nord, Dracula…). D'autres
  langages : placez des fichiers `.sublime-syntax` dans `~/.config/idetea/syntaxes/` (lus à l'ouverture de l'IDE).
- Rechercher et remplacer, aller à la ligne, annuler/rétablir, curseurs multiples, repli du code et un mode vim
  facultatif.
- Sélection en colonne : `Maj+Alt+glisser` ou glisser avec le bouton du milieu donne un curseur par ligne, chacun avec
  sa partie sélectionnée (les tabulations et les caractères larges gardent le rectangle droit) ; `Ctrl+Maj+Alt+flèches`
  l’agrandit au clavier. `Ctrl+Alt+Haut`/`Bas` ajoute un curseur au-dessus/en dessous et garde la colonne à l’écran,
  même après des lignes courtes.
- Zoom temporaire de l'éditeur (`Ctrl+=` / `Ctrl++`, `Ctrl+-`, `Ctrl+0` ou `Ctrl+molette`), partagé par les onglets
  ouverts et les divisions ; le terminal et la taille de base configurée ne changent pas.
- Aperçu Markdown et SVG à côté de l'éditeur (`Ctrl+Shift+V` ou le bouton de la barre d'onglets), mis à jour pendant
  la frappe.
- Les images (png, jpg, gif, webp, bmp, ico…) s'ouvrent dans un onglet, avec zoom à la molette et déplacement.
- Le PDF s'ouvre dans un onglet (rendu par `hayro`, Rust pur), avec zoom et ajustement à la largeur.
- CSV, TSV et JSONL s'ouvrent en tableau (le bouton de la barre d'onglets ou `table.toggle` revient au texte) : trier
  et filtrer sans toucher au fichier ; modifier une cellule ne change que ce champ dans le texte (guillemets gardés,
  `Ctrl+Z` l'annule). En JSONL, une cellule prend du JSON, et une valeur invalide est refusée.
  Glisser le bord d'une colonne la redimensionne ; cliquer les numéros de ligne (Maj étend), `Ctrl+C` les copie
  en TSV, `Ctrl+Maj+C` en CSV. `[table] max_mb` (50 par défaut) fixe la taille maximale.
  Lignes et colonnes depuis la barre : *+ Ligne* après la ligne choisie, *Supprimer les lignes* (ou `Suppr` sur les
  lignes choisies), *+ Colonne* et *Supprimer la colonne* ; deux clics sur un nom de colonne le renomment (en JSONL,
  la clé dans chaque objet). Chaque action est un pas dans l’annulation, et le reste du texte ne bouge pas.
- Conserve les CRLF. Les fichiers dans d'autres encodages s'ouvrent et s'enregistrent dans le leur (BOM, UTF-16,
  `charset` de `.editorconfig`, un encodage CJK deviné comme Shift_JIS, GBK, Big5 ou EUC-KR
  quand le texte le confirme, sinon `[editor] fallback_encoding`, `windows-1252` par défaut) ; un clic sur l'encodage
  dans la barre d'état rouvre ou enregistre avec un autre. Un caractère qui ne rentre pas est refusé à
  l'enregistrement, jamais changé en `?`. Les fichiers binaires ne s'ouvrent pas.
- Gros fichiers : un fichier de 50 Mo s'ouvre en moins de 0,1 s. Un fichier d'une seule ligne géante (JSON ou JS
  minifié) s'ouvre dans un mode léger, sans couleurs et avec retour à la ligne, pour que la fenêtre ne se fige pas.
- Facultatif à l'enregistrement : supprimer les espaces en fin de ligne, saut de ligne final, mettre en forme avec le
  serveur de langage. Un `.editorconfig` dans le projet l'emporte.

## Projet

- **Arborescence :** créer, renommer et supprimer (vers la corbeille), révéler le fichier courant, couleurs git
  (modifié, nouveau, conflit, ignoré).
- **Recherche dans le projet** au fil de la frappe, en respectant `.gitignore`, avec expression régulière, mot entier
  et respect de la casse. Un clic droit sur un dossier ou un fichier ne cherche que là (une pastille du panneau
  l'enlève). Fichiers à inclure et à exclure : des motifs séparés par des virgules (`src/**`, `*.test.rs`), derrière
  Filtres. Chaque occurrence est surlignée ; l'aperçu du remplacement barre l'ancien passage et surligne le nouveau.
  Haut et Bas parcourent les résultats, Entrée ouvre la ligne, Gauche et Droite replient un fichier. `F4` et
  `Maj+F4` vont au résultat suivant et précédent, même depuis l'éditeur. Les lignes de contexte viennent de
  `[search] context_lines` (0 par défaut) et d'un bouton. Les 20 dernières requêtes restent dans l'historique.
- **Menus du clic droit** sur l'arborescence, les onglets et les fichiers du panneau git.
- **Tâches** (`Ctrl+Shift+B`) : vos propres commandes, depuis la configuration, plus ce que l'IDE trouve dans le projet
  (cargo, scripts de `package.json`, cibles de Makefile, étapes de `build.zig`), avec la sortie dans le terminal. Les
  modules MoonBit reçoivent aussi `moon check`, `build`, `test` et `fmt --check`, lancés depuis le `moon.mod` le plus
  proche du fichier actif.
- **Nouveau projet** (« Projet : nouveau… » ou `idetea new <folder>`) : dossier, git, les compétences d'agent d'un
  modèle (vide, Rust, site web, Python, FastAPI) et une demande initiale dans `AGENTS.md`. Voir
  [skills.fr.md](skills.fr.md).

## Langages (LSP)

- Erreurs et avertissements (soulignements ondulés et survol du diagnostic dans l'éditeur, panneau Problèmes et un
  compteur dans la barre d'état), complétion, aller à la définition, mettre en forme.
- Actions de code (`Ctrl+.`) : les corrections et refactorisations que le serveur propose pour l'erreur ou la
  sélection (import manquant, générer une fonction, extraire une variable), la recommandée en premier. Les
  soulignements suivent le texte modifié jusqu'à ce que le serveur envoie de nouveaux diagnostics.
- Inlay hints : le type déduit des variables et le nom des paramètres dans les appels, en gris dans le code. Le curseur
  passe par-dessus et ils ne sont jamais enregistrés. Activés par défaut ; `Ctrl+Alt+I` les active et les désactive,
  `[lsp] inlay_hints = false` pour de bon.
- Couleurs sémantiques : le serveur de langage dit ce qu'est chaque nom, et les paramètres, les champs, les appels
  de fonction, les types, les modules et les variables mutables ont leurs propres couleurs par-dessus celles de la
  grammaire : celles du thème, ou celles de l'IDE quand le thème ne les distingue pas (les variables locales
  ordinaires gardent la couleur de la grammaire). Activées par défaut ; `[lsp] semantic_tokens = false` les désactive.
- Aller à l'implémentation (`Ctrl+F12`) et au type ; avec plusieurs résultats, la liste va dans le panneau.
- Rechercher les références (`Shift+F12`, ou `Ctrl+clic` sur la déclaration) groupées par fichier, et retour/avancer
  après chaque saut (`Alt+←` / `Alt+→`, ou les boutons latéraux de la souris).
- Hiérarchie d'appels (`Alt+Shift+H`) : qui appelle une fonction, et ce qu'elle appelle, sous forme d'arbre qui se
  charge à mesure que vous l'ouvrez.
- Panneau Plan (`Alt+7`) : fonctions, structs, méthodes et champs du fichier, en indiquant ce qui est public, privé ou
  restreint (`pub(crate)`, `protected`…), avec le symbole sous le curseur mis en évidence.
- Fil d'Ariane au-dessus de l'éditeur : `projet › dossier › fichier › impl App › fn update`, le chemin et les symboles
  où se trouve le curseur. Un dossier montre le fichier dans l'arborescence ; un symbole y saute.
  `[editor] breadcrumbs = false` le coupe.
- Police du code : JetBrains Mono est fournie ; toute police installée fonctionne (`[editor] font = "Fira Code"`),
  avec ses ligatures. L'épaisseur et la hauteur de ligne aussi (`font_weight`, `line_height`), également dans
  Paramètres → Apparence. L'éditeur, ses numéros de ligne et le terminal utilisent la même police.
- Icônes de fichiers par langage et par type (le jeu Seti de VS Code, intégré, plus les icônes propres à l'IDE pour
  Hare et MoonBit) dans l'arborescence, les onglets, Ctrl+P, le fil d'Ariane, les résultats de recherche et le panneau
  git. `[ui] file_icons = "none"` (ou Paramètres → Apparence) revient à une seule icône pour chaque fichier.
- Shift+clic étend la sélection depuis le dernier clic (ou depuis le curseur, après l'avoir déplacé au clavier).
- Mot par mot : `Ctrl+Left/Right` déplace (avec `Shift`, sélectionne), `Ctrl+Backspace/Delete` efface. `Home` va au
  premier caractère de la ligne, puis à la colonne 0. `Shift+Tab` retire l'indentation.
- Raccourcis de VS Code là où ils différaient : replier/déplier le bloc sous le curseur avec `Ctrl+Shift+[` / `]`,
  rouvrir le dernier onglet fermé avec `Ctrl+Shift+T`, panneau inférieur avec `Ctrl+J`, terminal avec `` Ctrl+` `` ou
  `Ctrl+'`.
- Déjà configurés : rust-analyzer, clangd, pyright, typescript-language-server, gopls, lua-language-server, zls (Zig),
  `zx lsp` ([Ziex](https://ziex.dev) ; sans la CLI `zx`, un projet Ziex construit son propre serveur avec `zig build`),
  `hare-lsp -S` et `moon lsp`. Installez seulement le serveur ; vous pouvez changer la commande, le désactiver ou en
  ajouter d'autres dans la configuration. Le serveur de Hare se limite aux diagnostics d'analyse syntaxique, à la définition, au
  survol et aux symboles du document ; la prise en charge de MoonBit couvre `.mbt`, `.mbti` et `.mbt.md` (Markdown
  avec des blocs MoonBit), selon les capacités de la chaîne d'outils installée. Le détail par langage :
  [languages.fr.md](languages.fr.md).

## Terminal

- Terminal intégré (alacritty) dans le panneau inférieur, avec les couleurs et la police du thème.
- Plusieurs shells dans des onglets (« Terminal 1 », « Terminal 2 »…), plus l'onglet propre à la tâche ; `+` en ouvre
  un, `×` le ferme, `exit` ferme l'onglet.
- Les raccourcis du shell (`Ctrl+C`, `Ctrl+W`…) vont au shell ; les raccourcis `Ctrl+Shift` de l'IDE continuent de
  fonctionner.
- Chaque onglet affiche un point avec son état : en cours, nouvelle sortie que vous n'avez pas vue, demande votre
  attention (la cloche, ou les hooks d'un agent) et, à la fin, le code de sortie (vert ou rouge) ; l'infobulle
  l'explique. Les onglets de shell prennent le titre que le shell définit.
- Les agents atteignent leur propre onglet : chaque onglet reçoit `IDETEA_TERMINAL`, et les hooks de Claude Code
  installés par `idetea mascot setup-hooks` marquent l'onglet où tourne l'agent quand il demande une permission ou
  finit son tour.
- `Ctrl+Shift+PgDn` / `Ctrl+Shift+PgUp` passent d'un onglet de terminal à l'autre, même depuis le terminal.
  *Terminal : aller à…* liste les onglets avec leur état ; *Terminal : prochain onglet qui vous attend* va au
  suivant qui a besoin de vous. Un double-clic sur un onglet (ou *Terminal : renommer l’onglet*) le nomme.
- Fermer un agent ou une tâche encore en cours demande d'abord.
- Deux terminaux côte à côte (`Ctrl+Shift+5` ou le bouton de division) ; cliquer ou taper dans l'un lui donne le
  focus.
- Un terminal peut passer dans un onglet de l'éditeur, à côté du code et sur toute la hauteur (*Terminal : déplacer
  vers l'éditeur*, ou le bouton ↗ de la barre du panneau) : le même programme, avec son point d'état sur l'onglet. Il
  participe à l'éditeur divisé et à `Ctrl+PgUp/PgDn` ; le menu de son onglet propose *Déplacer vers le panneau* et
  *Renommer*. Fermer l'onglet arrête le terminal (un agent en cours demande d'abord). Le lanceur liste chaque agent
  aussi « dans l'éditeur » ; `[agents] open_in = "editor"` en fait le choix par défaut. À la réouverture de l'IDE,
  les terminaux reviennent là où ils étaient.
- Le panneau *Exécutions* (l'icône d'arbre, ou *Terminal : exécutions*) montre ce que chaque terminal exécute, y
  compris les commandes d'un agent : l'arbre des processus avec commande, durée, CPU, mémoire et ports en écoute (un
  port s'ouvre dans le navigateur). Les processus sortis de l'arbre (`nohup`, `setsid`) apparaissent quand même,
  retrouvés par le `IDETEA_TERMINAL` de l'onglet. *Arrêter* envoie SIGTERM et devient *Forcer* si le processus est
  encore là 3 s plus tard ; arrêter tout un terminal ou un processus hors de l'arbre demande d'abord. Avec les hooks
  de `idetea mascot setup-hooks`, chaque commande de Claude Code affiche la courte description que l'agent lui a
  donnée. La barre d'état compte les exécutions. Linux et macOS (ports : Linux seulement).
- Recherche dans le terminal (la loupe, ou *Terminal : rechercher*) : texte simple, le résultat le plus récent
  d'abord.
- `[terminal] scrollback` fixe le nombre de lignes que garde chaque onglet (10000 par défaut).
- `Ctrl+clic` (`Cmd+clic` sur macOS) suit ce que montre le terminal. Un chemin de fichier (`src/main.rs:42:5`, le
  `-->` de rustc, le `File "x.py", line 3` de Python, le `at f (x.ts:8:2)` de Node, `x.cs(10,5)`) s’ouvre dans un
  onglet à cette ligne, seulement si le fichier existe ; un chemin relatif est cherché dans le dossier courant du
  shell, le dossier où l’onglet s’est ouvert et la racine du projet. Un dossier du projet est montré dans l’arbre.
  Les liens `http(s)` et `mailto`, et les liens OSC 8 (`ls --hyperlink`, `gh`), s’ouvrent dans le système ; les
  autres schémas (`ssh:`, `magnet:`) sont copiés à la place. Tant que `Ctrl` est enfoncé, un cadre montre la
  destination du lien.
- Une fine barre de défilement à droite de chaque terminal, dans sa propre bande pour ne jamais cacher le texte :
  faites glisser le curseur, ou cliquez sur la piste pour avancer d’une page. Elle disparaît sur l’écran alternatif
  (vim, less, htop).
- Les onglets de terminal reviennent à la réouverture de l’IDE : les shells d’eux-mêmes, avec leur nom ; les
  agents ouverts par le lanceur seulement si vous le voulez (*Tout reprendre*, *Choisir…*, *Non*, ou plus tard
  *Terminal : reprendre les agents de la session précédente*). Claude Code et Codex reprennent la même
  conversation ; les autres agents en commencent une nouvelle.
- Tout autre agent reprend aussi sa conversation quand son lanceur dit comment : `"Mon agent" = { command =
  "mon-agent", resume = "mon-agent --continue" }` dans `[agents.launchers]`.
- Les shells se rouvrent dans le dossier où ils étaient (Linux et macOS), et l’onglet affiché et la division
  reviennent aussi.
- `[terminal] keep_scrollback = true` garde les dernières lignes de chaque onglet à la fermeture et les affiche une
  fois au-dessus de la nouvelle invite. Désactivé par défaut : un terminal contient des mots de passe et des jetons.
  Le texte reste hors du projet, lisible par vous seul.
- `[terminal] persist` (activé par défaut ; Linux et macOS) fait tourner les terminaux (shells, agents, la tâche et
  les demandes d’agents) dans un processus à part (`idetea pty-host`), qui continuent quand l’IDE se ferme, plante ou
  est réinstallé. À la réouverture du projet, chaque onglet se reconnecte sans rien demander au même programme et
  affiche son écran. Les terminaux qu’aucun onglet ne réclame (après un plantage) sont listés à l’ouverture, pour les
  reconnecter ou les arrêter. Fermer un onglet termine son programme ; un terminal sans IDE connecté depuis
  `[terminal] persist_days` (7 par défaut) est arrêté. `idetea status` liste les terminaux du projet dans l’hôte.
  `persist = false` (et Windows, pour l’instant) ferme les terminaux avec l’IDE.

## Git

- Branche, commits en avance/en retard et nombre de modifications dans la barre d'état.
- Panneau avec indexer/désindexer par fichier ou pour tout, diff coloré, valider, abandonner les modifications (avec
  confirmation).
- Pousser, tirer et récupérer. L'IDE n'attend jamais un mot de passe : il utilise votre agent ssh ou votre assistant
  d'identifiants git.
- Marques dans la marge de l'éditeur sur les lignes ajoutées, modifiées ou supprimées depuis le dernier commit ; un
  clic sur une marque montre les anciennes lignes et peut les annuler.
- Auteur et commit de la ligne du curseur (blame) dans la barre d'état, avec les détails et un bouton pour copier le
  hash.
- Changer ou créer une branche depuis la palette (*Git : changer de branche*).
- Utilise le `git` installé, donc votre configuration, vos hooks et vos identifiants s'appliquent.

## Débogage

- Points d'arrêt d'un clic sur le numéro de ligne (`F9`) ; ils suivent le texte pendant l'édition.
- `F5` compile et lance : dans les projets Rust, il utilise `cargo build` et trouve l'exécutable ; dans les projets
  Zig, `zig build` et les exécutables de `zig-out/bin` ; dans les modules MoonBit,
  `moon build --target native -g` (expérimental, voir [languages.fr.md](languages.fr.md#moonbit)) ; ailleurs, une
  section `[debug]` de la configuration indique le programme, les arguments et la commande de compilation.
- Pas à pas principal, détaillé et sortant (`F10`, `F11`, `Shift+F11`), suspendre et arrêter, avec la ligne courante
  marquée dans l'éditeur.
- Panneau avec la pile des appels (un clic va au cadre), les variables en arbre, et la sortie du programme.
- Utilise `gdb` 14 ou plus récent (Rust, C, C++, Zig et, à titre expérimental, MoonBit), ou `lldb-dap` sous macOS.

## Travailler avec les agents

Tout cela, ce sont de simples fichiers dans le dossier `.idetea/` du projet, donc tout agent qui lit et écrit des
fichiers peut s'en servir. « Interfaces : enseigner aux agents de ce projet » écrit les instructions dans `AGENTS.md`
et `CLAUDE.md`.

- **Panneau Interfaces** (`.idetea/ui/<name>.json`) : l'agent écrit un document, l'IDE l'affiche comme un formulaire
  (texte, Markdown, select, case à cocher, champ, boutons, étapes pour les tests manuels, fichiers à éditer, images,
  galeries, sprites animés, sons avec forme d'onde et niveau de crête, tableaux où choisir des lignes) et écrit votre réponse dans
  `.idetea/ui/responses/`. Le panneau indique si l'agent attend encore. Format :
  [docs/interfaces/formato.md](interfaces/formato.md) (en portugais pour l'instant).
- **Terminaux d'agent** (`.idetea/agents/<name>.json`) : l'agent demande un terminal avec une commande ; l'IDE montre
  la demande entière dans un onglet « demande de terminal » et ne l'exécute qu'après votre autorisation. La
  progression va dans `<name>.status.json` (`pending`, `running`, `exited` avec le code, `refused`, `closed`,
  `invalid`, `lost`) ; supprimer la demande arrête le terminal (si la commande est déjà terminée, l'onglet reste
  jusqu'à ce que vous le fermiez).
- **Autoriser un lot :** avec deux demandes ou plus en attente, l'onglet les liste toutes, en entier, avec
  **Tout autoriser** et **Tout refuser** ; seules les copies affichées s'exécutent, chacune dans son onglet.
  `idetea run --wait a b c` attend un lot et affiche le code de chacune.
- **Liste d'autorisation :** `[agents] allow = ["npm run dev", "claude *"]` dans votre configuration utilisateur
  exécute ces commandes sans demander : la commande exacte, ou un préfixe suivi seulement d'arguments simples (pas de
  `;`, `&`, `|`, `$`, accents graves, redirections…). Dans une configuration de projet, elle est ignorée, avec un
  avertissement.
- **Lancer un agent** (`Ctrl+Shift+A`, aussi sur l'écran d'accueil) : les agents de code trouvés dans le PATH
  (Claude Code, Codex, Gemini CLI, OpenCode, Aider, Cursor Agent) et vos propres `[agents.launchers]`, dans un onglet
  de terminal, dans le dossier du projet ou dans un nouveau worktree (`.idetea/worktrees/launch-<branche>`, retiré à
  la fermeture de l'onglet s'il est propre ; la branche reste). `[agents] default` vient en premier. Les lanceurs ne
  comptent que dans votre config utilisateur. Si `AGENTS.md`/`CLAUDE.md` n'a pas les instructions de cet IDE, il
  demande d'abord : les écrire, juste ouvrir, ou ne plus demander dans ce projet.
- **Message initial** (RFC 0030) : la première fois que chaque agent s'ouvre depuis le lanceur dans un projet qui a
  les instructions du panneau, il commence par un court message qui lui demande d'utiliser le panneau Interfaces et
  d'y confirmer qu'il est prêt. Il part en argument (`claude "…"`, `codex "…"`, `opencode --prompt "…"`,
  `gemini -i "…"`) ou par le `prompt = "x --ask {}"` d'un lanceur ; sinon il est collé sans Entrée. Jamais sur une
  conversation reprise. `[agents] first_message` change le texte (`""` le coupe) ; « Agents : envoyer le message initial à la prochaine ouverture » remet à zéro.
- **Envoyer le contexte à l'agent** (`Ctrl+L` dans l'éditeur) : l'emplacement du curseur (ou la sélection, avec le
  texte dans un bloc de code) et les problèmes de ces lignes, collés dans l'onglet d'agent à l'écran ou le dernier
  utilisé, sans être envoyés. Sans onglet d'agent, le lanceur s'ouvre d'abord. Un clic droit dans le panneau des
  problèmes envoie un problème. `idetea agent [nom] [--worktree <branche>]` demande un onglet d'agent depuis un
  terminal (`--list` les affiche).
- **Mémoire du projet :** les instructions enseignent aussi une mémoire partagée en fichiers simples sous git : des
  faits dans `docs/memory/` (un par fichier, avec un index que les agents lisent d'abord) et les décisions
  d'architecture en ADR dans `docs/decisions/`. Tout agent qui lit `AGENTS.md`/`CLAUDE.md` s'en sert. Voir
  [project-memory.md](project-memory.md) (en anglais).
  Le panneau **Mémoire du projet** liste faits et décisions avec recherche, les ouvre et les supprime, et signale les
  faits anciens, les chemins disparus et ce qui ressemble à un identifiant secret. Dans l'historique des Interfaces,
  **Enregistrer comme décision** transforme une question répondue en ADR.
- **Assistants dans leur propre worktree :** `"worktree": "<branch>"` exécute la commande dans
  `.idetea/worktrees/<name>` sur cette branche. Chaque commande reçoit `IDETEA_ANSWER`, un fichier du projet principal
  pour la réponse. Supprimer la demande retire le worktree s'il n'a rien de non validé ; la branche reste toujours.
- **Commandes pour les agents :** `idetea ask` (une question dans le panneau, en attendant la réponse), `idetea run`
  (un terminal, en attendant la fin et la réponse de l'assistant), `idetea status` (ce que vous avez d'ouvert, les
  modifications non enregistrées, le curseur), `idetea open file:line` (vous montre un fichier), `idetea history` (ce
  que vous avez répondu dans le panneau) et `idetea mascot` (état de la mascotte et bulle, en temps réel). Elles font
  le travail de fichiers ci-dessus en un appel, avec les mêmes approbations.
- **Mascotte réactive (Tea) :** une carte tasse en pixel art dans le coin inférieur droit (repliable dans la barre
  d'état, ou basculée depuis la palette de commandes) qui surveille `.idetea/` en temps réel (`idle`, `working`,
  `thinking`, `attention`, `celebrating`, `error`, `sleeping`, plus les expressions interactives `curious` et
  `annoyed` au survol, au double-clic ou quand on la pousse). Chaque situation a plusieurs courtes répliques ; la même
  n'est pas montrée deux fois de suite. Elle remarque aussi un enregistrement de fichier, la fin ou l'échec de la
  compilation du débogueur, une longue inactivité (elle s'assoupit, et se réveille à votre retour) et l'heure de la
  journée, y compris une douce invitation à se reposer tard le soir. Cliquer sur la bulle ouvre le panneau Interfaces,
  Terminal ou Problèmes et ne prend jamais le focus. Elle parle aussi une fois d'un conflit sur disque avec des
  modifications non enregistrées, d'un conflit git, de la fin d'une tâche du terminal, d'une session de débogage
  terminée, d'un caractère que l'encodage ne garde pas et d'un remplacement dans plusieurs fichiers. Les
  avertissements et les erreurs qui viennent de disparaître n'apparaissent qu'en mode `chatty`. Les Paramètres
  écrivent les mêmes interrupteurs. `idetea mascot setup-hooks` installe les hooks de Claude Code dans le projet
  et laisse ceux qui sont déjà là. Avec `[mascot] tips = true` (et `chatty` différent de `quiet`),
  elle mentionne de temps en temps un vrai raccourci. `[mascot] chatty` vaut `quiet`, `normal` ou `chatty`. Les agents
  ou les hooks peuvent aussi la piloter directement via
  `idetea mascot <state> [--text "…"] [--source <name>] [--ttl <secs>]`, et des packs de sprites personnalisés
  fonctionnent via `.idetea/mascot/mascot.toml` ou `~/.config/idetea/mascots/<pack>/mascot.toml`
  (`[mascot] enabled = true`).
- **Sélectionner et copier le texte :** « Sélectionner le texte » en haut d'une interface (ouverte ou dans
  l'historique) montre ses textes dans un éditeur en lecture seule : sélection à la souris, copie avec Ctrl+C ;
  « Afficher mis en forme » revient à l'affichage formaté.
- **De meilleures décisions dans le panneau :** une option de `select` (ou un élément de `gallery`) peut être `recommended`, avec une `note` qui explique pourquoi ; `number` et `slider` donnent un nombre JSON avec `min`, `max` et un avertissement hors limites ; `show_if` n’affiche un composant que lorsqu’un autre champ a une valeur (une comparaison simple, jamais une expression), et un champ caché ne bloque pas le bouton ; `columns` met jusqu’à 4 composants côte à côte, l’un sous l’autre dans un panneau étroit.
- **Pièces jointes dans la réponse :** à côté du commentaire, *Joindre une capture de l’IDE* (la fenêtre de l’IDE seulement, au clic) et *Joindre un fichier…* (jusqu’à 8 Mo). Vous voyez une miniature et pouvez la retirer avant de répondre ; l’IDE la copie dans `.idetea/ui/responses/<nom>/anexos/` et la réponse la liste. Un bouton avec `"attach": "screenshot"` en attend une.
- **Historique des questions :** l'IDE conserve chaque question, votre réponse, votre commentaire et le moment où
  l'agent l'a lue, dans `.idetea/history/` (hors de git, jusqu'à ce que vous l'effaciez). Le panneau **Historique
  Interfaces** à gauche (masqué par défaut) liste d'abord les questions ouvertes, puis les questions répondues par
  jour, avec recherche ; une entrée s'ouvre en lecture seule, telle que vous y avez répondu.
- **Corriger ce projet** (« Interfaces : corriger ce projet ») : remet `.idetea/` dans un état utilisable après un
  plantage ou une mauvaise édition. **Compétences :** `idetea skills` installe des compétences d'agent depuis un dépôt
  git dans le projet ([skills.fr.md](skills.fr.md)).

Détails (en portugais pour l'instant) : [terminais-de-agente.md](terminais-de-agente.md). Compétences :
[skills.fr.md](skills.fr.md).

## Interface

- Palette de commandes avec chaque commande et son raccourci (`Ctrl+Shift+P`).
- Aide (`F1`) avec tous les raccourcis actuels et un court guide.
- Paramètres (`Ctrl+,`) : apparence (mascotte comprise), extensions, raccourcis (enregistre la touche que vous pressez) et serveurs de
  langage.
- Barre d'activités pour afficher et masquer les panneaux ; les panneaux se redimensionnent à la souris.
- Écran d'accueil quand aucun fichier n'est ouvert : nouveau fichier, ouvrir un fichier ou un dossier, fichiers et
  projets récents, et les principaux raccourcis. Taper ou `Ctrl+N` ramène un éditeur sans titre.
- Panneaux en îlots arrondis sur un fond plus sombre, avec de fines barres de défilement en pilule qui s'estompent
  quand la souris s'éloigne ; `[ui] style = "classic"` garde tout sur un seul fond, séparé par des lignes. La palette,
  les menus et les boîtes de dialogue entrent en douceur ; `[ui] animations = false` coupe cela.
- Interface en portugais, anglais, espagnol, français, allemand, italien, japonais et chinois simplifié
  (`[ui] language`, ou celle du système). Cela prend effet après le redémarrage de l'IDE.

## Ne pas perdre le travail

- Fermer un onglet ou quitter avec des modifications non enregistrées demande toujours confirmation d'abord.
- Supprimer un fichier l'envoie à la corbeille du système.
- Les fichiers modifiés hors de l'IDE (terminal, `cargo fmt`, un autre éditeur, `git checkout`) sont signalés :
  l'arborescence et git s'actualisent, les onglets sans modifications se rechargent, et les onglets avec des
  modifications sont conservés, avec un avertissement.

## Principaux raccourcis

| Raccourci | Action |
|---|---|
| `Ctrl+P` | Ouvrir un fichier par son nom |
| `Ctrl+Shift+P` | Palette de commandes |
| `F1` | Aide : tous les raccourcis et le guide |
| `Ctrl+,` | Paramètres |
| `Ctrl+O` / `Ctrl+S` / `Ctrl+Shift+S` | Ouvrir / enregistrer / enregistrer sous |
| `Ctrl+B` | Afficher/masquer l'arborescence |
| `Ctrl+Shift+F` | Rechercher dans le projet |
| `F4` / `Maj+F4` | Résultat de recherche suivant / précédent |
| `` Ctrl+` `` / `Ctrl+'` | Terminal |
| `Ctrl+Shift+PgDn` / `Ctrl+Shift+PgUp` | Onglet de terminal suivant / précédent |
| `Ctrl+Shift+5` | Diviser le terminal |
| `Ctrl+Shift+T` | Rouvrir le dernier onglet fermé |
| `Ctrl+Shift+G` | Git |
| `Ctrl+Shift+M` / `F8` | Problèmes / problème suivant |
| `F12` | Aller à la définition |

Tous peuvent être changés dans les paramètres ou dans `~/.config/idetea/config.toml`.

## Compiler depuis les sources

```sh
git clone https://github.com/fabiocmazzo/idetea && cd idetea
cargo build --release      # exécutable dans target/release/idetea
```

Avec [`just`](https://github.com/casey/just), `just run` installe aussi l'icône pour le panneau de votre bureau. Dans
un terminal, `idetea .` ouvre l'IDE et rend l'invite ; `idetea -f .` reste attaché (avec les journaux).

## Feuille de route

- [x] Éditeur, onglets, thèmes, palette, configuration TOML, arborescence, barre d'état.
- [x] Recherche dans le projet, LSP, panneau Problèmes, terminal intégré.
- [x] Git (y compris pousser/tirer), menus contextuels, aide, paramètres, icônes, panneaux redimensionnables.
- [x] Débogage avec gdb : points d'arrêt, pas à pas, pile des appels et variables.
- [x] Agents : panneau Interfaces, terminaux d'agent, liste d'autorisation, assistants dans des worktrees, nouveau
  projet avec des compétences.
- [ ] Extensions tierces en WASM, sans recompiler l'IDE (un prototype existe derrière la fonctionnalité `plugins`).
- [ ] Davantage d'adaptateurs de débogage (codelldb, debugpy, delve…).
- [x] Encodages autres que l'UTF-8.
- [ ] Une vue de fusion à 3 voies ; le stash depuis l'interface.

Le plan détaillé, phase par phase, est dans [SPEC.md](../SPEC.md) (en portugais).
