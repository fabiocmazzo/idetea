#!/bin/sh
# Sobe (ou derruba) os servidores dos testes marcados com `ignore`, em contêineres que só esta máquina alcança.
#   crates/tea-db-host/tests/servers.sh up
#   cargo test -p tea-db-host -- --include-ignored --test-threads 1
#   crates/tea-db-host/tests/servers.sh down
set -eu
dir="${TMPDIR:-/tmp}/idetea-db-test"
names="idetea-test-pg idetea-test-my idetea-test-maria"

down() {
    # shellcheck disable=SC2086
    docker rm -f $names >/dev/null 2>&1 || true
    rm -rf "$dir"
}

case "${1:-}" in
down) down ;;
up)
    down
    mkdir -p "$dir"
    cd "$dir"
    # Uma autoridade só destes testes, e um certificado que vale para `localhost` (e não para `127.0.0.1`).
    openssl req -x509 -newkey rsa:2048 -nodes -days 30 -subj "/CN=IDE TEA test CA" -keyout ca.key -out ca.pem 2>/dev/null
    openssl req -newkey rsa:2048 -nodes -subj "/CN=localhost" -keyout server.key -out server.csr 2>/dev/null
    printf 'subjectAltName=DNS:localhost\nextendedKeyUsage=serverAuth\n' >ext.cnf
    openssl x509 -req -days 30 -in server.csr -CA ca.pem -CAkey ca.key -CAcreateserial -extfile ext.cnf -out server.pem 2>/dev/null
    # As chaves são de teste e a pasta some no `down`; cada servidor roda com um usuário diferente.
    chmod 644 server.key
    run="docker run -d --memory 768m -v $dir:/certs:ro"
    my="--ssl-ca=/certs/ca.pem --ssl-cert=/certs/server.pem --ssl-key=/certs/server.key"
    # O PostgreSQL recusa uma chave que outros possam ler.
    $run --name idetea-test-pg -e POSTGRES_PASSWORD=proto -p 127.0.0.1:55432:5432 --entrypoint sh postgres:16-alpine -c \
        'cp /certs/server.* /tmp/ && chown postgres /tmp/server.key && chmod 600 /tmp/server.key &&
         exec docker-entrypoint.sh postgres -c ssl=on -c ssl_cert_file=/tmp/server.pem -c ssl_key_file=/tmp/server.key' >/dev/null
    # shellcheck disable=SC2086
    $run --name idetea-test-my -e MYSQL_ROOT_PASSWORD=proto -e MYSQL_DATABASE=loja -p 127.0.0.1:53306:3306 mysql:8.4 $my >/dev/null
    # shellcheck disable=SC2086
    $run --name idetea-test-maria -e MARIADB_ROOT_PASSWORD=proto -e MARIADB_DATABASE=loja -p 127.0.0.1:53307:3306 mariadb:11.4 $my >/dev/null
    # Pela rede do contêiner: o servidor temporário da inicialização só atende no socket.
    i=0
    until docker exec idetea-test-pg pg_isready -q -h 127.0.0.1 -U postgres &&
        docker exec idetea-test-my mysqladmin ping -s -h 127.0.0.1 -uroot -pproto >/dev/null 2>&1 &&
        docker exec idetea-test-maria mariadb-admin ping -s -h 127.0.0.1 -uroot -pproto >/dev/null 2>&1; do
        i=$((i + 1))
        [ "$i" -lt 120 ] || { echo "os servidores não subiram" >&2; exit 1; }
        sleep 1
    done
    ;;
*) echo "uso: $0 up|down" >&2; exit 2 ;;
esac
