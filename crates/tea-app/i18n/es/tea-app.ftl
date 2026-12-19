## Configuración → Apariencia

settings-theme = Tema
settings-theme-detail = Colores del IDE, del editor y de la terminal.
settings-font-size = Tamaño de fuente
settings-font-size-detail = Editor y terminal.
settings-code-font = Fuente del código
settings-code-font-detail = Editor, números de línea y terminal. JetBrains Mono viene con el IDE; la lista tiene las fuentes monoespaciadas instaladas.
settings-font-weight = Grosor de la fuente
settings-font-weight-detail = Un grosor que la fuente no tiene usa el más cercano.
settings-line-height = Altura de línea
settings-line-height-detail = En múltiplos del tamaño de fuente. La terminal la sigue en la misma proporción.
settings-file-icons = Íconos de archivo
settings-file-icons-detail = Un ícono por lenguaje o tipo de archivo (el conjunto Seti, de VS Code). Apagado: el mismo ícono para todos.
settings-activity-bar = Barra de iconos
settings-activity-bar-detail = Franja en el borde izquierdo para mostrar/ocultar paneles con un clic.
settings-splash = Splash al abrir
settings-splash-detail = Pantalla de inicio (mínimo 2 s). --no-splash la desactiva en una ejecución.
settings-language = Idioma
settings-language-detail = Textos de la interfaz. Automático sigue el idioma del sistema. Tiene efecto al reiniciar la IDE.
settings-language-auto = Automático ({ $language })
settings-language-restart = Se aplica al reiniciar el IDE (ahora: { $language }).

## Comandos do núcleo (título na paleta e na ajuda)
cmd-palette-open = Paleta de comandos
cmd-help-open = Ayuda: atajos y guía
cmd-settings-open = Configuración
cmd-file-new = Archivo: nuevo
cmd-file-save = Archivo: guardar
cmd-file-open = Archivo: abrir…
cmd-file-quick-open = Archivo: abrir por nombre…
cmd-debug-continue = Depuración: iniciar / continuar
cmd-debug-stop = Depuración: detener
cmd-debug-pause = Depuración: pausar
cmd-debug-next = Depuración: siguiente línea
cmd-debug-step-in = Depuración: entrar en la función
cmd-debug-step-out = Depuración: salir de la función
cmd-debug-toggle-breakpoint = Depuración: activar/desactivar breakpoint en la línea
cmd-debug-choose-program = Depuración: elegir el programa…
cmd-file-open-folder = Archivo: abrir carpeta en una ventana nueva…
cmd-file-save-as = Archivo: guardar como…
cmd-file-save-as-path = Archivo: guardar como (escribir la ruta)…
cmd-file-close = Archivo: cerrar pestaña
cmd-tab-next = Pestañas: siguiente
cmd-tab-prev = Pestañas: anterior
cmd-tab-reopen = Pestañas: reabrir la última cerrada
cmd-editor-find = Editor: buscar
cmd-editor-replace = Editor: buscar y reemplazar
cmd-editor-goto-line = Editor: ir a la línea
cmd-editor-undo = Editor: deshacer
cmd-editor-redo = Editor: rehacer
cmd-editor-select-all = Editor: seleccionar todo
cmd-editor-fold-all = Editor: plegar todos los bloques
cmd-editor-unfold-all = Editor: desplegar todos los bloques
cmd-editor-toggle-fold = Editor: plegar o desplegar el bloque del cursor
cmd-editor-toggle-vim = Editor: activar/desactivar modo vim
cmd-editor-zoom-in = Editor: aumentar zoom
cmd-editor-zoom-out = Editor: reducir zoom
cmd-editor-zoom-reset = Editor: restablecer zoom
cmd-lsp-definition = LSP: ir a la definición
cmd-lsp-references = LSP: buscar dónde se usa
cmd-lsp-implementation = LSP: ir a la implementación
cmd-lsp-type-definition = LSP: ir al tipo
cmd-lsp-incoming-calls = LSP: quién llama a esta función
cmd-lsp-outgoing-calls = LSP: qué llama esta función
cmd-nav-file-symbol = Ir a símbolo en el archivo…
cmd-nav-project-symbol = Ir a símbolo en el proyecto…
cmd-nav-back = Navegación: atrás
cmd-nav-forward = Navegación: adelante
cmd-lsp-hover = LSP: mostrar documentación en el cursor
cmd-lsp-format = LSP: formatear archivo
cmd-lsp-restart = LSP: reiniciar servidores
cmd-theme-toggle = Tema: alternar claro/oscuro
cmd-config-open = Config: abrir config global
cmd-config-open-project = Config: abrir config del proyecto
cmd-config-reload = Config: recargar
cmd-view-toggle-left = Diseño: mostrar/ocultar lateral izquierda
cmd-view-toggle-right = Diseño: mostrar/ocultar lateral derecha
cmd-view-toggle-bottom = Diseño: mostrar/ocultar panel inferior
cmd-app-restart = Reiniciar el IDE
cmd-app-quit = Salir
cmd-mascot-toggle = Mascota: mostrar/plegar en la esquina

## Avisos, diálogos e menus
file-new-created-on-save = Archivo nuevo: { $path } (se crea al guardar)
file-open-error = Error al abrir { $path }: { $error }
file-changed-on-disk-kept = "{ $name }" cambió en el disco, pero la pestaña tiene cambios: se mantuvo
file-reload-error = Error al recargar { $path }: { $error }
file-changed-on-disk-overwrite = "{ $name }" cambió en el disco, pero la pestaña tiene cambios: guardar lo sobrescribe
debug-still-building = Depuración: todavía compilando…
debug-already-running = Depuración: el programa ya se está ejecutando
debug-building = Depuración: compilando ({ $command })…
unknown-error = error desconocido
debug-build-failed = Depuración: la compilación falló: { $error }
debug-choose-title = ¿Qué programa depurar?
debug-choose-message = El proyecto generó más de un ejecutable.
cancel = Cancelar
debug-running = Depuración: ejecutando { $program }
debug-error = Depuración: { $error }
debug-cancelled = Depuración: cancelada (la compilación termina sola)
debug-stopped = Depuración: detenida
debug-no-source = Depuración: { $name } no tiene código fuente
debug-paused-no-source = Depuración: pausada en { $name } ({ $reason }), sin código fuente
debug-paused-at = Depuración: pausada en { $path }:{ $line } ({ $reason })
debug-exited = Depuración: el programa terminó
debug-exited-code = Depuración: el programa terminó (código { $code })
debug-command-failed = Depuración: { $command } falló: { $message }
debug-gdb-exited = Depuración: gdb terminó ({ $reason })
debug-no-session = Depuración: ninguna sesión en ejecución (F5 inicia)
debug-already-paused = Depuración: el programa ya está pausado
debug-pause-first = Depuración: el programa se está ejecutando (páuselo antes)
nav-nothing-forward = Nada para avanzar
nav-nothing-back = Nada para volver
lsp-no-references = No se encontraron referencias
lsp-no-definition = Definición no encontrada
lsp-no-implementations = No se encontraron implementaciones
lsp-no-type = Tipo no encontrado
lsp-not-used-elsewhere = "{ $symbol }" no se usa en otro lugar
outline-save-first = Guarde el archivo para ver la estructura
outline-reading = Leyendo la estructura…
symbols-type-a-name = Escriba el nombre de una función, tipo, método…
searching = Buscando…
symbols-none-found = No se encontraron símbolos (si el proyecto todavía se está cargando, intente de nuevo)
symbols-none-in-file = Ningún símbolo en este archivo
lsp-save-first = guarde el archivo para usar el servidor de lenguaje
lsp-finding-references = Buscando dónde se usa…
lsp-finding-implementations = Buscando implementaciones…
calls-not-in-function = El cursor no está en una función (o el servidor no conoce sus llamadas)
lsp-formatted = Archivo formateado
lsp-level-error = error:{" "}
lsp-level-warning = aviso:{" "}
lsp-server-stopped = { $server } se detuvo — { $reason }. Use "LSP: reiniciar servidores".
lsp-server-crashed = { $server } se cayó — { $reason }. Vuelve solo cuando dejes de escribir.
lsp-server-crashed-too-often = { $server } se cayó { $count } veces en { $minutes } minutos — { $reason }. Use "LSP: reiniciar servidores".
lsp-no-formatting = Formateo no disponible para este archivo
lsp-restarted = Servidores de lenguaje reiniciados
save-changes-title = ¿Guardar los cambios?
save-changes-message = "{ $name }" tiene cambios sin guardar.
save = Guardar
discard = Descartar
picker-already-open = Ya hay una ventana de archivos abierta
save-tab-closed = La pestaña se cerró antes de guardar
folder-opening = Abriendo { $path } en una ventana nueva
folder-open-error = No se pudo abrir la carpeta: { $error }
saved = Guardado: { $path }
save-error = Error al guardar: { $error }
file-deleted-kept = Archivo borrado en el disco; se mantuvo la pestaña con cambios
and-more = … y { $count } más
quit-unsaved-title = ¿Salir con cambios sin guardar?
quit-save-all = Guardar todo y salir
quit-without-saving = Salir sin guardar
save-needs-name = "{ $name }" no tiene nombre: use "Guardar como"
save-file-error = Error al guardar { $path }: { $error }
close-tabs-title = 
    { $count ->
        [one] ¿Cerrar 1 pestaña?
       *[other] ¿Cerrar { $count } pestañas?
    }
