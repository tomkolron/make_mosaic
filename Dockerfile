from rust:latest as build

RUN rustup target add wasm32-unknown-unknown
RUN cargo install trunk

WORKDIR /usr/src/make_mosaic
COPY . .

RUN cd frontend && trunk build --release
RUN cargo build --release

FROM ubuntu:latest

RUN apt-get update -y && apt-get upgrade -y && apt-get install libssl-dev -y && apt-get install sqlite3 -y

COPY --from=build /usr/src/make_mosaic/target/release/backend /usr/local/bin/backend
COPY --from=build /usr/src/make_mosaic/backend/db.db /usr/local/bin/db.db
COPY --from=build /usr/src/make_mosaic/frontend/www /usr/local/bin/www

WORKDIR /usr/local/bin

CMD ["backend"]
