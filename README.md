# Klemps

React and TypeScript frontend in `client/`, Actix Web API in `api/`, and PostgreSQL on Supabase. Supabase Auth manages accounts and sessions. The Rust API accesses app data through SQLx.

## Local development

Open the repo in a Codespace or use **Dev Containers: Rebuild and Reopen in Container** in VS Code. For local VS Code, start Docker first. Run the commands below from the repo root.

1. Copy `api/.env.example` to `api/.env`. Set `DATABASE_URL` to your development Supabase project's **Session pooler** URI. Replace the password placeholder with your database password and percent-encode any special characters. Keep `api/.env` out of Git.
2. Download the Supabase CA certificate into `api/supabase-ca.crt`. Add `?sslmode=verify-full&sslrootcert=/absolute/path/to/api/supabase-ca.crt` to the URI, using the certificate's path inside the container.
3. Install the SQLx CLI once, export your settings, and apply the migrations:

   ```sh
   cargo install sqlx-cli --version 0.8.6 --locked --no-default-features --features postgres,rustls
   set -a
   . api/.env
   set +a
   sqlx migrate run --source api/migrations
   The Session pooler supports prepared statements. Run migrations explicitly when the schema changes.
   ```

In the same terminal, run make run-api. In a second terminal, run make run-frontend. The frontend runs at http://localhost:5173, and http://127.0.0.1:3000/api/health returns {"status":"ok"}. If you change the frontend URL, update CORS_ALLOWED_ORIGINS in api/.env.

Checks

```make test-api
make fmt-check-api
make lint-api
```

Run make types to regenerate client/src/api/generated/types.ts after changing Rust API types. CI checks the generated file with make check-types.

### User database tests

Run `make test-api` for the conversion and closed-pool tests. To also exercise the
SQL queries, run `bash api/tests/run-db.sh` from the repository root as a non-root
user with PostgreSQL's `initdb`, `pg_ctl` and `psql` on your PATH. The script starts
a temporary PostgreSQL cluster on a private Unix socket, supplies a minimal
Supabase Auth schema, applies the real migrations and removes the cluster on exit.
It ignores `DATABASE_URL` and needs no Supabase credentials.