close-tabs-unsaved = Con cambios sin guardar:
save-and-close = Guardar y cerrar
discard-changes = Descartar cambios
tab-close = Cerrar
tab-close-others = Cerrar las demás
tab-close-right = Cerrar a la derecha
tab-close-saved = Cerrar las guardadas
tab-close-all = Cerrar todas
copy-path = Copiar ruta
copy-relative-path = Copiar ruta relativa
reveal-in-tree = Mostrar en el árbol
open-in-file-manager = Abrir en el gestor de archivos
copied = Copiado: { $text }
file-manager-error = No se pudo abrir el gestor de archivos: { $error }
save-then-close = Elija dónde guardar; después cierre la pestaña de nuevo
config-reloaded-problems = Config recargada con problemas: { $problems }
config-reloaded = Config recargada (activar/desactivar extensiones solo se aplica al reiniciar)
config-no-home = No se pudo encontrar la carpeta de config (HOME no está definido)
create-error = Error al crear { $path }: { $error }
config-error = Config: { $error }
write-error = Error al escribir { $path }: { $error }
unknown-command = Comando desconocido: { $id }
keys-record-hint = Use Ctrl, Alt o una tecla especial (F1–F12, PageUp…). Esc cancela.
keys-already-bound = { $key } ya era de "{ $command }"
keys-rebound = { $key } era de "{ $old }"; ahora es de "{ $command }"
keys-bound = { $key } → "{ $command }"
theme-unknown = tema desconocido "{ $name }", usando "dark"
default = predeterminado

## Configurações
settings-title = Configuración
settings-tab-appearance = Apariencia
settings-tab-extensions = Extensiones
settings-tab-shortcuts = Atajos
close-esc = Cerrar (Esc)
settings-no-home = (HOME no está definido)
settings-write-to = Guardar en
settings-target-global = Global
settings-target-project = Proyecto
settings-open-file = Abrir archivo
keys-filter = Filtrar por nombre, comando o tecla…
keys-press = Pulse las teclas… (Esc cancela)
keys-add = Añadir atajo
keys-help = Haga clic en una tecla para quitarla. + graba una tecla nueva (también vale para atajos ya usados: cambian de dueño).
settings-lsp = Servidores de lenguaje
settings-lsp-detail = Activa o desactiva todo el LSP.
settings-servers = Servidores
settings-server-found = encontrado en el PATH
settings-server-not-found = no encontrado en el PATH
settings-lsp-note = Los cambios valen para los servidores iniciados a partir de ahora.
settings-restart-servers = Reiniciar servidores
theme-dark = Oscuro (predeterminado)
theme-light = Claro
slot-left = Izquierda
slot-right = Derecha
slot-bottom = Abajo
slot-status = Barra de estado
settings-on-restart = se aplica al reiniciar el IDE
default-capitalized = Predeterminado
settings-extensions-note = Activar o desactivar una extensión se aplica al reiniciar. Cambiar el lado de un panel se aplica al momento.
ext-filetree = Árbol de archivos
ext-statusbar = Barra de estado
ext-search = Búsqueda en el proyecto
ext-problems = Errores y avisos
ext-terminal = Terminal integrada
ext-git = Cambios, stage, commit y diff
ext-debug = Botones, pila, variables y salida de la depuración
ext-references = Dónde se usa un nombre (Shift+F12)
ext-outline = Funciones y métodos del archivo, con visibilidad (Alt+7)
ext-preview = Vista previa de Markdown y SVG junto al editor (Ctrl+Shift+V)
ext-calls = Quién llama a una función, y a quién llama ella (Alt+Shift+H)
ext-interfaces = Interfaces que un agente escribe en .idetea/ui/ (experimental)
ext-database = Base de datos: conexiones con PostgreSQL, MySQL, MariaDB y SQLite.

