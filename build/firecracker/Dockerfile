ARG DEBIAN_IMAGE
FROM --platform=$BUILDPLATFORM ${DEBIAN_IMAGE} AS download

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

ARG TARGETARCH
ARG FIRECRACKER_VERSION
ARG FIRECRACKER_RELEASE_BASE_URL
ARG FIRECRACKER_SHA256_ARM64
ARG FIRECRACKER_SHA256_AMD64
RUN set -eu; \
    case "$TARGETARCH" in \
      arm64) arch=aarch64; checksum="$FIRECRACKER_SHA256_ARM64" ;; \
      amd64) arch=x86_64; checksum="$FIRECRACKER_SHA256_AMD64" ;; \
      *) echo "Unsupported architecture: $TARGETARCH" >&2; exit 1 ;; \
    esac; \
    release="v${FIRECRACKER_VERSION}"; \
    curl -fsSL --retry 3 "${FIRECRACKER_RELEASE_BASE_URL}/${release}/firecracker-${release}-${arch}.tgz" -o /tmp/firecracker.tgz; \
    echo "$checksum  /tmp/firecracker.tgz" | sha256sum -c -; \
    tar -xzf /tmp/firecracker.tgz -C /tmp; \
    install -m 755 "/tmp/release-${release}-${arch}/firecracker-${release}-${arch}" /usr/local/bin/firecracker; \
    install -m 755 "/tmp/release-${release}-${arch}/jailer-${release}-${arch}" /usr/local/bin/jailer; \
    mkdir -p /usr/share/doc/firecracker; \
    cp "/tmp/release-${release}-${arch}/LICENSE" "/tmp/release-${release}-${arch}/NOTICE" /usr/share/doc/firecracker/

FROM ${DEBIAN_IMAGE}
COPY --from=download /usr/local/bin/ /usr/local/bin/
COPY --from=download /usr/share/doc/firecracker /usr/share/doc/firecracker
CMD ["firecracker", "--version"]
