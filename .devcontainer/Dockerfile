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