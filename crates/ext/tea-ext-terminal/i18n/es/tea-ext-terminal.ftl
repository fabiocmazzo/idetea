## Terminal
terminal-start-error = Terminal: no se pudo iniciar el shell: { $error }
terminal-persist-failed = Terminal: el shell se abrió aquí, sin `[terminal] persist` (pty-host: { $error })
cmd-terminal-focus = Terminal: abrir y enfocar
cmd-terminal-new = Terminal: nueva terminal
cmd-terminal-close = Terminal: cerrar la terminal
cmd-terminal-restart = Terminal: reiniciar el shell
terminal-ended-n = Terminal { $number } cerrada
terminal-link-copied = Dirección copiada (este tipo de enlace no se abre desde la terminal): { $url }
terminal-link-failed = No se pudo abrir { $url }: { $error }
terminal-not-running = El shell no se está ejecutando.
terminal-start = Iniciar terminal

## Tarefas
terminal-task-error = Tarea: no se pudo iniciar: { $error }
terminal-tab-n = Terminal { $number }
terminal-close = Cerrar la terminal
terminal-tab-task = Tarea: { $name }
terminal-close-task = Cerrar tarea

## Terminais pedidos por agentes
terminal-tab-agent = Agente: { $title }
terminal-tab-request = { $count ->
    [one] Pedido de terminal
   *[other] { $count } pedidos de terminal
}
agent-request-notify = Un agente pide una terminal: { $title }. Míralo en el panel de la terminal.
agent-request-auto = Pedido de terminal "{ $title }" ejecutándose sin confirmar: está en el [agents] allow de tu config ("{ $entry }").
agent-request-someone = Un agente
agent-request-title = { $who } pide una terminal: { $title }
agent-request-command = Comando (ejecuta exactamente esto):
agent-request-cwd = En la carpeta: { $cwd }
agent-request-worktree = Se ejecuta en su propio worktree: rama { $branch }, en { $path } (creada desde HEAD si la rama no existe)
agent-worktree-kept = El worktree { $path } se quedó: { $error }
agent-request-warning = Se ejecuta con tus permisos, como si lo escribieras tú. Permite solo lo que reconoces.
agent-request-allow = Permitir y ejecutar
agent-request-refuse = Rechazar
agent-request-batch = { $count } pedidos de terminal esperan. Revise cada comando: "Permitir todos" ejecuta exactamente los de esta pantalla, cada uno en su pestaña.
agent-request-allow-all = Permitir todos ({ $count })
agent-request-refuse-all = Rechazar todos
agent-done = Terminó con código { $code }. Enter cierra la pestaña.
run-bad-arg = idetea run: "{ $arg }" no vale.
run-usage = Uso: idetea run [--title T] [--name nombre] [--cwd carpeta] [--worktree rama] [--keep] [--no-wait] [--timeout segundos] -- <comando>; idetea run --wait <nombre>...; idetea run --stop <nombre>
run-busy = idetea run: ya hay un pedido "{ $name }" (o su estado); elige otro --name o espera con idetea run --wait { $name }
run-asked = idetea run: pedido "{ $name }" en el panel de la terminal; esperando que el usuario lo permita y que el comando termine
run-exited = idetea run: "{ $name }" terminó con código { $code }
run-refused = idetea run: el usuario rechazó "{ $name }"
run-invalid = idetea run: el pedido "{ $name }" no es válido: { $error }
run-ended = idetea run: "{ $name }" terminó sin código ({ $state })
run-branch = idetea run: el trabajo quedó en la rama { $branch }
run-timeout = idetea run: se acabó el tiempo y "{ $name }" sigue en la terminal (idetea run --wait { $name } vuelve a esperar; --stop lo termina)

