FROM alpine
RUN apk add cargo
COPY . /app
WORKDIR /app
RUN ln -sf ./libpdfium.so /usr/lib/libpdfium.so
RUN cargo build --release
RUN ln -sf /app/target/release/dmcnv /usr/bin/dmcnv
WORKDIR /pwd


