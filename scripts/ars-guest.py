"""Run the CP6 invited-seat test with its base-only guest on a Unix peer.

On the guest, build the isocosm-genet test binary with cargo test --no-run.
On the host set ISOCOSM_TEST_ARS_GUEST_SSH to the peer's SSH name and
ISOCOSM_TEST_ARS_GUEST_EXE to the test executable on that peer. Set
ISOCOSM_TEST_ARS_BASE to the peer's packs/ars5 directory. Then run
cargo test -p isocosm-genet invited_seat_plays_selected_book -- --nocapture
on the host. All peer paths are absolute or relative to its home directory.
For a Unix host and local guest, set EXE and BASE as above (local paths),
then run python scripts/ars-guest.py --host PEER PATH_TO_HOST_TEST_BINARY.
Both checkouts must contain this script. Only the handoff and the child
test result use SSH. Views, resources and actions use the real transport.
"""

import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import sys


def guest(packet):
    import socket
    import tempfile

    source = Path(packet["base"]).resolve(strict=True)
    binary = Path(packet["exe"]).resolve(strict=True)
    if source.name != "ars5" or not source.is_dir() or not binary.is_file():
        raise ValueError("expected the base Ars pack and a built guest test")
    scratch = Path.home() / "Code/testing/isocosm"
    scratch.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="ars-seat-", dir=scratch) as directory:
        root = Path(directory)
        rules = root / "packs/ars5"
        rules.mkdir(parents=True)
        size = 0
        for item in source.iterdir():
            size += item.stat().st_size
            if item.is_symlink() or not item.is_file() or size > 1024 * 1024:
                raise ValueError("unexpected base pack layout")
            (rules / item.name).write_bytes(item.read_bytes())
        install = root / binary.name
        os.link(binary, install)
        handoff = root / "handoff"
        handoff.mkdir()
        for name, text in packet["files"].items():
            if name not in ("resource-probes.json", "table.card.json") and not re.fullmatch(
                    r"guest-[0-9a-f]{64}\.invitation\.json", name):
                raise ValueError("invalid handoff filename")
            (handoff / name).write_text(text, encoding="utf-8")
        print(f"CP6 guest: {socket.gethostname()}, base pack only ({size} bytes)", flush=True)
        result = subprocess.run(
            [install, "--ignored", "--exact",
             "family_guest::tests::ars::covenants_guest_process", "--nocapture"],
            env={**os.environ, "ISOCOSM_TEST_ARS_GUEST_HANDOFF": str(handoff)},
            cwd=root, stdout=subprocess.PIPE, text=True, timeout=55, check=True,
        )
        print(result.stdout, flush=True)
        if "1 passed; 0 failed" not in result.stdout:
            raise RuntimeError("guest binary did not execute the requested test")


def ssh(peer, command):
    return ["ssh", "-T", "-o", "BatchMode=yes", "-o", "StrictHostKeyChecking=yes",
            "--", peer, command]


def local_install(files):
    return {"exe": os.environ["ISOCOSM_TEST_ARS_GUEST_EXE"],
            "base": os.environ["ISOCOSM_TEST_ARS_BASE"], "files": files}


def hosted(peer, binary):
    test = "family_guest::tests::ars::invited_seat_plays_selected_book_content_without_a_pack_download"
    command = f"ISOCOSM_TEST_ARS_GUEST_SSH=- {shlex.quote(binary)} --exact {test} --nocapture"
    with subprocess.Popen(ssh(peer, command), text=True, stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE) as host:
        ran = False
        for line in host.stdout:
            if "CP6-HANDOFF " in line:
                if ran:
                    raise RuntimeError("duplicate guest request")
                guest(local_install(json.loads(line.partition("CP6-HANDOFF ")[2])))
                print("guest passed", file=host.stdin, flush=True)
                ran = True
            else:
                print(line, end="", flush=True)
        if host.wait() or not ran:
            raise RuntimeError("remote host did not complete the CP6 test")


def launch(peer, folder, test):
    import inspect

    handoff = Path(folder)
    invitation, = handoff.glob("guest-*.invitation.json")
    if not re.fullmatch(r"guest-[0-9a-f]{64}\.invitation\.json", invitation.name):
        raise ValueError("expected the ordinary seat's full device id")
    if test != "family_guest::tests::ars::covenants_guest_process":
        raise ValueError("unexpected test")
    files = {p.name: p.read_text(encoding="utf-8") for p in (
        invitation, handoff / "table.card.json", handoff / "resource-probes.json",
    )}
    if peer == "-":
        print("CP6-HANDOFF", json.dumps(files), flush=True)
        if sys.stdin.readline().strip() != "guest passed":
            raise RuntimeError("local guest did not finish")
        return
    runner = "from pathlib import Path\nimport json, os, re, subprocess, sys\n"
    runner += inspect.getsource(guest) + "\nguest(json.load(sys.stdin))\n"
    result = subprocess.run(ssh(peer, "python3 -c " + shlex.quote(runner)),
                            input=json.dumps(local_install(files)).encode())
    if result.returncode:
        raise RuntimeError(f"guest exited with {result.returncode}")


if __name__ == "__main__":
    if sys.argv[1:2] == ["--host"]:
        hosted(*sys.argv[2:])
    else:
        launch(*sys.argv[1:])