## Estado de las pestañas (RFC 0024)
terminal-state-running = En ejecución
terminal-state-unseen = Salida nueva desde la última vez que lo viste
terminal-state-attention = Pidió tu atención
terminal-state-exited = Terminó con el código { $code }
terminal-state-bell = Sonó la campana
terminal-state-turn-done = Terminó su turno y te espera
cmd-terminal-next = Terminal: pestaña siguiente
cmd-terminal-prev = Terminal: pestaña anterior
cmd-terminal-goto = Terminal: ir a…
cmd-terminal-next-attention = Terminal: siguiente pestaña que te espera
cmd-terminal-rename = Terminal: renombrar la pestaña
terminal-no-attention = Ninguna pestaña de terminal pide atención.
terminal-goto-placeholder = Ir a la pestaña de terminal…
terminal-rename-placeholder = Nombre de la pestaña
terminal-rename-reset = Volver al nombre predeterminado
terminal-rename-to = Renombrar a
terminal-close-running-title = ¿Cerrar la pestaña?
terminal-close-running = { $name } sigue en ejecución. Cerrar la pestaña detiene el proceso.
terminal-close-running-yes = Cerrar y detener
terminal-close-running-no = Cancelar
cmd-terminal-find = Terminal: buscar
terminal-find-placeholder = Buscar en la terminal (Enter: más antigua)
terminal-find-older = Más antigua (arriba)
terminal-find-newer = Más nueva (abajo)
terminal-find-none = Sin resultados
terminal-find-close = Cerrar la búsqueda
cmd-terminal-split = Terminal: dividir (o unir)
cmd-terminal-to-editor = Terminal: mover al editor
cmd-terminal-to-panel = Terminal: mover al panel
cmd-terminal-runs = Terminal: ejecuciones (lo que están ejecutando los terminales)
cmd-terminal-resume = Terminal: retomar los agentes de la sesión anterior
cmd-terminal-orphans = Terminal: terminales de la sesión anterior que siguen corriendo
terminal-resume-nothing = Ningún agente de la sesión anterior en espera.
terminal-resume-title = ¿Retomar los agentes?
terminal-resume-message = { $count ->
    [one] Un agente estaba abierto cuando se cerró el IDE: { $names }.
   *[other] { $count } agentes estaban abiertos cuando se cerró el IDE: { $names }.
}
terminal-resume-all = Retomar todos
terminal-resume-pick = Elegir…
terminal-resume-none = No
terminal-resume-pick-placeholder = Agente para retomar…
terminal-resume-same = misma conversación
terminal-resume-new = conversación nueva
terminal-resume-failed = No se pudo retomar la conversación de { $title } (código { $code }). Abre una nueva con "Agentes: iniciar…" (Ctrl+Shift+A).
terminal-orphans-title = Terminales de la sesión anterior
terminal-orphans-message = { $count ->
    [one] 1 terminal de una sesión anterior sigue corriendo: { $names }.
   *[other] { $count } terminales de una sesión anterior siguen corriendo: { $names }.
}
terminal-orphans-attach = Reconectar
terminal-orphans-kill = Terminar
terminal-orphans-leave = Dejar corriendo
terminal-orphans-unnamed = terminal { $id }
terminal-orphans-nothing = Ningún terminal de la sesión anterior sigue corriendo sin pestaña.
terminal-other-host = { $count ->
    [one] 1 terminal de este proyecto corre en un host de otra versión del IDE (idetea { $ide }, pid { $pid }).
   *[other] { $count } terminales de este proyecto corren en un host de otra versión del IDE (idetea { $ide }, pid { $pid }).
} Esta versión no los reconecta; siguen hasta terminar. `idetea status` los lista.
terminal-previous-session = — sesión anterior, { $when } —
agent-request-ignored = Campos que esta versión no conoce (ignorados): { $fields }
agent-intro-sent = Mensaje inicial enviado al agente (su primera vez en este proyecto). Cambie el texto en [agents] first_message.
agent-intro-pasted = Mensaje inicial pegado en el agente, sin Enter (su primera vez en este proyecto): revíselo y envíelo. Cambie el texto en [agents] first_message.
terminal-menu-to-panel = Mover al panel
terminal-menu-rename = Renombrar
terminal-to-editor-tip = Mover a una pestaña del editor
terminal-nothing-to-move = No hay terminal en el panel para mover.
terminal-not-in-editor = La pestaña con el foco en el editor no es un terminal.

# Painel de execuções (RFC 0031)
runs-title = Ejecuciones
runs-count = { $count ->
    [one] 1 en ejecución
   *[other] { $count } en ejecución
}
runs-bar-tip = Lo que están ejecutando los terminales
runs-loading = Leyendo los procesos…
runs-empty = Ningún terminal está ejecutando nada además del shell o del agente.
runs-closed = De terminales cerrados
runs-outside = Fuera del árbol (salieron del terminal, pero vienen de él)
runs-col-cmd = Comando
runs-col-time = Tiempo
runs-col-cpu = CPU
runs-col-mem = Memoria
runs-go = Ir al terminal
runs-stop = Detener
runs-stop-all = Detener todo lo que ejecuta este terminal
runs-stop-all-title = ¿Detener todo en { $name }?
runs-stop-all-text = { $count ->
    [one] 1 ejecución recibe SIGTERM, junto con sus procesos hijos. El shell o el agente sigue.
   *[other] { $count } ejecuciones reciben SIGTERM, junto con sus procesos hijos. El shell o el agente sigue.
}
runs-stop-outside-title = ¿Detener un proceso fuera del árbol?
runs-stop-outside-text = { $cmd } salió del árbol del terminal (por ejemplo con nohup o setsid). Él y sus procesos hijos reciben SIGTERM.
runs-stop-confirm = Detener
runs-stop-cancel = Cancelar
runs-stopping = deteniendo…
runs-force = Forzar
runs-copy = Copiar el comando
runs-open-port = Abrir en el navegador
runs-open-failed = No se pudo abrir el navegador: { $error }
