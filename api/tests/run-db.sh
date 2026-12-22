#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

export LC_ALL=C
unset DATABASE_URL PGHOSTADDR PGSERVICE PGOPTIONS

export KLEMPS_TEST_SOCKET
KLEMPS_TEST_SOCKET=$(mktemp -d /tmp/klemps-db.XXXXXXXX)
data="$KLEMPS_TEST_SOCKET/data"

pg_run() {
    if [[ $EUID -eq 0 ]]; then
        runuser -u postgres -- "$@"
    else
        "$@"
    fi
}

cleanup() {
    if [[ -f "$data/postmaster.pid" ]]; then
        pg_run pg_ctl -D "$data" -m fast -w stop || return 1
    fi

    rm -rf -- "$KLEMPS_TEST_SOCKET"
}

trap cleanup EXIT

if [[ $EUID -eq 0 ]]; then
    chown postgres:postgres "$KLEMPS_TEST_SOCKET"
fi

pg_run initdb -D "$data" -U klemps_test \
    --auth-local=trust --auth-host=reject \
    --no-locale -E UTF8 >/dev/null

pg_run pg_ctl -D "$data" \
    -l "$KLEMPS_TEST_SOCKET/server.log" \
    -o "-h '' -k $KLEMPS_TEST_SOCKET -p 5432" -w start

psql_test() {
    psql -X -q -v ON_ERROR_STOP=1 \
        -h "$KLEMPS_TEST_SOCKET" \
        -p 5432 -U klemps_test -d postgres "$@"
}

# Roles are cluster-wide; each SQLx test database inherits template1.
psql_test -d template1 <<'SQL'
CREATE ROLE anon;
CREATE ROLE authenticated;
CREATE SCHEMA auth;
CREATE TABLE auth.users (id UUID PRIMARY KEY, is_anonymous BOOLEAN NOT NULL);
SQL

# SQLx creates a database for each test and applies the application migrations.
export DATABASE_URL="postgresql://klemps_test@localhost/postgres?host=$KLEMPS_TEST_SOCKET"
cargo test --locked --test user_db --test services -- --ignored
