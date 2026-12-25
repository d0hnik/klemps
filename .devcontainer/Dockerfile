FROM node:24-bookworm AS node

FROM rust:1.95.0-bookworm

COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules /usr/local/lib/node_modules

RUN ln -s /usr/local/lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
    && ln -s /usr/local/lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx \
    && node --version \
    && npm --version \
    && rustc --version \
    && cargo --version \
    && make --version

RUN rustup component add rust-analyzer clippy rustfmt rust-src \
    && rust-analyzer --version \
    && cargo clippy --version \
    && cargo fmt --version

RUN cargo install --root /usr/local typeshare-cli --version 1.13.4 --locked

RUN npm install -g @openai/codex \
    && codex --version

    # Install Starship
RUN curl -fsSL https://starship.rs/install.sh | sh -s -- -y \
    && echo 'eval "$(starship init bash)"' >> /root/.bashrc

# Configure Starship
COPY starship.toml /root/.config/starship.toml

RUN apt-get update \
    && apt-get install -y --no-install-recommends postgresql \
    && rm -rf /var/lib/apt/lists/*


RUN ln -s /usr/lib/postgresql/*/bin/initdb /usr/local/bin/initdb \
    && ln -s /usr/lib/postgresql/*/bin/pg_ctl /usr/local/bin/pg_ctl