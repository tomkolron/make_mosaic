FROM rust:latest

WORKDIR /usr/src/frontend

COPY . .

RUN rustup target add wasm32-unknown-unknown&&cargo install trunk

CMD trunk serve --release
