ARG DEBIAN_IMAGE
FROM --platform=$BUILDPLATFORM ${DEBIAN_IMAGE} AS kernel
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
ARG TARGETARCH
ARG KERNEL_VERSION
ARG KERNEL_BASE_URL
ARG KERNEL_SHA256
RUN set -eu; \
    case "$TARGETARCH" in arm64) arch=aarch64 ;; amd64) arch=x86_64 ;; *) exit 1 ;; esac; \
    mkdir /artifacts; \
    curl -fsSL --retry 3 "$KERNEL_BASE_URL/$arch/vmlinux-$KERNEL_VERSION" -o /artifacts/vmlinux; \
    cd /artifacts; \
    echo "$KERNEL_SHA256  vmlinux" > SHA256SUMS; \
    sha256sum -c SHA256SUMS

FROM scratch
COPY --from=kernel /artifacts /artifacts
