database-panel = Base de données
cmd-database-focus = Base de données : afficher
cmd-database-new = Base de données : nouvelle connexion
database-connections = Connexions
database-new = Nouvelle connexion
database-empty = Aucune connexion pour l'instant.
database-empty-note = PostgreSQL, MySQL, MariaDB et SQLite. L'IDE ne se connecte que si vous le demandez.
database-test = Tester la connexion
database-testing = Connexion…
database-tested = Connecté : { $version } ({ $ms } ms)
database-edit = Modifier
database-duplicate = Dupliquer
database-copy = { $name } (copie)
database-copy-n = { $name } (copie { $n })
database-delete = Supprimer
database-delete-title = Supprimer la connexion { $name } ?
database-delete-detail = La connexion est retirée de l'IDE, et le mot de passe du trousseau si aucune autre connexion ne l'utilise. La base de données ne change pas.
database-password-left = La connexion a été supprimée, mais le mot de passe est toujours dans le trousseau. { $error }
database-cancel = Annuler
database-save = Enregistrer
database-saving = Enregistrement…
database-form-new = Nouvelle connexion
database-form-edit = Modifier la connexion
database-url = Coller une URL
database-url-hint = Facultatif. Remplit les champs ci-dessous, avec le mot de passe s'il est dans l'URL.
database-bad-url = Ce n'est pas une URL de base de données. Exemple : postgres://ana@localhost/boutique
database-kind = Type
database-name = Nom
database-path = Fichier
database-browse = Parcourir…
database-host = Serveur
database-port = Port
database-database = Base de données
database-user = Utilisateur
database-optional = facultatif
database-password = Mot de passe
database-password-keychain = Garder dans le trousseau du système
database-password-ask = Ne pas garder
database-password-env = Variable d'environnement
database-password-stored = enregistré ; laissez vide pour le garder
database-password-keychain-hint = Le mot de passe ne va pas dans le fichier de configuration.
database-password-ask-hint = L'IDE le demande une fois à chaque ouverture et ne le garde pas. Ici, il ne sert qu'au test.
database-password-env-hint = Le nom de la variable. L'IDE lit la valeur dans l'environnement où il a été ouvert.
database-tls = Chiffrement (TLS)
database-tls-verify = Activé, en vérifiant le serveur
database-tls-unverified = Activé, sans vérifier le serveur
database-tls-off = Désactivé
database-tls-verify-hint = Ne se connecte que si le certificat est bien celui de ce serveur.
database-tls-unverified-hint = Accepte n'importe quel certificat : quelqu'un sur le réseau peut se faire passer pour le serveur et voir le mot de passe.
database-tls-off-hint = Ce qui passe sur le réseau peut être lu. À utiliser seulement par un tunnel ou sur un réseau de confiance.
database-tls-local-hint = Le serveur est cette machine : rien ne passe par le réseau.
database-ca = Certificat de l'autorité
database-ca-hint = Un fichier .pem, si le serveur utilise sa propre autorité (courant dans le cloud et en entreprise).
database-read-only = Lecture seule
database-read-only-hint = Évite les modifications par erreur. Pour une garantie, utilisez un utilisateur de la base qui ne peut que lire.
database-read-only-file-hint = Le fichier est ouvert sans droit d'écriture.
database-writes = écriture
database-writes-hint = Les requêtes de cette connexion peuvent modifier les données.
database-required = Remplissez ce champ.
database-bad-port = Un nombre de 1 à 65535.
database-name-taken = Une connexion porte déjà ce nom.
database-check-fields = Vérifiez les champs signalés.
database-discard-title = Abandonner ce que vous avez rempli ?
database-discard-detail = Les modifications de cette connexion ne sont pas encore enregistrées.
database-discard = Abandonner
database-keep-editing = Continuer à modifier
database-error-timeout = Le serveur n'a pas répondu à temps. Vérifiez l'adresse, le port et si un VPN est nécessaire.
database-error-no-path = Le fichier de la base de données manque.
database-error-no-user = L'utilisateur manque.
database-error-bad-ca = Le fichier du certificat de l'autorité n'a pas pu être lu, ou n'est pas un .pem.
database-error-certificate = Le certificat du serveur n'a pas été accepté : il concerne une autre adresse, a expiré ou vient d'une autorité que l'IDE ne connaît pas. Si le serveur a sa propre autorité, indiquez son certificat.
database-error-no-tls = Le serveur ne propose pas de chiffrement. Désactivez-le seulement si vous faites confiance au réseau jusqu'à lui.
database-error-other = Cela n'a pas fonctionné ({ $code }).
database-error-keychain = Le trousseau du système n'a pas répondu : { $error }. Déverrouillez-le, ou choisissez une autre façon pour le mot de passe.
database-error-env = La variable { $name } n'existe pas dans l'environnement où l'IDE a été ouvert.
database-error-host = Le processus qui parle à la base de données s'est arrêté : { $error }
database-error-file = Le fichier des connexions n'a pas pu être lu ou écrit : { $error }
cmd-database-run = Base de données : exécuter l'instruction du curseur ou la sélection
cmd-database-cancel = Base de données : annuler la requête
cmd-database-pick = Base de données : choisir la connexion de ce fichier
database-results = Résultats
database-no-results = Exécutez une instruction d'un fichier .sql pour voir le résultat ici.
database-pick = Choisir la connexion
database-no-connection = Aucune connexion
database-no-statement = Placez le curseur sur une instruction SQL, ou sélectionnez-en une.
database-not-sql = Ouvrez un fichier .sql, ou sélectionnez le SQL à exécuter.
database-new-query = Nouvelle requête…
database-refresh = Actualiser l'arborescence
database-disconnect = Se déconnecter
database-connect = Se connecter
database-retry = Réessayer
database-ask-password = Le mot de passe de cette connexion. Gardé jusqu'à la fermeture de l'IDE.
database-loading = Chargement…
database-no-tables = Aucune table.
database-no-match = Aucune table de ce nom.
database-filter-tables = Filtrer les tables
database-more-tables = { $count ->
    [one] { $count } table de plus ; utilisez le filtre.
   *[other] { $count } tables de plus ; utilisez le filtre.
}
database-index = index
database-unique-index = index unique
database-browse-rows = Voir les lignes
database-copy-name = Copier le nom
database-run = Exécuter
database-running = Exécution… { $time }
database-cancelling = Annulation… { $time }
database-cancelled = Annulée.
database-busy = { $name } exécute encore une requête. Attendez ou annulez-la.
database-done = Terminé
database-rows = { $count ->
    [one] { $count } ligne
   *[other] { $count } lignes
}
database-rows-partial = { $count ->
    [one] Première ligne ; il y en a d'autres
   *[other] { $count } premières lignes ; il y en a d'autres
}
database-affected = { $count ->
    [one] { $count } ligne modifiée
   *[other] { $count } lignes modifiées
}
database-more-rows = { $count } lignes de plus
database-too-much = la grille est pleine ; enregistrez dans un fichier pour avoir le reste
database-cut = { $count ->
    [one] { $count } valeur dépassait 64 Ko et a été coupée
   *[other] { $count } valeurs dépassaient 64 Ko et ont été coupées
}
database-save-as = Enregistrer en
database-saving-rows = Enregistrement… { $count } lignes, { $time }
database-saved = { $file } : { $count } lignes enregistrées.
database-saved-partial = { $file } : seulement les { $count } lignes de la grille. Exécutez de nouveau pour enregistrer tout le résultat.
database-save-failed = Impossible d'enregistrer : { $error }
database-danger-where = Modifier toutes les lignes dans { $name } ? L'instruction n'a pas de WHERE.
database-danger-drop = Supprimer ceci dans { $name } ?
database-danger-more = { $count ->
    [one] … et { $count } ligne de plus
   *[other] … et { $count } lignes de plus
}
database-error-closed = Le résultat a été fermé. Exécutez de nouveau pour en voir plus.
database-error-params = L'instruction a des paramètres ($1, ?). Remplacez-les par des valeurs.
database-error-lost = La connexion au serveur a été coupée. Réessayez pour vous reconnecter.
## Agentes (entrega 1c)
database-agents = Agents
database-agents-off = Désactivé
database-agents-ask = Demander
database-agents-read = Lecture autorisée
database-agents-off-hint = Les agents ne connaissent pas cette connexion.
database-agents-ask-hint = Chaque requête attend votre accord. Le résultat va à l'agent et à son fournisseur.
database-agents-read-hint = Les requêtes de lecture s'exécutent sans demander, et le résultat va à l'agent et à son fournisseur. Le plus sûr est un utilisateur de la base en lecture seule.
database-agents-read-writes-hint = Ne vaut qu'avec « lecture seule » activé. Sur cette connexion, chaque requête attend toujours votre accord.
database-form-proposed = Proposée par { $who }. Vérifiez l'adresse avant de saisir le mot de passe.
database-agent-notify = { $who } demande l'accès à la base : { $name }
database-agent-wants-query = { $who } veut interroger { $name }
database-agent-wants-write = { $who } veut ÉCRIRE dans { $name }
database-agent-wants-schema = { $who } veut voir les tables de { $name }
database-agent-wants-add = { $who } propose la connexion { $name }
database-agent-reason = Motif, selon l'agent : { $reason }
database-agent-schema-note = Noms et types seulement, sans données. Valable pour cette connexion jusqu'à la fermeture de l'IDE.
database-agent-query-note = Jusqu'à { $count } lignes vont à l'agent et à son fournisseur.
database-agent-write-note = La modification est immédiate, et l'IDE ne peut pas l'annuler.
database-agent-no-where = Sans WHERE : modifie toutes les lignes.
database-agent-drop = Supprime des données ou des structures de la base.
database-agent-allow = Autoriser
database-agent-refuse = Refuser
database-agent-review = Vérifier…
database-agent-running = { $who } interroge { $name }…
database-agent-log = Requêtes des agents
database-agent-copy-sql = Copier le SQL
database-agent-clear-log = Vider la liste
database-agent-failed = erreur
database-agent-was-refused = refusée
database-ago-now = à l'instant
database-ago-minutes = il y a { $n } min
database-ago-hours = il y a { $n } h
database-ago-days = il y a { $n } j
database-agent-unknown = Aucune connexion "{ $name }" pour les agents. Pour les voir : idetea db list
database-agent-read-only = "{ $name }" est en lecture seule. Seul l'utilisateur peut changer cela.
database-agent-exists = Une connexion nommée "{ $name }" existe déjà.
database-agent-refused = L'utilisateur a refusé.
database-agent-cancelled = L'utilisateur a annulé.
database-agent-saved = Connexion enregistrée.
database-agent-no-table = Aucune table "{ $table }".
database-agent-many-tables = Il y en a plusieurs ; indiquez le schéma : { $tables }
database-agent-too-long = La requête a dépassé { $seconds } s et a été annulée.
database-agent-too-big = demande trop grande
database-agent-invalid = Demande non valide : { $error }
db-bad-arg = idetea db : argument non valide : { $arg }
db-missing = idetea db : il manque { $what }
db-url-password = idetea db : l'URL contient un mot de passe. Retirez-le : l'utilisateur le saisit dans l'IDE.
db-waiting = idetea db : en attente de l'IDE. S'il le demande, l'utilisateur approuve dans le panneau Base de données.
db-no-ide = idetea db : aucun IDE n'a répondu dans { $root }. Il doit être ouvert dans ce projet, avec l'extension de base de données activée.
db-timeout = idetea db : pas de réponse à temps ; la demande a été retirée.
db-lost = idetea db : l'IDE s'est fermé avant de répondre.
db-more = idetea db : seulement les { $count } premières lignes ; il y en a d'autres (--limit, ou filtrez dans le SQL)
db-usage =
    Utilisation : idetea db <commande>. L'IDE doit être ouvert dans le projet, et l'utilisateur approuve chaque requête, sauf s'il a autorisé la connexion.

      list
          les connexions, une par ligne (JSON) : name, kind, read_only et access
      schema <connection> [table]
          les tables, ou les colonnes, clés et index de l'une d'elles
      query <connection> <sql|-> [--limit N] [--format jsonl|csv|tsv] [--max-time 60] [--write]
          exécute une instruction et affiche les lignes (JSONL ; 200 au plus, ou --limit jusqu'à 10000). - lit le SQL sur l'entrée. Sans --write, rien n'est enregistré
      add <name> --kind postgres|mysql|sqlite [--host H] [--port N] [--database D] [--user U]
          --tls verify|unverified|off, --ca file.pem, --password-env VAR; --path file.db; --url URL
          propose une connexion ; l'utilisateur la vérifie, saisit le mot de passe et l'enregistre

    Partout : --reason "pourquoi" (lu par l'utilisateur), --source <qui demande>, --timeout <secondes> (600)
    Codes de sortie : 0 ok, 1 erreur de la base, 2 demande non valide, 3 IDE fermé, 4 pas de réponse, 5 refusée ou annulée par l'utilisateur, 6 l'IDE s'est fermé entre-temps
