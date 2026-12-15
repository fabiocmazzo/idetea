## Terminal
terminal-start-error = Terminal : impossible de démarrer le shell : { $error }
terminal-persist-failed = Terminal : le shell s’est ouvert ici, sans `[terminal] persist` (pty-host : { $error })
cmd-terminal-focus = Terminal : ouvrir et donner le focus
cmd-terminal-new = Terminal : nouveau terminal
cmd-terminal-close = Terminal : fermer le terminal
cmd-terminal-restart = Terminal : redémarrer le shell
terminal-ended-n = Terminal { $number } fermé
terminal-link-copied = Adresse copiée (ce type de lien ne s’ouvre pas depuis le terminal) : { $url }
terminal-link-failed = Impossible d’ouvrir { $url } : { $error }
terminal-not-running = Le shell n'est pas en cours d'exécution.
terminal-start = Démarrer le terminal

## Tâches
terminal-task-error = Tâche : impossible de démarrer : { $error }
terminal-tab-n = Terminal { $number }
terminal-close = Fermer le terminal
terminal-tab-task = Tâche : { $name }
terminal-close-task = Fermer la tâche

## Terminaux demandés par les agents
terminal-tab-agent = Agent : { $title }
terminal-tab-request = { $count ->
    [one] { $count } demande de terminal
   *[other] { $count } demandes de terminal
}
agent-request-notify = Un agent demande un terminal : { $title }. Voyez le panneau Terminal.
agent-request-auto = Demande de terminal "{ $title }" en cours sans confirmation : elle est dans [agents] allow de votre configuration ("{ $entry }").
agent-request-someone = Un agent
agent-request-title = { $who } demande un terminal : { $title }
agent-request-command = Commande (exécutée exactement ainsi) :
agent-request-cwd = Dans le dossier : { $cwd }
agent-request-worktree = S'exécute dans son propre arbre de travail (worktree) : branche { $branch }, dans { $path } (créé à partir de HEAD si la branche n'existe pas)
agent-worktree-kept = Le worktree { $path } a été conservé : { $error }
agent-request-warning = Elle s'exécute avec vos permissions, comme si vous l'aviez saisie. N'autorisez que ce que vous reconnaissez.
agent-request-allow = Autoriser et exécuter
agent-request-refuse = Refuser
agent-request-batch = { $count } demandes de terminal attendent. Vérifiez chaque commande : « Tout autoriser » exécute exactement celles de cet écran, chacune dans son onglet.
agent-request-allow-all = Tout autoriser ({ $count })
agent-request-refuse-all = Tout refuser
agent-done = Terminé avec le code { $code }. Entrée ferme l'onglet.
run-bad-arg = idetea run : "{ $arg }" n'est pas valide.
run-usage = Usage : idetea run [--title T] [--name name] [--cwd folder] [--worktree branch] [--keep] [--no-wait] [--timeout seconds] -- <command> ; idetea run --wait <name>... ; idetea run --stop <name>
run-busy = idetea run : il y a déjà une demande "{ $name }" (ou son statut) ; choisissez un autre --name ou attendez avec idetea run --wait { $name }
run-asked = idetea run : la demande "{ $name }" est dans le panneau Terminal ; en attente que vous l'autorisiez et que la commande se termine
run-exited = idetea run : "{ $name }" s'est terminé avec le code { $code }
run-refused = idetea run : vous avez refusé "{ $name }"
run-invalid = idetea run : la demande "{ $name }" n'est pas valide : { $error }
run-ended = idetea run : "{ $name }" s'est terminé sans code ({ $state })
run-branch = idetea run : le travail est sur la branche { $branch }
run-timeout = idetea run : le temps est écoulé et "{ $name }" est encore dans le terminal (idetea run --wait { $name } attend à nouveau ; --stop y met fin)

