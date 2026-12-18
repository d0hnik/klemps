#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

# Use a private Unix socket only. Never connect to the application's database.
unset DATABASE_URL PGHOSTADDR PGSERVICE PGOPTIONS
export KLEMPS_TEST_SOCKET
KLEMPS_TEST_SOCKET=$(mktemp -d /tmp/klemps-db.XXXXXXXX)
data="$KLEMPS_TEST_SOCKET/data"
cleanup() {
    if [[ -f "$data/postmaster.pid" ]]; then
        pg_ctl -D "$data" -m fast -w stop || return 1
    fi
    rm -rf -- "$KLEMPS_TEST_SOCKET"
}
trap cleanup EXIT

initdb -D "$data" -U klemps_test --auth-local=trust --auth-host=reject --no-locale -E UTF8 >/dev/null
pg_ctl -D "$data" -l "$KLEMPS_TEST_SOCKET/server.log" \
    -o "-h '' -k $KLEMPS_TEST_SOCKET -p 5432" -w start

psql_test() {
    psql -X -q -v ON_ERROR_STOP=1 -h "$KLEMPS_TEST_SOCKET" -p 5432 -U klemps_test -d postgres "$@"
}

# Only the Supabase objects referenced by the application migrations.
psql_test <<'SQL'
CREATE ROLE anon;
CREATE ROLE authenticated;
CREATE SCHEMA auth;
CREATE TABLE auth.users (id UUID PRIMARY KEY, is_anonymous BOOLEAN NOT NULL);
SQL
for migration in migrations/*.up.sql; do
    psql_test -f "$migration"
done

cargo test --locked --test user_db -- --ignored
