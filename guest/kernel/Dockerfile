FROM docker.io/library/alpine:3.25.1@sha256:deacde40308b959536d03736c06b3d40e090189155a25fe244ec5c606cf9dc2e

RUN apk add --no-cache \
    apparmor=4.1.8-r0 \
    binutils=2.45.1-r1 \
    gcc=15.2.0-r9 \
    make=4.4.1-r4 \
    musl-dev=1.2.6-r7 \
    bison=3.8.2-r3 \
    coreutils=9.11-r3 \
    findutils=4.11.0-r2 \
    flex=2.6.4-r8 \
    bc=1.08.2-r1 \
    openssl-dev=3.5.10-r0 \
    perl=5.44.0-r0

COPY build.sh config /usr/local/lib/marsa/
USER 65532:65532
ENTRYPOINT ["/bin/sh", "/usr/local/lib/marsa/build.sh"]