## Paleta, diálogos, LSP, debug e o resto do app
palette-commands = Escriba un comando…
palette-save-as = Ruta del archivo (relativa a la raíz del proyecto)
palette-files = Nombre del archivo (archivo:línea va a la línea, > para comandos)
palette-file-symbols = Función, tipo, método… de este archivo
palette-project-symbols = Función, tipo, método… del proyecto
palette-no-commands = No se encontraron comandos
palette-save-hint = Enter guarda · Esc cancela
palette-reading-files = Leyendo los archivos del proyecto…
palette-no-files = No se encontraron archivos
palette-no-symbols = Ningún símbolo
palette-no-matching-symbols = Ningún símbolo coincide con la búsqueda
dialog-hint = Enter confirma · Esc cancela
lsp-command-not-found = { $server }: comando "{ $command }" no encontrado en el PATH (instálelo o ajuste [lsp.servers.{ $server }] en la config)
lsp-start-error = { $server }: no se pudo iniciar: { $error }
lsp-disabled = LSP desactivado en la config ([lsp] enabled = false)
lsp-no-server-for = ningún servidor de lenguaje configurado para archivos .{ $ext }
lsp-not-running = { $server } no se está ejecutando: { $reason }
lsp-not-ready = { $server } todavía no está listo
lsp-hint-rustup-install = { $reason }. Instálelo con: rustup component add rust-analyzer
lsp-hint-rustup = { $reason }. Con rustup: rustup component add rust-analyzer
lsp-hint-ziex = { $reason }. Instala el CLI de Ziex (https://ziex.dev/learn) o abre la carpeta del proyecto, cuyo build.zig.zon depende de ziex: así el IDE compila el servidor con zig
lsp-hint-moonbit = { $reason }. Instala el toolchain de MoonBit (https://www.moonbitlang.com/download), que ya incluye `moon lsp`; el IDE también busca en ~/.moon/bin (o $MOON_HOME/bin)
lsp-hint-hare = { $reason }. hare-lsp no viene con Hare: compílalo desde https://git.sr.ht/~whynothugo/hare-lsp y ponlo en el PATH (por ejemplo, ~/.local/bin)
config-syntax-error = sintaxis { $file }: { $error }
visibility-file-only = solo en este archivo
picker-save-as = Guardar como
picker-open-files = Abrir archivos
picker-open-folder = Abrir carpeta
picker-debug-program = Programa a depurar
splash-ready = listo
splash-loading = cargando…
watch-too-many = carpeta demasiado grande: solo se observan las primeras { $count } carpetas
watch-partial = no se pudieron observar todas las carpetas ({ $error })
watch-problem = Cambios en el disco: { $message }. Use "Actualizar" en el árbol cuando lo necesite.
watch-failed = Cambios en el disco: no se pudo observar ({ $error })
debug-no-gdb = gdb no encontrado en el PATH (la depuración usa gdb 14 o más reciente)
debug-program-not-found = programa no encontrado: { $path }
debug-gdb-start-error = no se pudo iniciar gdb: { $error }
debug-reason-breakpoint = breakpoint
debug-reason-step = paso
debug-reason-pause = pausado
debug-reason-exception = excepción
debug-reason-entry = inicio
debug-reason-goto = salto
build-run-error = no se pudo ejecutar "{ $command }": { $error }
build-no-message = falló sin mensaje

## Ajuda e linha de comando
help-key-find = Buscar en el archivo
help-key-replace = Buscar y reemplazar
help-key-goto-line = Ir a la línea
help-key-undo = Deshacer / rehacer
help-key-next-match = Seleccionar la siguiente coincidencia (multicursor)
help-key-add-cursor = Añadir un cursor en la línea de arriba / de abajo
help-key-column-drag = Shift+Alt+arrastrar / botón central
help-key-column-select = Selección en columna (un cursor por línea)
help-key-column-keys = Ctrl+Shift+Alt+flechas
help-key-column-extend = Ampliar la selección en columna
help-key-quick-fix = Acciones rápidas del LSP (si las hay)
help-key-ctrl-click = Ctrl+Clic
help-key-definition = Ir a la definición (LSP)
help-key-tab = Insertar tabulación
help-title = Ayuda
help-tab-shortcuts = Atajos
help-tab-guide = Guía
help-tab-about = Acerca de
help-close = Cerrar (Esc)
help-filter = Filtrar por nombre, comando o tecla…
help-group-general = General
help-editor-keys = Editor (fijos)
help-in-palette = (paleta)
about-no-home = (HOME no definido)
about-version = Versión
about-license = Licencia
about-license-value = { $license } (libre y gratuita, siempre)
about-project = Proyecto
about-global-config = Config global
about-project-config = Config del proyecto
about-built-with = Hecha en Rust con iced, iced-code-editor, alacritty_terminal (vía iced_term) y syntect.
about-icons = Iconos: Codicons © Microsoft, licencia CC BY 4.0.
cli-usage = 
    Uso: idetea [opciones] [ruta...]
    
      ruta           archivo a abrir (puede no existir: se crea al guardar)
                     o carpeta a usar como raíz del proyecto
      --no-splash    no muestra la pantalla de inicio (también: IDETEA_NO_SPLASH=1)
      --menu         abierta desde el menú: sin carpeta, abre el proyecto del archivo o el último proyecto
      -f, --foreground  queda atada a la terminal (si no, abierta desde una terminal, el IDE
                     se suelta y el log va a ~/.local/state/idetea/idetea.log)
      --install-desktop    añade el IDE al menú de aplicaciones (con el icono)
      --uninstall-desktop  lo quita del menú de aplicaciones
      ui check <archivo.json>…  revisa documentos del panel Interfaces (como los lee el panel)
      new <carpeta> [--modelo id]  crea un proyecto nuevo: carpeta, git, skills del modelo e instrucciones
      skills [list|add|update|remove]  instala skills de agentes en el proyecto (idetea skills --help)
      ui fix [--apply]  muestra (y, con --apply, arregla) lo que quedó atrás en .idetea/ui/
      ask …          pregunta en el panel Interfaces y espera la respuesta (idetea ask solo: el uso)
      run … -- <comando>  pide una terminal al IDE y espera el final (idetea run solo: el uso)
      agent [nombre] [--worktree <branch>]  abre un agente en una pestaña de terminal del IDE (--list: los que hay)
      status [--json]  lo que muestra el IDE abierto en este proyecto (pestañas, cambios, cursor)
      open <archivo[:línea[:columna]]>  el IDE abierto muestra el archivo, con el cursor en su lugar
      history [--json]  lo que respondiste en el panel Interfaces (--name, --since, --last N, --all)
      db <list|schema|query|add>  un agente consulta las bases configuradas en el IDE, con tu aprobación (idetea db solo: el uso)
      mascot <estado> [--text "…"]  actualiza la mascota del IDE (idle, working, thinking, attention, celebrating, error, sleeping, clear, status); setup-hooks instala hooks de Claude Code
      -h, --help     muestra esta ayuda
      -V, --version  muestra la versión
cli-unknown-option = opción desconocida ignorada: { $option }
cli-extra-root = solo una carpeta raíz a la vez, se ignora { $path }

## Ajuda → Guia (`{ $comando-com-hifens }` vira o atalho do comando)
guide-start = Primeros pasos
guide-start-1 = Abra el IDE con `idetea` en una carpeta (se vuelve la raíz del árbol) o con `idetea archivo...` (los archivos se abren en pestañas; la raíz sigue siendo la carpeta actual).
guide-start-2 = Todos los comandos están en la paleta: { $palette-open }. Escriba parte del nombre; el atajo aparece al lado.
guide-start-3 = Esta ayuda se abre con { $help-open }.
guide-start-4 = La barra de iconos del borde izquierdo muestra y oculta los paneles con un clic (el abierto queda resaltado). Arrastre el borde entre un panel y el editor para cambiar el tamaño; doble clic vuelve al predeterminado.
guide-files = Archivos y pestañas
guide-files-1 = Abrir por nombre: { $file-quick_open } (escriba partes del nombre; `main.rs:42` va a la línea; `>` cambia a los comandos).
guide-files-2 = Ir a un símbolo (función, tipo, método…): { $nav-file_symbol } en el archivo, { $nav-project_symbol } en todo el proyecto. Necesita el servidor de lenguaje.
guide-files-3 = Nuevo: { $file-new } · Abrir: { $file-open } · Guardar: { $file-save } · Guardar como: { $file-save_as } · Cerrar pestaña: { $file-close }.
guide-files-4 = Abrir y Guardar como usan el diálogo de archivos del sistema. Para escribir la ruta: { $file-save_as_path }. Abrir otra carpeta ({ $file-open_folder }) abre una nueva ventana del IDE.
guide-files-5 = Vista previa de Markdown y SVG: { $preview-toggle } (o el botón al final de la barra de pestañas) abre un panel al lado que sigue al archivo activo y se actualiza mientras escribe. Los enlaces web se abren en el navegador; los enlaces a archivos se abren en una pestaña.
guide-files-6 = Las imágenes (png, jpg, gif, webp...) se abren en su propia pestaña: la rueda del ratón acerca y arrastrar mueve.
guide-files-7 = Los PDF también se abren en una pestaña: desplácese por las páginas; − y + cambian el zoom y "Ajustar" sigue el ancho.
guide-files-8 = Cambiar de pestaña: { $tab-next } y { $tab-prev } (Ctrl+Tab inserta una tabulación en el editor).
guide-files-9 = Cerrar una pestaña o salir con cambios pregunta antes: Guardar, Descartar o Cancelar.
guide-files-10 = Archivo cambiado desde fuera (terminal, otro editor): la pestaña se recarga sola si no tiene cambios; si los tiene, queda como está y aparece un aviso.
guide-files-11 = Clic derecho en una pestaña: cerrar las otras, las de la derecha, las guardadas o todas, copiar ruta, mostrar en el árbol y abrir en el gestor de archivos. El clic central cierra la pestaña.
guide-tree = Árbol de archivos
guide-tree-1 = Mostrar/ocultar: { $filetree-toggle } · Mostrar el archivo actual: { $filetree-reveal }.
guide-tree-2 = Clic derecho en un elemento: nuevo archivo, nueva carpeta, renombrar, eliminar, copiar ruta y abrir en el gestor de archivos. Eliminar lo envía a la papelera del sistema. Buscar en esta carpeta, o en este archivo, abre la búsqueda del proyecto limitada a esa ruta.
guide-tree-3 = Colores de git: amarillo = modificado, verde = nuevo, rojo = conflicto, atenuado = ignorado. Una carpeta con cambios dentro muestra un punto.
guide-bottom = Panel inferior
guide-bottom-1 = Búsqueda en el proyecto ({ $search-focus }), Problemas ({ $problems-focus }), Terminal ({ $terminal-focus }) y Git ({ $git-focus }) son pestañas del panel inferior. { $view-toggle_bottom } muestra/oculta el panel.
guide-bottom-2 = Siguiente problema: { $problems-next }.
guide-terminal = Terminal
guide-terminal-1 = Con el foco en la terminal, Ctrl+letra, las teclas F y las flechas van al shell (Ctrl+C, Ctrl+W...). Los atajos del IDE con Ctrl+Shift siguen funcionando, así que la paleta siempre se abre.
guide-terminal-2 = Copiar y pegar en la terminal: Ctrl+Shift+C y Ctrl+Shift+V. Escribir `exit` cierra el panel.
guide-debug = Depuración
guide-debug-1 = Breakpoint: clic en el número de línea o { $debug-toggle_breakpoint }. Iniciar/continuar: { $debug-continue }. En proyectos Rust compila con cargo build y encuentra el ejecutable solo; en los demás, use [debug] en la config (program, args, cwd, build) o elija el ejecutable. Cambiar el programa: { $debug-choose_program }.
guide-debug-2 = Detenido: { $debug-next } siguiente línea, { $debug-step_in } entra en la función, { $debug-step_out } sale, { $debug-pause } pausa, { $debug-stop } detiene. La flecha amarilla muestra dónde está el programa. Usa gdb 14+.
guide-debug-3 = Panel de depuración ({ $debug-focus }): botones, pila de llamadas (clic va al marco y muestra sus variables), variables (clic abre structs y vectores) y la salida del programa y de la compilación.
guide-git = Git
guide-git-1 = La rama aparece en la barra de estado. El panel Git ({ $git-focus }) muestra lo que cambió: + y − agregan y quitan del stage, clic en un archivo muestra el diff, Enter en el mensaje hace el commit.
guide-git-2 = Clic derecho en un archivo de Git: abrir, ver diff, stage, descartar cambios (pide confirmación) y copiar ruta.
guide-git-3 = Fetch ({ $git-fetch }), pull ({ $git-pull }) y push ({ $git-push }) están en los botones de arriba del panel. La contraseña no se pide aquí: use el agente ssh (ssh-add) o un credential helper. Una rama nueva pregunta antes de publicarse en el remoto.
guide-git-4 = El panel se actualiza al guardar y cuando el repositorio cambia (commit o checkout hechos en la terminal).
guide-lsp = Lenguajes (LSP)
guide-lsp-1 = Los servidores de lenguaje se inician solos al abrir un archivo: rust-analyzer, clangd, pyright, typescript-language-server, gopls y lua-language-server (deben estar instalados).
guide-lsp-2 = Ir a la definición: { $lsp-definition } o Ctrl+Clic · Documentación: { $lsp-hover } o el ratón quieto sobre el código · Formatear: { $lsp-format }.
guide-lsp-3 = Dónde se usa: { $lsp-references }, o Ctrl+Clic en la propia declaración. La lista aparece en el panel Referencias; el clic lleva al uso.
guide-lsp-4 = Implementaciones: { $lsp-implementation } (en un trait o interfaz, o en uno de sus métodos). Tipo de lo que está en el cursor: "LSP: ir al tipo" en la paleta. Con más de un resultado (incluso en la definición), la lista va al panel Referencias; con uno solo, salta directo.
guide-lsp-5 = Quién llama a una función: { $lsp-incoming_calls } con el cursor en ella. El panel Llamadas muestra el árbol (abra un nivel para ver quién llama a quien la llama); "Qué llama" cambia a las llamadas que ella hace. El clic lleva a la llamada.
guide-lsp-6 = Atrás y adelante después de un salto (definición, referencia, abrir por nombre, clics en los paneles): { $nav-back } y { $nav-forward }, o los botones laterales del ratón.
guide-lsp-7 = Estructura del archivo ({ $outline-toggle }): funciones, structs, métodos y campos en árbol. El candado abierto es público, el cerrado es privado y la llave es visible solo en parte (pub(crate), protected, paquete). El símbolo donde está el cursor queda resaltado; el clic lleva a él.
guide-lsp-8 = Si un servidor falla, la barra de estado muestra el motivo; "LSP: reiniciar servidores" lo intenta de nuevo.
guide-config = Configuración
guide-config-1 = La pantalla de configuración ({ $settings-open }) cambia tema, fuente, extensiones, atajos y LSP, y guarda en la config global o en la del proyecto. Los cambios se aplican al momento.
guide-config-2 = Hay una config global y una por proyecto (`.idetea/config.toml`); la del proyecto gana. Para editar el archivo directamente: "Config: abrir config global" o "Config: abrir config del proyecto". Al guardar, todo se recarga.
guide-config-3 = Los atajos están en [keys]: "ctrl+alt+t" = "terminal.focus". Un texto vacío desactiva un atajo predeterminado. Los ids de los comandos aparecen en la pestaña Atajos.
guide-config-4 = Idioma: Configuración → Apariencia → Idioma (Automático sigue el sistema). Se aplica al reiniciar el IDE.

## Sessão
settings-restore-session = Reabrir como estaba
settings-restore-session-detail = Al abrir un proyecto, vuelven las pestañas, el cursor y los paneles. idetea archivo... abre solo el archivo.
settings-mascot = Mascota
settings-mascot-enabled = Mostrar la mascota
settings-mascot-enabled-detail = La taza en la esquina. Apagado oculta la tarjeta y el botón de la barra de estado.
settings-mascot-chatty = Cuánto habla
settings-mascot-chatty-detail = Quiet se queda con conflictos y errores. Normal añade guardados y saludos. Chatty también comenta avisos y errores que llegaron a cero.
settings-mascot-quiet = Quieto
settings-mascot-normal = Normal
settings-mascot-chatty-level = Parlanchín
settings-mascot-tips = Pistas de atajo
settings-mascot-tips-detail = Atajos que existen de verdad, de vez en cuando. Quiet lo ignora.

## Recentes
cmd-file-open-recent = Archivo: abrir reciente…
palette-recent = Proyecto o archivo abierto antes
palette-no-recent = Nada abierto antes todavía
guide-files-12 = Abrir reciente: { $file-open_recent } lista los proyectos (se abren en una ventana nueva) y los archivos abiertos por última vez, de todas las ventanas.

## Recuperar não salvos
untitled-tab = sin título
recover-title = 
    { $count ->
        [one] El IDE se cerró sin guardar 1 archivo
       *[other] El IDE se cerró sin guardar { $count } archivos
    }
recover-detail = Recuperar abre los cambios en pestañas, aún sin guardar (deshacer vuelve a lo que está en el disco). Después pregunta de nuevo la próxima vez.
recover = Recuperar
recover-later = Después
recovered = 
    { $count ->
        [one] 1 archivo recuperado (aún sin guardar)
       *[other] { $count } archivos recuperados (aún sin guardar)
    }

## Renomear símbolo e salvar todos
cmd-lsp-rename = LSP: renombrar símbolo…
cmd-file-save-all = Archivo: guardar todos
save-all-untitled = Las pestañas sin nombre no se guardaron (use Guardar como)
palette-rename = Nuevo nombre
palette-rename-hint = Renombrar "{ $name }" en todo el proyecto · Enter muestra lo que cambia · Esc cancela
rename-no-word = Ponga el cursor en un nombre para renombrarlo
rename-asking = Renombrar "{ $name }": preguntando al servidor…
rename-nothing = Nada que renombrar en "{ $name }"
rename-failed = No se pudo renombrar: { $message }
rename-title = ¿Renombrar "{ $old }" a "{ $new }"?
rename-summary = 
    { $changes ->
        [one] 1 cambio
       *[other] { $changes } cambios
    } en { $files ->
        [one] 1 archivo:
       *[other] { $files } archivos:
    }
rename-detail = Los archivos quedan cambiados en sus pestañas, aún sin guardar: Ctrl+Z deshace en cada uno, y "Archivo: guardar todos" guarda todo.
rename = Renombrar
renamed = 
    { $count ->
        [one] Renombrado en 1 archivo (aún sin guardar)
       *[other] Renombrado en { $count } archivos (aún sin guardar)
    }

guide-lsp-9 = Renombrar: { $lsp-rename } con el cursor en el nombre. Una vista previa muestra cuántos cambios y en qué archivos; al confirmar, quedan cambiados en sus pestañas (Ctrl+Z deshace en cada uno) y { $file-save_all } los guarda todos.

## Substituir no projeto
replaced = { $count } reemplazo(s) en { $files } archivo(s)
replaced-failed = { $count } reemplazo(s) en { $files } archivo(s); { $failed } no se pudieron cambiar (sin permiso o no es texto)

guide-bottom-3 = Reemplazar en el proyecto: { $search-replace } (o ▸ junto a la búsqueda) abre "Reemplazar por". Cada resultado muestra cómo queda; "Reemplazar" cambia la línea o el archivo, y "Reemplazar todo" pide confirmación. Los archivos abiertos en pestañas quedan cambiados sin guardar (Ctrl+Z deshace); los demás se guardan directo en el disco.
guide-bottom-4 = En los resultados, Arriba y Abajo (o Tab) mueven la selección, Izquierda y Derecha contraen y expanden un archivo, y Enter abre la línea. Resultado siguiente y anterior: { $search-next } y { $search-prev }, que abren la coincidencia en el editor aunque esté escribiendo ahí. Los filtros y las líneas de contexto están en el panel; las búsquedas recientes vuelven con Arriba y Abajo en el campo vacío, o con el botón de historial. [search] context_lines dice cuántas líneas de contexto muestra el botón.

## Editor e salvar
format-save-timeout = El servidor no formateó a tiempo: guardado sin formatear

settings-tab-editor = Editor
settings-wrap = Ajustar líneas largas
settings-wrap-detail = Una línea más ancha que la ventana sigue debajo, sin desplazamiento lateral.
settings-whitespace = Mostrar espacios
settings-whitespace-detail = Los espacios se ven como · y los tabs como →.
settings-indent-guides = Guías de sangría
settings-indent-guides-detail = Líneas verticales finas en cada nivel de sangría.
settings-tab-size = Tamaño de la sangría
settings-tab-size-detail = Cuántos espacios inserta Tab.
settings-insert-spaces = Sangrar con espacios
settings-insert-spaces-detail = Desactivado: Tab inserta un carácter tab. Un archivo que ya usa tabs sigue con tabs.
settings-trim = Quitar espacios al final de las líneas al guardar
settings-trim-detail = Salvo en Markdown, donde dos espacios al final cortan la línea.
settings-final-newline = Salto de línea al final del archivo al guardar
settings-final-newline-detail = Asegura que la última línea termine con un salto de línea.
settings-format-on-save = Formatear al guardar
settings-format-on-save-detail = Ctrl+S formatea con el servidor de lenguaje antes de guardar (espera hasta 2 s). Guardar todos no formatea.
settings-breadcrumbs = Breadcrumbs
settings-breadcrumbs-detail = Encima del editor: la ruta del archivo y el símbolo donde está el cursor. Clic en una carpeta para mostrarla en el árbol, en un símbolo para ir a él.
settings-editorconfig-note = Un .editorconfig en el proyecto prevalece sobre estas opciones (sangría, tabs o espacios, limpieza al guardar).

guide-config-5 = Editor: la pestaña Editor de la configuración ({ $settings-open }) tiene ajuste de línea, espacios visibles, guías de sangría, tamaño de la sangría y qué hacer al guardar (quitar espacios al final, salto de línea final, formatear). Un .editorconfig en el proyecto prevalece; sin él, un archivo que ya usa tabs sigue con tabs.

guide-lsp-10 = Pistas de parámetros: al escribir ( en una llamada, la firma de la función aparece encima del cursor, con el parámetro actual resaltado; avanza con cada coma y desaparece al cerrar el paréntesis o con Esc.

guide-git-5 = Marcas en el margen: a la izquierda de los números de línea, verde = línea nueva, azul = cambiada, marca roja = líneas borradas, comparando con el último commit (sigue lo que escribe, sin guardar). Al hacer clic en la marca se ve cómo era, con "Deshacer cambio" (Ctrl+Z lo trae de vuelta).

palette-no-items = Nada coincide con la búsqueda

guide-git-6 = Ramas: { $git-checkout } (o haga clic en el nombre de la rama, en la barra de estado o en el panel Git) lista las ramas, la más reciente primero; las remotas que aún no existen aquí van después y, al elegirlas, se vuelven locales. Escriba un nombre nuevo para crear la rama desde donde está. Los cambios sin commit van con usted; si chocan con la otra rama, git se niega y lo explica.

guide-git-7 = Autor de la línea: en la barra de estado, junto a la rama, aparece quién cambió por última vez la línea del cursor, cuándo y el mensaje del commit (haga clic para ver el hash y copiarlo). Con la pestaña cambiada y sin guardar, desaparece hasta guardar (las líneas del disco pueden no coincidir).

## Tarefas
cmd-tasks-run = Tareas: ejecutar…
cmd-tasks-rerun = Tareas: ejecutar la última otra vez
cmd-tasks-test-here = Rust: ejecutar la prueba en el cursor
tasks-placeholder = Ejecutar tarea…
tasks-none = Ninguna tarea: cree una en [tasks] en la configuración, o abra un proyecto con Cargo.toml, package.json o Makefile.
tasks-no-terminal = Las tareas necesitan la extensión del terminal, que está desactivada.
tasks-no-test = El cursor no está en una prueba Rust (#[test] fn).
tasks-no-package = No encontré el Cargo.toml del paquete de este archivo.
tasks-done = [{ $name } terminó: código { $code } · Enter cierra]

guide-terminal-3 = Tareas: { $tasks-run } lista los comandos del proyecto ([tasks] en la configuración, cargo build/run/test/clippy, scripts de package.json, objetivos del Makefile) y ejecuta el elegido en una pestaña "Tarea" del terminal, sin tocar el shell. Al final aparece el código de salida; Enter la cierra. Ctrl+C detiene solo el comando. { $tasks-rerun } ejecuta la última otra vez.
guide-terminal-4 = Prueba en el cursor (Rust): con el cursor dentro de un #[test] fn, { $tasks-test_here } ejecuta solo esa prueba (cargo test -p paquete nombre). Sin atajo por defecto: cree uno en [keys] si la usa mucho.

## Editor dividido
cmd-editor-split = Editor: mover la pestaña al otro lado (dividir)
cmd-editor-focus-left = Editor: ir al lado izquierdo
cmd-editor-focus-right = Editor: ir al lado derecho
split-one-tab = Abra otro archivo para dividir el editor: cada lado muestra una pestaña distinta.
tab-move-right = Mover a la derecha (dividir)
tab-move-left = Mover a la izquierda
guide-files-13 = Editor dividido: { $editor-split } (o "Mover a la derecha" en el menú de la pestaña) pone la pestaña al lado, con sus propias pestañas; abrir un archivo va al lado con foco. Haga clic en un lado (o { $editor-focus_left } / { $editor-focus_right }) para trabajar en él; arrastre la división para cambiar el ancho (doble clic la centra). Mover la última pestaña de un lado de vuelta lo junta todo.

## Menu de aplicativos (--install-desktop)
desktop-no-home = No encontré la carpeta personal (HOME).
desktop-error = No se pudo instalar el acceso directo: { $error }
desktop-installed = 
    IDE TEA en el menú de aplicaciones: { $desktop }
    Abre: { $exe }
desktop-removed = IDE TEA quitado del menú de aplicaciones.

## Arquivos grandes
file-light-mode = "{ $name }" tiene una línea muy larga y se abrió en modo ligero: sin colores, sin servidor de lenguaje y con ajuste de línea
lsp-light-mode = archivo en modo ligero (línea muy larga): sin servidor de lenguaje

## Executável recompilado
binary-changed = El IDE fue recompilado: ejecute "Reiniciar el IDE" (paleta) para usar la versión nueva.
binary-changed-title = [versión nueva: reinicie]
binary-restart-error = No se pudo reiniciar: { $error }

## idetea status / idetea open (RFC 0006)
status-usage =
    Uso: idetea status [--json]
    
    Lo que muestra el IDE abierto en este proyecto: la pestaña activa con el cursor y los archivos
    abiertos (con "sin guardar" en los que tienen cambios). --json: lo mismo en JSON, con "open".
    También los terminales del proyecto que mantiene idetea pty-host (vivos aun con el IDE cerrado; con --json, en "terminals").
    Códigos: 0 abierto, 2 argumento inválido, 3 el IDE no está abierto en este proyecto.
status-bad-arg = argumento desconocido: { $arg }
status-not-open = el IDE no está abierto en este proyecto ({ $root })
status-active = activo: { $path }
status-no-active = ningún archivo activo
status-modified = {" "}(sin guardar)
status-terminals = Terminales en el host (siguen corriendo con el IDE cerrado):
status-terminal-running = corriendo
status-terminal-exited = terminó con código { $code }
status-terminal-attached = con pestaña
status-terminal-alone = sin pestaña
status-other-host = Terminales en un host de otra versión del IDE (pid { $pid }, idetea { $ide }; esta no los reconecta, terminan solos):
open-usage =
    Uso: idetea open <archivo[:línea[:columna]]>
    
    El IDE abierto en este proyecto muestra el archivo, con el cursor en la línea y la columna.
    Códigos: 0 mostrado, 2 ruta inválida o fuera del proyecto, 3 el IDE no está abierto (o no tomó el pedido).
open-outside = { $path } no está dentro del proyecto ({ $root })
open-write-error = no se pudo escribir { $path }
open-not-taken = el IDE no tomó el pedido en 3 segundos

## Mascote reativo (RFC 0012)
mascot-state-idle = Calma
mascot-state-working = Trabajando
mascot-state-thinking = Pensando
mascot-state-attention = Atención
mascot-state-celebrating = ¡Listo!
mascot-state-error = Error
mascot-state-sleeping = Durmiendo
mascot-state-curious = Curioso
mascot-state-annoyed = Irritado
mascot-idle-1 = Solo código. Puedes echar hielo.
mascot-idle-2 = Hay vapor. Estoy aquí.
mascot-idle-3 = Taza quieta, ojo atento.
mascot-idle-4 = Las hojas pueden asentarse.
mascot-idle-5 = Sin prisa. El té está caliente.
mascot-idle-6 = Bebe cuando quieras.
mascot-idle-7 = La taza está de tu lado.
mascot-idle-8 = Todo en calma en el platillo.
mascot-hover-curious-1 = ¿Hmm? ¿Necesitas algo?
mascot-hover-curious-2 = Hola. ¿Todo bien por ahí?
mascot-hover-curious-3 = Lo sentí. ¿Qué pasa?
mascot-hover-curious-4 = ¿Pasando sobre el té?
mascot-hover-curious-5 = ¿Un hola, o una mano?
mascot-hover-curious-6 = La taza te vio.
mascot-hover-curious-7 = Curioso. Sigue.
mascot-hover-curious-8 = Bienvenido. ¿Cuál es el plan?
mascot-hover-annoyed-1 = Despacio: estás removiendo el té.
mascot-hover-annoyed-2 = Mucho ratón. La taza se mareó.
mascot-hover-annoyed-3 = Mano firme. Té caliente.
mascot-hover-annoyed-4 = Una pasada es un hola. Eso fue un vendaval.
mascot-hover-annoyed-5 = El platillo tiembla.
mascot-hover-annoyed-6 = Vale, te vi. Menos remolino.
mascot-poke-curious-1 = ¿Hmm? ¿Qué pasa?
mascot-poke-curious-2 = Eso le hace cosquillas a la taza.
mascot-poke-curious-3 = ¿Llamaste?
mascot-poke-curious-4 = Un toque. Escucho.
mascot-poke-curious-5 = Cuidado, está llena.
mascot-poke-curious-6 = Hola, desde el platillo.
mascot-poke-double-1 = Dos toques. El doble de vapor.
mascot-poke-double-2 = Doble clic anotado. Sigue siendo té.
mascot-poke-double-3 = ¿Dos veces? Vale, me tienes.
mascot-poke-double-4 = Dos golpes en la taza.
mascot-poke-double-5 = Dos ya es conversación.
mascot-poke-double-6 = Doble toque. No se derramó.
mascot-poke-annoyed-1 = Cuidado, lo vas a derramar.
mascot-poke-annoyed-2 = El té ya está caliente.
mascot-poke-annoyed-3 = Basta de toques para una taza.
mascot-poke-annoyed-4 = Me caes bien. El platillo, menos.
mascot-poke-annoyed-5 = Despacio. La taza es pequeña.
mascot-poke-annoyed-6 = Quedó claro. Me enfrío.
mascot-task-1 = En ello: { $name }
mascot-task-2 = Preparando { $name }…
mascot-task-3 = La tarea { $name } está en marcha.
mascot-task-4 = { $name }. Yo miro la tetera.
mascot-task-5 = Empezando { $name }.
mascot-task-6 = { $name }: déjalo en infusión.
mascot-term-pending-1 = El terminal quiere un sí: { $title }
mascot-term-pending-2 = Un comando espera: { $title }
mascot-term-pending-3 = Tú decides: { $title }
mascot-term-pending-4 = Permiso, por favor: { $title }
mascot-term-pending-5 = Sujetando la tetera: { $title }
mascot-term-pending-6 = { $title } — ¿lo ejecuto?
mascot-term-running-1 = Ejecutando: { $title }
mascot-term-running-2 = { $title } está al fuego.
mascot-term-running-3 = En curso: { $title }
mascot-term-running-4 = { $title } — sigue en infusión.
mascot-term-running-5 = Trabajando en { $title }.
mascot-term-running-6 = { $title } va en camino.
mascot-term-ok-1 = Listo: { $title }
mascot-term-ok-2 = { $title } terminó limpio.
mascot-term-ok-3 = Todo bien — { $title }.
mascot-term-ok-4 = { $title } salió bien.
mascot-term-ok-5 = Salida limpia: { $title }.
mascot-term-ok-6 = { $title }. La taza celebra.
mascot-term-err-1 = { $title } falló ({ $code }).
mascot-term-err-2 = Salida { $code }: { $title }
mascot-term-err-3 = { $title } se derramó (código { $code }).
mascot-term-err-4 = Ese se rompió: { $title } ({ $code }).
mascot-term-err-5 = { $title } no terminó ({ $code }).
mascot-term-err-6 = Código { $code } en { $title }.
mascot-answered-1 = Entendido: { $title }
mascot-answered-2 = Respondido: { $title }
mascot-answered-3 = { $title } — gracias.
mascot-answered-4 = Anotado: { $title }
mascot-answered-5 = { $title } quedó resuelto.
mascot-answered-6 = Respondiste { $title }.
mascot-wait-1 = El agente dejó de esperar: { $title }
mascot-wait-2 = { $title } se quedó en silencio.
mascot-wait-3 = Ya nadie espera { $title }.
mascot-wait-4 = { $title } se enfrió.
mascot-wait-5 = Sigue abierto, pero la espera acabó: { $title }
mascot-errors-1 = { $count } error(es) en el proyecto.
mascot-errors-2 = Las hojas hallaron { $count } error(es).
mascot-errors-3 = { $count } para mirar, cuando quieras.
mascot-errors-4 = Problemas: { $count }. Sin prisa.
mascot-errors-5 = { $count } error(es). Yo señalo.
mascot-errors-6 = Informe del platillo: { $count } error(es).
mascot-save-1 = Guardé { $name }. La taza aprueba.
mascot-save-2 = { $name } está en el disco.
mascot-save-3 = Alcancé { $name } antes de que se enfriara.
mascot-save-4 = { $name } — guardado.
mascot-save-5 = Escritura hecha: { $name }.
mascot-save-6 = { $name } está a salvo. Vuelta al té.
mascot-wake-1 = Oh — volviste. El té sigue caliente.
mascot-wake-2 = Me dormí. ¿Dónde estábamos?
mascot-wake-3 = Bienvenido de nuevo. Vuelvo a mirar.
mascot-wake-4 = Ojos abiertos. La taza también.
mascot-wake-5 = Fue una buena pausa.
mascot-wake-6 = ¿Otra vez? Yo vigilo.
mascot-sleep-1 = En infusión, bien quieto…
mascot-sleep-2 = Me quedo por aquí.
mascot-sleep-3 = Fuego bajo. Llama si me necesitas.
mascot-sleep-4 = Taza somnolienta. El código puede descansar.
mascot-sleep-5 = Durmiendo en el platillo.
mascot-sleep-6 = Luz baja. Despierto cuando tú despiertes.
mascot-greet-morning-1 = Buenos días. La primera taza corre de mi cuenta.
mascot-greet-morning-2 = Buenos días. Código, luego hielo.
mascot-greet-morning-3 = Luz temprana, hojas nuevas.
mascot-greet-morning-4 = Mañana. Un sorbo corto antes del diff.
mascot-greet-morning-5 = Hola. La tetera ya está al fuego.
mascot-greet-afternoon-1 = Buenas tardes. La tetera sigue bien.
mascot-greet-afternoon-2 = Buenas tardes. Ritmo constante.
mascot-greet-afternoon-3 = Mediodía. No hace falta beberlo de un trago.
mascot-greet-afternoon-4 = Revisión de la tarde, de la taza.
mascot-greet-afternoon-5 = El sol está alto. El té también.
mascot-greet-evening-1 = Buenas noches. Un archivo más, o el platillo.
mascot-greet-evening-2 = Buenas noches. La taza sigue caliente.
mascot-greet-evening-3 = Luz de noche. Cierra cuando quieras.
mascot-greet-evening-4 = El día baja el fuego.
mascot-greet-evening-5 = Noche. Yo me quedo si el build no.
mascot-greet-late-1 = Muy tarde. El té aguanta. Descansa si puedes.
mascot-greet-late-2 = Hora quieta. Dormir es una función.
mascot-greet-late-3 = ¿Sigues? Cierra el pensamiento y descansa.
mascot-greet-late-4 = La taza puede quedarse. Tú puedes pausar.
mascot-greet-late-5 = Madrugada. Yo vigilo. Que sea corto.
mascot-tip-1 = Todos los comandos están en la paleta: { $palette-open }.
mascot-tip-2 = Abre un archivo por nombre con { $file-quick-open }.
mascot-tip-3 = { $file-save } deja el archivo en el disco.
mascot-tip-4 = Atajos y una guía corta: { $help-open }.
mascot-tip-5 = Ejecuta una tarea del proyecto con { $tasks-run }.
mascot-tip-6 = El terminal es { $terminal-focus }.
mascot-tip-7 = Problemas: { $problems-focus }. El siguiente es { $problems-next }.
mascot-tip-8 = Salta a la definición con { $lsp-definition }.
mascot-build-ok-1 = El build terminó. El té sigue caliente.
mascot-build-ok-2 = Compiló. Buenas hojas.
mascot-build-ok-3 = Build limpio.
mascot-build-ok-4 = Build en verde. Sirvo uno.
mascot-build-ok-5 = Compiló. Vuelta al editor.
mascot-build-err-1 = El build no cuajó.
mascot-build-err-2 = El build falló. La taza lo notó.
mascot-build-err-3 = Error de compilación. Míralo cuando quieras.
mascot-build-err-4 = Ese build se derramó.
mascot-build-err-5 = El build falló. Problemas quizá sepa más.
mascot-working-1 = Al fuego.
mascot-working-2 = Trabajando. El vapor está ocupado.
mascot-working-3 = Déjalo en infusión.
mascot-working-4 = Sigo en ello.
mascot-working-5 = La tetera está ocupada.
mascot-thinking-1 = Removiendo las hojas…
mascot-thinking-2 = Un momento. Pensando.
mascot-thinking-3 = Dejándolo en infusión.
mascot-thinking-4 = Pensamiento quieto, taza caliente.
mascot-thinking-5 = Mirándolo con calma.
mascot-celebrate-1 = Listo. Salió bien.
mascot-celebrate-2 = Todo en orden.
mascot-celebrate-3 = Final limpio. Salud.
mascot-celebrate-4 = La taza aprueba.
mascot-celebrate-5 = Bien. Mantengo el vapor.
mascot-error-1 = Se derramó algo.
mascot-error-2 = Ese no cuajó.
mascot-error-3 = Un tropiezo. Sigo aquí.
mascot-error-4 = Esta vez no.
mascot-error-5 = Merece una mirada, cuando quieras.
mascot-open-interfaces = Abrir panel Interfaces →
mascot-open-terminal = Abrir panel Terminal →
mascot-open-problems = Abrir panel Problemas →
mascot-disk-1 = { $name } cambió en el disco. Esta copia sigue sin guardar.
mascot-disk-2 = Una edición de fuera cayó en { $name }. La tuya sigue aquí.
mascot-disk-3 = { $name } se movió mientras la taza lo sostenía.
mascot-disk-4 = Mira { $name } antes de guardar encima.
mascot-disk-many-1 = { $count } archivos cambiaron fuera, { $name } entre ellos. Tus ediciones siguen aquí.
mascot-disk-many-2 = { $count } archivos en disco no coinciden con tus copias. { $name } es uno.
mascot-disk-many-3 = Llegó un lote de fuera: { $count } archivos. { $name } espera.
mascot-git-1 = Git tiene un conflicto. Me quedo fuera del merge.
mascot-git-2 = Apareció un conflicto. Vale una mirada, cuando quieras.
mascot-git-3 = Dos versiones, un archivo. Conflicto.
mascot-git-4 = Las hojas no se ponen de acuerdo. Conflicto en git.
mascot-debug-ok-1 = La sesión terminó limpia.
mascot-debug-ok-2 = El depurador acabó. La taza está en calma.
mascot-debug-ok-3 = Sesión cerrada. No se derramó nada.
mascot-debug-ok-4 = Se detuvo solo. Todo bien.
mascot-debug-err-1 = La sesión salió con { $code }.
mascot-debug-err-2 = El depurador se detuvo ({ $code }).
mascot-debug-err-3 = Salida { $code } de la sesión.
mascot-debug-fail-1 = El depurador se detuvo sin avisar.
mascot-debug-fail-2 = La sesión falló. Sigo aquí.
mascot-debug-fail-3 = Algo se rompió en el depurador.
mascot-cleared-1 = Los errores se fueron. La taza aprueba.
mascot-cleared-2 = Sin errores. Hojas en calma.
mascot-cleared-3 = Limpio. Era el último error.
mascot-cleared-4 = Cero errores. Bajo el vapor.
mascot-warnings-1 = { $count } aviso(s). Sin errores. Cuando quieras.
mascot-warnings-2 = Las hojas dejaron { $count } aviso(s). Nada urgente.
mascot-warnings-3 = { $count } aviso(s) en el platillo. Puedo señalar.
mascot-binary-1 = Hay un IDE nuevo en el disco. Reinicia cuando puedas.
mascot-binary-2 = El binario cambió. Sin prisa.
mascot-binary-3 = Compilación fresca. Reinicia cuando te venga bien.
mascot-binary-4 = Espero. Reinicia cuando quieras el nuevo.
mascot-unsaved-1 = { $count } archivo(s) siguen sin guardar.
mascot-unsaved-2 = Antes de alejarte: { $count } sin guardar.
mascot-unsaved-3 = { $count } ediciones están solo en la taza.
mascot-unsaved-4 = Sigo sosteniendo { $count } archivo(s) sin guardar.
mascot-encoding-1 = { $name } tiene un carácter que esta codificación no admite.
mascot-encoding-2 = No puedo escribir { $name } así. La pregunta está en pantalla.
mascot-encoding-3 = Un glifo no cabe en { $name }.
mascot-encoding-4 = { $name } pide otra codificación. Estoy señalando.
mascot-replaced-1 = Reemplacé { $count } en { $files } archivo(s).
mascot-replaced-2 = { $count } cambios, { $files } archivo(s). Listo.
mascot-replaced-3 = La búsqueda terminó el cambio: { $count } en { $files }.
mascot-replaced-failed-1 = Reemplacé { $count }. { $failed } archivo(s) se quedaron igual.
mascot-replaced-failed-2 = { $failed } archivo(s) no cambiaron. { $count } sí, en { $files }.
mascot-replaced-failed-3 = Cambio a medias: { $count } hechos, { $failed } aparte.
mascot-open-git = Abrir panel Git →
mascot-open-debug = Abrir panel Depurar →
mascot-open-file = Mostrar el archivo →
mascot-hooks-where = { $path }
mascot-hooks-added = { $event }: añadido
mascot-hooks-would-add = { $event }: lo añadiría
mascot-hooks-present = { $event }: ya estaba
mascot-hooks-fixed = { $event }: corregido (el comando antiguo bloqueaba las herramientas)
mascot-hooks-would-fix = { $event }: se corregiría
mascot-hooks-skipped = { $event }: lo dejé como está (no es una lista de hooks)
mascot-hooks-created = Archivo escrito.
mascot-hooks-updated = Archivo actualizado.
mascot-hooks-unchanged = Nada que cambiar.
mascot-hooks-dry = Simulación: no escribí nada.
mascot-hooks-bad-json = { $path } no es un JSON que pueda editar: { $error }
mascot-hooks-not-object = el archivo es JSON, pero no es un objeto
mascot-hooks-note = Hooks de Claude Code en este proyecto. Los demás hooks del archivo se quedan. idetea tiene que estar en el PATH.
mascot-idle-hint = Acompañando agentes y tareas
mascot-bad-state = estado desconocido para la mascota: { $state }
mascot-usage =
    Uso: idetea mascot <estado> [--text "…"] [--source <nombre>] [--ttl <segundos>]
         idetea mascot clear
         idetea mascot status [--json]
         idetea mascot setup-hooks [--dry-run]
    
    Estados: idle, working, thinking, attention, celebrating, error, sleeping, curious, annoyed.
    Escribe .idetea/mascot.json para que la mascota del IDE reaccione en tiempo real (expira tras --ttl, por defecto 30s).
    setup-hooks instala hooks de Claude Code en .claude/settings.local.json (PreToolUse, Notification, Stop) y deja los hooks que ya estaban. Imprime lo que cambia. --dry-run solo imprime.

## Pantalla de inicio
welcome-start = Empezar
welcome-new-file = Archivo nuevo
welcome-quick-open = Abrir archivo del proyecto…
welcome-open-file = Abrir archivo…
welcome-open-folder = Abrir carpeta en una ventana nueva…
welcome-recent = Abrir reciente…
welcome-recent-files = Archivos recientes
welcome-recent-projects = Proyectos recientes
welcome-hint-palette = todos los comandos
welcome-hint-search = buscar en el proyecto
welcome-hint-terminal = terminal

## Lançador de agentes (RFC 0016)
cmd-agents-launch = Agentes: iniciar…
agent-usage =
    Uso: idetea agent [nombre] [--worktree <branch>]
    
      nombre         el agente: claude, codex... o un nombre de [agents.launchers] (sin nombre: [agents] default,
                     si no, el primero encontrado)
      --worktree <branch>  lo ejecuta en un worktree nuevo con esa rama
      --list         muestra los agentes que hay (clave, nombre y comando)
    
    Va como una petición de terminal: el IDE muestra el comando y pregunta, salvo que esté en [agents] allow.
    Imprime el nombre de la petición (idetea run --wait <nombre> espera el final).
agent-not-found = Ningún agente con ese nombre: { $name } (idetea agent --list muestra los que hay)
agent-bad-arg = argumento no válido: { $arg }
cmd-agents-send-context = Agentes: enviar la ubicación y la selección
cmd-agents-reset-intro = Agentes: enviar el mensaje inicial la próxima vez que se abran
agents-send-nothing = Nada que enviar: abre un archivo o selecciona un fragmento.
agents-send-too-big = La selección es demasiado grande: envié solo la ubicación, sin el fragmento.
launcher-placeholder = Iniciar agente…
launcher-worktree = { $name } · en un worktree nuevo…
launcher-in-editor = { $name } · en el editor
launcher-in-panel = { $name } · en el panel del terminal
launcher-branch-placeholder = Rama del worktree para { $name } (p. ej.: fix/login)
launcher-branch-create = Crear worktree con la rama
launcher-none = Ningún agente en el PATH ({ $known }). Instala uno o añade el tuyo en [agents.launchers] en tu config de usuario.
launcher-teach-title = ¿Enseñar a los agentes antes?
launcher-teach-detail = El AGENTS.md/CLAUDE.md de este proyecto aún no tiene las instrucciones de este IDE (o tiene una versión antigua). Sin ellas, { $name } no sabe usar el panel Interfaces ni pedir terminales.
launcher-teach-write = Guardar e iniciar
launcher-teach-open = Solo iniciar
launcher-teach-skip = No preguntar en este proyecto
launcher-teach-done = Instrucciones guardadas en { $files }.
launcher-teach-failed = No se pudieron guardar las instrucciones: { $error }
launcher-intro-reset = La próxima vez que abra cada agente desde el lanzador, recibirá de nuevo el mensaje inicial.
agent-first-message = Estás ejecutándote en una terminal de la IDE TEA. Sigue las instrucciones del panel Interfaces que están en el CLAUDE.md/AGENTS.md de este proyecto: a partir de ahora, haz las preguntas y entrega las pruebas manuales por el panel (idetea ask). Para empezar, confirma por el panel que estás listo y di en una línea lo que entendiste del proyecto.
welcome-launch-agent = Iniciar un agente

cmd-lsp-code-actions = LSP: acciones de código (correcciones, refactorizaciones)…
code-actions-none = No hay acciones de código aquí
code-actions-placeholder = Acción de código…
code-action-unavailable = No disponible ahora
code-action-applied =
    { $files ->
        [one] Aplicado: { $title }
       *[other] Aplicado: { $title } ({ $files } archivos, aún sin guardar)
    }
code-action-kind-quickfix = corrección
code-action-kind-refactor = refactorización
code-action-kind-source = archivo
cmd-lsp-toggle-inlay-hints = LSP: activar/desactivar inlay hints (tipos y nombres de parámetros en el código)
cmd-table-toggle = Tabla: alternar entre el texto y la tabla (CSV, TSV, JSONL)
cmd-file-encoding = Archivo: reabrir o guardar con otra codificación
inlay-hints-on = Inlay hints activados
inlay-hints-off = Inlay hints desactivados
guide-lsp-11 = Acciones de código: { $lsp-code_actions } con el cursor en un error o aviso (o con un fragmento seleccionado) lista las correcciones y refactorizaciones que ofrece el servidor, como el import que falta; la recomendada aparece primero, con ✓. Los cambios quedan en las pestañas, sin guardar (Ctrl+Z los deshace).
guide-lsp-12 = Inlay hints: el servidor muestra, en gris dentro del código, el tipo inferido de las variables y el nombre de los parámetros en las llamadas. No forman parte del archivo: el cursor pasa por encima y no se guarda nada. { $lsp-toggle_inlay_hints } los activa y desactiva; `[lsp] inlay_hints = false` los desactiva del todo.

## Tabela (RFC 0020)
table-not-a-table = Este archivo no tiene vista de tabla (CSV, TSV o JSONL).
table-toggle-tip = Tabla o texto

## Encodings (RFC 0021)
encoding-placeholder = Codificación: { $encoding }
encoding-reopen = Reabrir con la codificación…
encoding-save = Guardar con la codificación…
encoding-current = actual
encoding-no-file = Esta pestaña no tiene archivo en disco para reabrir o guardar con otra codificación.
encoding-reopen-modified = Guarda o deshaz los cambios antes de reabrir con otra codificación.
encoding-reopened = Reabierto como { $encoding }.
encoding-saved = Guardado como { $encoding }.
encoding-unmappable-title = Este carácter no cabe en la codificación del archivo
encoding-save-utf8 = Guardar como UTF-8
