# Image hbbs/hbbr bản Softdreams, build thẳng từ mã nguồn của fork.
# Build từ thư mục gốc repo: docker build -f softdreams/Dockerfile .
FROM rust:1-bookworm AS build
WORKDIR /src
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --bin hbbs --bin hbbr \
 && cp target/release/hbbs target/release/hbbr /usr/local/bin/

FROM debian:bookworm-slim
COPY --from=build /usr/local/bin/hbbs /usr/local/bin/hbbr /usr/bin/
# hbbs/hbbr đọc và tạo khóa id_ed25519 trong thư mục làm việc.
WORKDIR /data
VOLUME /data
EXPOSE 21115 21116 21116/udp 21117
