"""Exercise a disposable signed VZ bundle on an otherwise idle Apple silicon Mac."""
import argparse
import http.client
import json
import os
from pathlib import Path
import plistlib
import shutil
import signal
import subprocess
import tarfile
import tempfile
import time

from measure import ROOT, compile_sampler, sample

NGINX = "nginx@sha256:4bd7abff67b3541b9f2ff905196b1f29d204c167c238af6f05f49f2fb061788f"
IMAGE = "marsa-bench:local"
RELEASE = ROOT / "target/release"
IDLE = 30
NULL = subprocess.DEVNULL


def stage(directory, guest, helper):
    app = directory / "Marsa.app"
    contents = app / "Contents"
    resources = contents / "Resources/guest"
    daemon = contents / "MacOS/marsad"
    network = contents / "Helpers/marsa-net-helper"
    for dest in (resources, daemon.parent, network.parent):
        dest.mkdir(parents=True)
    for name in ("Image", "rootfs.img", "guest-manifest.json"):
        shutil.copyfile(guest / name, resources / name)
    shutil.copy2(RELEASE / "marsad", daemon)
    shutil.copy2(helper, network)
    (contents / "Info.plist").write_bytes(plistlib.dumps(dict(
        CFBundleExecutable="marsad", CFBundleVersion="1", CFBundlePackageType="APPL",
        CFBundleIdentifier="io.github.nasraldin.marsa.packaged-runtime-test")))
    sign = ["/usr/bin/codesign", "--force", "--sign", "-", "--timestamp=none"]
    if subprocess.call(["/usr/bin/codesign", "--verify", "--strict", network], stderr=NULL):
        subprocess.run([*sign, network], check=True)
    subprocess.run([*sign, "--entitlements", ROOT / "spikes/vz-boot/entitlement.plist", app], check=True)
    subprocess.run(["/usr/bin/codesign", "--verify", "--deep", "--strict", app], check=True)
    return daemon


def project(directory, guest):
    context = directory / "build"
    context.mkdir()
    with tarfile.open(guest / "image-rootfs.tar") as archive:
        for path in ("bin/busybox", "lib/ld-musl-aarch64.so.1"):
            member = archive.getmember("./" + path)
            if not member.isfile() or member.size > 8 << 20:
                raise ValueError("unexpected build input")
            (context / Path(path).name).write_bytes(archive.extractfile(member).read())
    (context / "Dockerfile").write_text(
        "FROM scratch\nCOPY --chmod=755 busybox /bin/busybox\n"
        "COPY --chmod=755 ld-musl-aarch64.so.1 /lib/ld-musl-aarch64.so.1\n")
    compose = directory / "compose.json"
    compose.write_text(json.dumps({"services": {
        "web": {"image": NGINX, "ports": ["127.0.0.1::80"]},
        "client": {"image": IMAGE, "command": ["/bin/busybox", "sleep", "86400"]},
    }}))
    return context, ["compose", "-p", "marsa-bench", "-f", str(compose)]


def workers(parent):
    data = subprocess.check_output(["/bin/ps", "-axo", "pid=,ppid=,comm="], timeout=5)
    vm, helper = set(), set()
    for line in data.splitlines():
        pid, ppid, path = line.split(None, 2)
        if path.endswith(b"/com.apple.Virtualization.VirtualMachine"):
            vm.add(int(pid))
        if int(ppid) == parent and path.endswith(b"/marsa-net-helper"):
            helper.add(int(pid))
    return vm, helper


def stop(proc):
    if proc and proc.poll() is None:
        proc.terminate()
        try:
            proc.wait(35)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait()
            raise


def require(condition, reason):
    if not condition:
        raise RuntimeError(reason)


