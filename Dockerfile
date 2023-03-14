FROM rustlang/rust:nightly

WORKDIR /frontend

COPY . .

ENV CARGO_REGISTRIES_CRATES_IO_PROTOCOL=sparse
RUN rustup target add wasm32-unknown-unknown&&cargo install trunk&&trunk build --release

EXPOSE 8080

CMD trunk serve
