from rust:latest as build

RUN rustup target add wasm32-unknown-unknown
RUN cargo install trunk wasm-bindgen-cli

WORKDIR /usr/src/make_mosaic
COPY . .

RUN cd frontend && trunk build --release
RUN cd backend && cargo build --release

FROM ubuntu:latest

RUN apt-get update -y && apt-get upgrade -y && apt-get install libssl-dev -y

COPY --from=build /usr/src/make_mosaic/backend/target/release/backend /usr/local/bin/backend
COPY --from=build /usr/src/make_mosaic/frontend/www /usr/local/bin/www

WORKDIR /usr/local/bin

CMD ["/usr/local/bin/backend"]