def run(directory, duration):
    guest = Path(os.environ["MARSA_VZ_GUEST_DIR"]).resolve()
    cli = Path(os.environ["MARSA_TEST_DOCKER"]).resolve()
    daemon = stage(directory, guest, Path(os.environ["MARSA_VZ_NETWORK_HELPER"]))
    context, compose = project(directory, guest)
    home = directory / "home"
    private = home / ".marsa"
    config = home / ".docker"
    for path in (home, private, config):
        path.mkdir(mode=0o700)
    settings = private / "config.toml"
    settings.write_text(f"""schema_version = 1
[vm]
cpus = 2
memory = 2147483648
idle_stop = true
idle_timeout = {IDLE}
[disk]
data_size_limit = 4294967296
[network]
mode = "userspace"
[ui]
setup_complete = true
""")
    settings.chmod(0o600)
    plugins = cli.parent / "cli-plugins"
    for plugin in ("docker-buildx", "docker-compose"):
        require((plugins / plugin).is_file(), "missing pinned CLI plugin")
    (config / "config.json").write_text(json.dumps({"cliPluginsExtraDirs": [str(plugins)]}))
    sock = private / "run/docker.sock"
    env = dict(HOME=str(home), PATH=f"{cli.parent}:/usr/bin:/bin:/usr/sbin:/sbin",
               LIMA_HOME=str(home / ".lima"), TMPDIR=str(directory) + "/",
               DOCKER_CONFIG=str(config), LC_ALL="C")
    host = f"unix://{sock}"
    docker_env = dict(env, DOCKER_HOST=host)
    args = [cli, "--config", config, "--host", host]
    start = time.monotonic()
    previous, _ = workers(None)
    gui = follow = None
    def launch():
        return subprocess.Popen([daemon], env=env, cwd=home, stdout=NULL, stderr=NULL)

    def connected():
        # In this home only the GUI uses the management socket. lsof lists
        # the listener once and each accepted stream under the same pathname.
        listing = subprocess.run(["/usr/sbin/lsof", "-nP", "-a", "-p", str(service.pid),
                                  "-U", "-Fn"], timeout=5, text=True, capture_output=True)
        return listing.stdout.splitlines().count("n" + str(private / "run/marsad.sock")) > 1

    service = launch()

    def event(phase, **fields):
        print(json.dumps(dict(t=round(time.monotonic() - start, 4), phase=phase, **fields)), flush=True)

    def docker(*params, timeout=120):
        require(service.poll() is None and sock.is_socket(), "lost private daemon")
        return subprocess.check_output([*args, *params], env=docker_env, cwd=directory,
                                       timeout=timeout, stderr=NULL).decode().strip()

    def record(phase, running=True):
        require(service.poll() is None, "daemon exited")
        data = {"daemon": sample(service.pid)}
        if gui:
            require(gui.poll() is None, "GUI exited")
            data["gui"] = sample(gui.pid)
        vm, helper = workers(service.pid)
        vm -= previous
        if running:
            require(len(vm) == len(helper) == 1, "ambiguous VZ or helper ownership")
            data.update(vz=sample(vm.pop()), helper=sample(helper.pop()))
        else:
            require(not vm and not helper, "unexpected active worker")
        require(all(data.values()), "process counters unavailable")
        event(phase, **data)

    try:
        for _ in range(200):
            require(service.poll() is None, "daemon startup failed")
            if sock.is_socket():
                break
            time.sleep(0.05)
        record("passive", False)
        for phase in ("cold", "warm"):
            then = time.monotonic()
            version = docker("version", "--format", "{{.Server.Version}} {{.Server.Os}} {{.Server.Arch}}")
            require(version == "29.10.2 linux arm64", "unexpected managed engine version")
            event(phase, seconds=time.monotonic() - then)
        record("ready")
        docker("buildx", "build", "--load", "--label", "marsa.bench=true", "-t", IMAGE, str(context))
        event("built")
        docker("pull", NGINX, timeout=240)
        event("pulled")
        docker("run", "-d", "--name", "steady", "--log-opt", "max-size=1m", "--log-opt",
               "max-file=2", "-v", "marker:/work", IMAGE, "/bin/busybox", "sh", "-c",
               "echo live > /work/token; while :; do echo tick; /bin/busybox sleep 1; done")
        follow = subprocess.Popen([*args, "logs", "-f", "steady"], env=docker_env,
                                  cwd=home, stdout=NULL, stderr=NULL)
        for i in range(3):
            require(not os.path.lexists("/var/run/docker.sock"), "system Docker endpoint present")
            opened = time.monotonic()
            gui = subprocess.Popen([RELEASE / "marsa-gui"], env=env, cwd=home, stdout=NULL, stderr=NULL)
            while not connected():
                require(gui.poll() is None and time.monotonic() - opened < 12, "GUI did not connect")
                time.sleep(0.05)
            event("gui-connected", seconds=time.monotonic() - opened)
            time.sleep(2)
            record("gui-start")
            if i < 2:
                stop(gui)
        deadline = time.time() + duration
        cycle = 0
        network = None
        while True:
            cycle += 1
            docker(*compose, "up", "-d", "--pull", "never")
            address = docker(*compose, "port", "web", "80")
            require(address.startswith("127.0.0.1:"), "unexpected port mapping")
            for attempt in range(40):
                conn = http.client.HTTPConnection("127.0.0.1", int(address.split(":")[1]), timeout=2)
                try:
                    conn.request("GET", "/")
                    if b"Welcome to nginx" in conn.getresponse().read(8192):
                        break
                except (OSError, http.client.HTTPException):
                    pass
                finally:
                    conn.close()
                time.sleep(0.25)
            else:
                raise RuntimeError("forwarded HTTP unavailable")
            require("Welcome to nginx" in docker(*compose, "exec", "-T", "client", "/bin/busybox",
                                                  "wget", "-qO-", "http://web"), "Compose DNS failed")
            record("compose")
            docker(*compose, "down", "--timeout", "3")
            if cycle % 12 == 0:
                docker("pull", NGINX, timeout=240)
            docker("image", "prune", "-f", "--filter", "label=marsa.bench=true")
            require(follow.poll() is None and "tick" in docker("logs", "--tail", "2", "steady"),
                    "log stream stopped")
            record("steady")
            if time.time() >= deadline:
                break
            for _ in range(10):
                wall, mono = time.time(), time.monotonic()
                time.sleep(min(30, max(0, deadline - wall)))
                gap = time.time() - wall - (time.monotonic() - mono)
                current = subprocess.check_output(["/usr/sbin/scutil", "--nwi"], timeout=5)
                event("interval", clock_gap_s=round(gap, 3),
                      network_change=network is not None and current != network)
                network = current
                record("watch")
                if time.time() >= deadline:
                    break
        stop(follow)
        docker("rm", "-f", "steady")
        marker = docker("run", "--rm", "-v", "marker:/work:ro", IMAGE, "/bin/busybox", "cat", "/work/token")
        require(marker == "live", "volume marker lost")
        docker("volume", "rm", "marker")
        record("empty")
        for _ in range((IDLE + 35) * 2):
            vm, helper = workers(service.pid)
            if not (vm - previous or helper):
                break
            time.sleep(0.5)
        record("idle-stop", False)
        require(connected(), "GUI lost its subscription")
        stop(service)
        restart = time.monotonic()
        service = launch()
        while not connected():
            require(service.poll() is None and gui.poll() is None and time.monotonic() - restart < 25,
                    "GUI did not reconnect to its replacement daemon")
            time.sleep(0.1)
        event("reconnected", seconds=time.monotonic() - restart)
        time.sleep(2)
        record("passive-reconnect", False)
        event("finished", cycles=cycle, requested_seconds=duration)
    finally:
        try:
            stop(follow)
        finally:
            try:
                stop(gui)
            finally:
                stop(service)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--seconds", type=int, default=72 * 3600)
    opts = parser.parse_args()
    require(os.geteuid() != 0 and opts.seconds > 0, "run as a regular user with positive duration")
    require(shutil.disk_usage("/private/tmp").free > 10 << 30, "insufficient free space")
    require(not os.path.lexists("/var/run/docker.sock"), "system Docker endpoint present")
    signal.signal(signal.SIGTERM, lambda *_: signal.raise_signal(signal.SIGINT))
    compile_sampler()
    with tempfile.TemporaryDirectory(dir="/private/tmp") as root:
        run(Path(root), opts.seconds)
