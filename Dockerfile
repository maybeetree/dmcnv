FROM alpine
RUN apk add cargo
#COPY . /app
#WORKDIR /app
#RUN cargo build --release
COPY ./target/release/dmcnv /usr/bin/dmcnv
COPY ./libpdfium.so /usr/lib/libpdfium.so
WORKDIR /pwd


