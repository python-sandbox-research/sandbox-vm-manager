ARG DEBIAN_IMAGE
ARG PYTHON_IMAGE

FROM ${PYTHON_IMAGE} AS rootfs
RUN apt-get update \
    && apt-get install -y --no-install-recommends busybox-static \
    && rm -rf /var/lib/apt/lists/*
COPY --chmod=755 build/guest/init/main.py /sbin/init
COPY build/guest/check/main.py /opt/sandbox/check/main.py
COPY build/guest/runner/ /opt/sandbox/runner/
RUN mv /opt/sandbox/runner "$(python3 -I -c 'import sysconfig; print(sysconfig.get_path("purelib"))')/runner"

FROM --platform=$BUILDPLATFORM ${DEBIAN_IMAGE} AS pack
RUN apt-get update \
    && apt-get install -y --no-install-recommends e2fsprogs \
    && rm -rf /var/lib/apt/lists/*
COPY --from=rootfs / /rootfs/
ARG INPUTS_SHA256
RUN set -eu; \
    mkdir /artifacts; \
    cd /artifacts; \
    truncate -s 512M rootfs.ext4; \
    mkfs.ext4 -q -F -d /rootfs rootfs.ext4; \
    resize2fs -M rootfs.ext4; \
    e2fsck -fn rootfs.ext4; \
    printf '%s\n' "$INPUTS_SHA256" > inputs.sha256; \
    sha256sum rootfs.ext4 inputs.sha256 > SHA256SUMS

FROM scratch
COPY --from=pack /artifacts /artifacts
