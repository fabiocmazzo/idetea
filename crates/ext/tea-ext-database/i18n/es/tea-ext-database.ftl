database-panel = Base de datos
cmd-database-focus = Base de datos: mostrar
cmd-database-new = Base de datos: nueva conexión
database-connections = Conexiones
database-new = Nueva conexión
database-empty = Todavía no hay conexiones.
database-empty-note = PostgreSQL, MySQL, MariaDB y SQLite. El IDE solo se conecta cuando usted lo pide.
database-test = Probar conexión
database-testing = Conectando…
database-tested = Conectado: { $version } ({ $ms } ms)
database-edit = Editar
database-duplicate = Duplicar
database-copy = { $name } (copia)
database-copy-n = { $name } (copia { $n })
database-delete = Eliminar
database-delete-title = ¿Eliminar la conexión { $name }?
database-delete-detail = La conexión sale del IDE y la contraseña sale del llavero si ninguna otra conexión la usa. La base de datos no cambia.
database-password-left = La conexión se eliminó, pero la contraseña sigue en el llavero. { $error }
database-cancel = Cancelar
database-save = Guardar
database-saving = Guardando…
database-form-new = Nueva conexión
database-form-edit = Editar conexión
database-url = Pegar una URL
database-url-hint = Opcional. Rellena los campos de abajo, con la contraseña si está en la URL.
database-bad-url = No es una URL de base de datos. Ejemplo: postgres://ana@localhost/tienda
database-kind = Tipo
database-name = Nombre
database-path = Archivo
database-browse = Elegir…
database-host = Servidor
database-port = Puerto
database-database = Base de datos
database-user = Usuario
database-optional = opcional
database-password = Contraseña
database-password-keychain = Guardar en el llavero del sistema
database-password-ask = No guardar
database-password-env = Variable de entorno
database-password-stored = guardada; déjela vacía para mantenerla
database-password-keychain-hint = La contraseña no va al archivo de configuración.
database-password-ask-hint = El IDE la pide una vez cada vez que se abre y no la guarda. Aquí solo sirve para la prueba.
database-password-env-hint = El nombre de la variable. El IDE lee el valor del entorno en el que se abrió.
database-tls = Cifrado (TLS)
database-tls-verify = Activado, comprobando el servidor
database-tls-unverified = Activado, sin comprobar el servidor
database-tls-off = Desactivado
database-tls-verify-hint = Solo se conecta si el certificado es realmente de este servidor.
database-tls-unverified-hint = Acepta cualquier certificado: alguien en la red puede hacerse pasar por el servidor y ver la contraseña.
database-tls-off-hint = Lo que pasa por la red se puede leer. Úselo solo por un túnel o en una red de confianza.
database-tls-local-hint = El servidor es este equipo: nada pasa por la red.
database-ca = Certificado de la autoridad
database-ca-hint = Un archivo .pem, si el servidor usa una autoridad propia (común en la nube y en empresas).
database-read-only = Solo lectura
database-read-only-hint = Evita cambios por error. Para una garantía, use un usuario de la base de datos que solo pueda leer.
database-read-only-file-hint = El archivo se abre sin permiso de escritura.
database-writes = escritura
database-writes-hint = Las consultas de esta conexión pueden cambiar los datos.
database-required = Rellene este campo.
database-bad-port = Un número de 1 a 65535.
database-name-taken = Ya existe una conexión con este nombre.
database-check-fields = Revise los campos marcados.
database-discard-title = ¿Descartar lo que ha rellenado?
database-discard-detail = Los cambios de esta conexión aún no se han guardado.
database-discard = Descartar
database-keep-editing = Seguir editando
database-error-timeout = El servidor no respondió a tiempo. Revise la dirección, el puerto y si hace falta una VPN.
database-error-no-path = Falta el archivo de la base de datos.
database-error-no-user = Falta el usuario.
database-error-bad-ca = No se pudo leer el archivo del certificado de la autoridad, o no es un .pem.
database-error-certificate = No se aceptó el certificado del servidor: es de otra dirección, ha caducado o viene de una autoridad que el IDE no conoce. Si el servidor tiene una autoridad propia, indique su certificado.
database-error-no-tls = El servidor no ofrece cifrado. Desactívelo solo si confía en la red hasta él.
database-error-other = No funcionó ({ $code }).
database-error-keychain = El llavero del sistema no respondió: { $error }. Desbloquéelo o elija otra forma para la contraseña.
database-error-env = La variable { $name } no existe en el entorno en el que se abrió el IDE.
database-error-host = El proceso que habla con la base de datos se detuvo: { $error }
database-error-file = No se pudo leer o escribir el archivo de conexiones: { $error }
cmd-database-run = Base de datos: ejecutar la instrucción del cursor o la selección
cmd-database-cancel = Base de datos: cancelar la consulta
cmd-database-pick = Base de datos: elegir la conexión de este archivo
database-results = Resultados
database-no-results = Ejecute una instrucción de un archivo .sql para ver el resultado aquí.
database-pick = Elegir la conexión
database-no-connection = Sin conexión
database-no-statement = Ponga el cursor en una instrucción SQL o seleccione una.
database-not-sql = Abra un archivo .sql o seleccione el SQL que quiere ejecutar.
database-new-query = Nueva consulta…
database-refresh = Actualizar el árbol
database-disconnect = Desconectar
database-connect = Conectar
database-retry = Intentar de nuevo
database-ask-password = La contraseña de esta conexión. Vale hasta cerrar el IDE.
database-loading = Cargando…
database-no-tables = Ninguna tabla.
database-no-match = Ninguna tabla con este nombre.
database-filter-tables = Filtrar tablas
database-more-tables = { $count ->
    [one] { $count } tabla más; use el filtro.
   *[other] { $count } tablas más; use el filtro.
}
database-index = índice
database-unique-index = índice único
database-browse-rows = Ver las filas
database-copy-name = Copiar el nombre
database-run = Ejecutar
database-running = Ejecutando… { $time }
database-cancelling = Cancelando… { $time }
database-cancelled = Cancelada.
database-busy = { $name } todavía está ejecutando una consulta. Espere o cancélela.
database-done = Listo
database-rows = { $count ->
    [one] { $count } fila
   *[other] { $count } filas
}
database-rows-partial = { $count ->
    [one] Primera fila; hay más
   *[other] Primeras { $count } filas; hay más
}
database-affected = { $count ->
    [one] { $count } fila cambiada
   *[other] { $count } filas cambiadas
}
database-more-rows = { $count } filas más
database-too-much = la cuadrícula está llena; guarde en un archivo para tener el resto
database-cut = { $count ->
    [one] { $count } valor pasó de 64 KB y se cortó
   *[other] { $count } valores pasaron de 64 KB y se cortaron
}
database-save-as = Guardar como
database-saving-rows = Guardando… { $count } filas, { $time }
database-saved = { $file }: { $count } filas guardadas.
database-saved-partial = { $file }: solo las { $count } filas de la cuadrícula. Ejecute de nuevo para guardar todo el resultado.
database-save-failed = No se pudo guardar: { $error }
database-danger-where = ¿Cambiar todas las filas en { $name }? La instrucción no tiene WHERE.
database-danger-drop = ¿Eliminar esto en { $name }?
database-danger-more = { $count ->
    [one] … y { $count } línea más
   *[other] … y { $count } líneas más
}
database-error-closed = El resultado se cerró. Ejecute de nuevo para ver más.
database-error-params = La instrucción tiene parámetros ($1, ?). Cámbielos por valores.
database-error-lost = Se cayó la conexión con el servidor. Intente de nuevo para reconectar.