## État des onglets (RFC 0024)
terminal-state-running = En cours
terminal-state-unseen = Nouvelle sortie depuis votre dernier passage
terminal-state-attention = Demande votre attention
terminal-state-exited = Terminé avec le code { $code }
terminal-state-bell = A fait sonner la cloche
terminal-state-turn-done = A fini son tour et vous attend
cmd-terminal-next = Terminal : onglet suivant
cmd-terminal-prev = Terminal : onglet précédent
cmd-terminal-goto = Terminal : aller à…
cmd-terminal-next-attention = Terminal : prochain onglet qui vous attend
cmd-terminal-rename = Terminal : renommer l’onglet
terminal-no-attention = Aucun onglet de terminal ne demande d’attention.
terminal-goto-placeholder = Aller à l’onglet de terminal…
terminal-rename-placeholder = Nom de l’onglet
terminal-rename-reset = Revenir au nom par défaut
terminal-rename-to = Renommer en
terminal-close-running-title = Fermer l’onglet ?
terminal-close-running = { $name } est toujours en cours. Fermer l’onglet arrête le processus.
terminal-close-running-yes = Fermer et arrêter
terminal-close-running-no = Annuler
cmd-terminal-find = Terminal : rechercher
terminal-find-placeholder = Rechercher dans le terminal (Entrée : plus ancien)
terminal-find-older = Plus ancien (haut)
terminal-find-newer = Plus récent (bas)
terminal-find-none = Aucun résultat
terminal-find-close = Fermer la recherche
cmd-terminal-split = Terminal : diviser (ou réunir)
cmd-terminal-to-editor = Terminal : déplacer vers l’éditeur
cmd-terminal-to-panel = Terminal : déplacer vers le panneau
cmd-terminal-runs = Terminal : exécutions (ce que les terminaux exécutent)
cmd-terminal-resume = Terminal : reprendre les agents de la session précédente
cmd-terminal-orphans = Terminal : terminaux de la session précédente encore en cours
terminal-resume-nothing = Aucun agent de la session précédente en attente.
terminal-resume-title = Reprendre les agents ?
terminal-resume-message = { $count ->
    [one] Un agent était ouvert quand l’IDE s’est fermé : { $names }.
   *[other] { $count } agents étaient ouverts quand l’IDE s’est fermé : { $names }.
}
terminal-resume-all = Tout reprendre
terminal-resume-pick = Choisir…
terminal-resume-none = Non
terminal-resume-pick-placeholder = Agent à reprendre…
terminal-resume-same = même conversation
terminal-resume-new = nouvelle conversation
terminal-resume-failed = Impossible de reprendre la conversation de { $title } (code { $code }). Ouvrez-en une nouvelle avec « Agents : lancer… » (Ctrl+Shift+A).
terminal-orphans-title = Terminaux de la session précédente
terminal-orphans-message = { $count ->
    [one] 1 terminal d’une session précédente tourne encore : { $names }.
   *[other] { $count } terminaux d’une session précédente tournent encore : { $names }.
}
terminal-orphans-attach = Reconnecter
terminal-orphans-kill = Les arrêter
terminal-orphans-leave = Les laisser tourner
terminal-orphans-unnamed = terminal { $id }
terminal-orphans-nothing = Aucun terminal de la session précédente ne tourne sans onglet.
terminal-other-host = { $count ->
    [one] 1 terminal de ce projet tourne dans un hôte d’une autre version de l’IDE (idetea { $ide }, pid { $pid }).
   *[other] { $count } terminaux de ce projet tournent dans un hôte d’une autre version de l’IDE (idetea { $ide }, pid { $pid }).
} Cette version ne les reconnecte pas ; ils continuent jusqu’à leur fin. `idetea status` les liste.
terminal-previous-session = — session précédente, { $when } —
agent-request-ignored = Champs inconnus de cette version (ignorés) : { $fields }
agent-intro-sent = Message initial envoyé à l'agent (sa première fois dans ce projet). Changez le texte dans [agents] first_message.
agent-intro-pasted = Message initial collé dans l'agent, sans Entrée (sa première fois dans ce projet) : vérifiez-le et envoyez-le. Changez le texte dans [agents] first_message.
terminal-menu-to-panel = Déplacer vers le panneau
terminal-menu-rename = Renommer
terminal-to-editor-tip = Déplacer vers un onglet de l’éditeur
terminal-nothing-to-move = Aucun terminal à déplacer dans le panneau.
terminal-not-in-editor = L’onglet actif de l’éditeur n’est pas un terminal.

# Painel de execuções (RFC 0031)
runs-title = Exécutions
runs-count = { $count ->
    [one] 1 en cours
   *[other] { $count } en cours
}
runs-bar-tip = Ce que les terminaux exécutent
runs-loading = Lecture des processus…
runs-empty = Aucun terminal n'exécute autre chose que le shell ou l'agent.
runs-closed = De terminaux fermés
runs-outside = Hors de l'arbre (sortis du terminal, mais venus de lui)
runs-col-cmd = Commande
runs-col-time = Durée
runs-col-cpu = CPU
runs-col-mem = Mémoire
runs-go = Aller au terminal
runs-stop = Arrêter
runs-stop-all = Arrêter tout ce que ce terminal exécute
runs-stop-all-title = Tout arrêter dans { $name } ?
runs-stop-all-text = { $count ->
    [one] 1 exécution reçoit SIGTERM, avec ses processus enfants. Le shell ou l'agent continue.
   *[other] { $count } exécutions reçoivent SIGTERM, avec leurs processus enfants. Le shell ou l'agent continue.
}
runs-stop-outside-title = Arrêter un processus hors de l'arbre ?
runs-stop-outside-text = { $cmd } a quitté l'arbre du terminal (par exemple avec nohup ou setsid). Lui et ses processus enfants reçoivent SIGTERM.
runs-stop-confirm = Arrêter
runs-stop-cancel = Annuler
runs-stopping = arrêt…
runs-force = Forcer
runs-copy = Copier la commande
runs-open-port = Ouvrir dans le navigateur
runs-open-failed = Impossible d'ouvrir le navigateur : { $error }
