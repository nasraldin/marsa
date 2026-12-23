FROM docker.io/library/alpine:3.25.1@sha256:deacde40308b959536d03736c06b3d40e090189155a25fe244ec5c606cf9dc2e AS inputs

COPY build-inputs.sh /usr/local/lib/marsa/build-inputs.sh
COPY rootfs/ /usr/local/lib/marsa/rootfs/
RUN set -eu; \
    recipe=/usr/local/lib/marsa/rootfs; \
    branch=$(cut -d . -f 1,2 /etc/alpine-release); \
    architecture=$(apk --print-arch); \
    apks=$(mktemp -d); \
    /bin/sh "$recipe/fetch-packages.sh" \
        "https://dl-cdn.alpinelinux.org/alpine/v$branch/main/$architecture" \
        "$recipe/builder/$architecture.sha256" "$apks"; \
    apk --cache=no --network=no --repositories-file /dev/null --logfile=no \
        --scripts=no --force-non-repository add "$apks"/*.apk; \
    rm -rf -- "$apks"
USER 65532:65532
ENTRYPOINT ["/bin/sh", "/usr/local/lib/marsa/build-inputs.sh"]

# Export only target headers. Host SDK headers cannot describe the Linux musl ABI.
FROM inputs AS headers
COPY image/builder/headers-aarch64.sha256 /tmp/headers.sha256
RUN set -eu; \
    branch=$(cut -d . -f 1,2 /etc/alpine-release); \
    mkdir /tmp/apks /tmp/sysroot; \
    /bin/sh /usr/local/lib/marsa/rootfs/fetch-packages.sh \
        "https://dl-cdn.alpinelinux.org/alpine/v$branch/main/aarch64" \
        /tmp/headers.sha256 /tmp/apks; \
    for archive in /tmp/apks/*.apk; do \
        tar -xzf "$archive" -C /tmp/sysroot usr/include; \
    done

FROM scratch AS sysroot
COPY --from=headers /tmp/sysroot/usr/include /usr/include

FROM inputs AS image
USER 0:0
COPY image/ /usr/local/lib/marsa/image/
RUN set -eu; \
    recipe=/usr/local/lib/marsa; \
    branch=$(cut -d . -f 1,2 /etc/alpine-release); \
    architecture=$(apk --print-arch); \
    apks=$(mktemp -d); \
    for repository in main community; do \
        /bin/sh "$recipe/rootfs/fetch-packages.sh" \
            "https://dl-cdn.alpinelinux.org/alpine/v$branch/$repository/$architecture" \
            "$recipe/image/builder/$repository/$architecture.sha256" "$apks"; \
    done; \
    apk --cache=no --network=no --repositories-file /dev/null --logfile=no \
        --scripts=no --force-non-repository add "$apks"/*.apk; \
    rm -rf -- "$apks"
USER 65532:65532
ENTRYPOINT ["/bin/sh", "/usr/local/lib/marsa/image/build.sh"]
