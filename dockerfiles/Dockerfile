FROM docker.io/rust:1-slim-bookworm AS build

ARG pkg=malexpert-api
ARG MALEXP_BASE_URL
ENV MALEXP_BASE_URL=$MALEXP_BASE_URL

WORKDIR /build

COPY . .

RUN --mount=type=cache,target=/build/target \
    --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    set -eux; \
    cargo build --release; \
    objcopy --compress-debug-sections target/release/$pkg ./main

FROM docker.io/debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates openssl \
    && update-ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=build /build/main ./

COPY --from=build /build/Rocket.tom[l] ./Rocket.toml
COPY --from=build /build/stati[c] ./static
COPY --from=build /build/template[s] ./templates
COPY --from=build /build/dockerfiles/entrypoint.sh /entrypoint.sh

RUN chmod +x /entrypoint.sh

ENV ROCKET_ADDRESS=0.0.0.0
ENV ROCKET_PORT=8000

ENTRYPOINT ["/entrypoint.sh"]
CMD ["./main"]
