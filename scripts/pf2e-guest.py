"""Run a saved Pathfinder encounter on two test installations, then rejoin.

Build isocosm-genet tests on both machines. On the Unix host prepare a fresh
trial directory with pf2e_table --combat output named seed.family. Put the
matching packs/pf2e-srd beside the host executable when the source tree
is absent. Run:

  python scripts/pf2e-guest.py HOST HOST_BINARY HOST_TRIAL GUEST_BINARY

The guest runs here or on another Unix machine via --guest PEER. Paths on
SSH peers are absolute or relative to the account's home. The controller
only relays the signed invitation, table card and completion signals. The
player learns the board and the strike result through the session itself.
"""

import argparse
import inspect
import json
import os
from pathlib import Path
import re
import shlex
import socket
import subprocess
import sys
import tempfile


def ssh(peer, command):
    return ["ssh", "-T", "-o", "BatchMode=yes", "-o", "StrictHostKeyChecking=yes",
            "--", peer, command]


def player(binary, test):
    scratch = Path.home() / "Code/testing/isocosm"
    scratch.mkdir(parents=True, exist_ok=True)
    binary = Path(binary).resolve(strict=True)
    with tempfile.TemporaryDirectory(dir=scratch, prefix="pf2e-seat-") as temp:
        handoff = Path(temp) / "handoff"
        handoff.mkdir()
        for round_no in range(2):
            packet = sys.stdin.readline()
            if not packet:
                return  # host failed before offering the seat
            files = json.loads(packet)
            if (len(files) != 2 or "table.card.json" not in files or
                    not any(re.fullmatch(r"guest-[0-9a-f]{64}\.invitation\.json", name)
                            for name in files)):
                raise ValueError("expected just one ordinary invitation and card")
            for name, text in files.items():
                (handoff / name).write_text(text, encoding="utf-8")
            env = {**os.environ, "ISOCOSM_PF2E_TRIAL_DIR": temp,
                   "ISOCOSM_PF2E_REJOIN": str(round_no)}
            result = subprocess.run([binary, "--ignored", "--exact", test, "--nocapture"],
                                    cwd=temp, env=env, timeout=80, check=True,
                                    stdout=subprocess.PIPE, text=True)
            print(socket.gethostname(), result.stdout, flush=True)
            if "1 passed; 0 failed" not in result.stdout:
                raise RuntimeError("missing ordinary seat test")
            print("PF2E-PASSED", flush=True)


def run(args):
    prefix = "family_guest::tests::encounter::fleet::"
    command = ("ISOCOSM_PF2E_TRIAL_DIR=" + shlex.quote(args.trial) + " " +
               shlex.join([args.host_exe, "--ignored", "--exact", prefix + "host", "--nocapture"]))
    run_player = ("from pathlib import Path\n"
                  "import json,os,re,socket,subprocess,sys,tempfile\n" +
                  inspect.getsource(player) + "\nplayer(*sys.argv[1:])\n")
    cmd = ["python3" if args.guest else sys.executable, "-u", "-c", run_player,
           args.player_exe, prefix + "player"]
    if args.guest:
        cmd = ssh(args.guest, shlex.join(cmd))
    with subprocess.Popen(cmd, text=True, stdin=subprocess.PIPE, stdout=subprocess.PIPE) as guest, \
            subprocess.Popen(ssh(args.host, command), text=True, stdin=subprocess.PIPE,
                             stdout=subprocess.PIPE) as host:
        rounds = 0
        try:
            for line in host.stdout:
                if "PF2E-HANDOFF " not in line:
                    print(args.host, line, end="", flush=True)
                    continue
                if rounds >= 2:
                    raise RuntimeError("unexpected additional invitation")
                print(line.partition("PF2E-HANDOFF ")[2].strip(), file=guest.stdin, flush=True)
                for response in guest.stdout:
                    if response.strip() == "PF2E-PASSED":
                        break
                    print(response, end="", flush=True)
                else:
                    raise RuntimeError("guest did not complete its seat check")
                rounds += 1
                print("guest passed", file=host.stdin, flush=True)
            if host.wait() or rounds != 2 or guest.wait():
                raise RuntimeError("incomplete play or rejoin")
        finally:
            guest.stdin.close()
            host.stdin.close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("host")
    parser.add_argument("host_exe")
    parser.add_argument("trial")
    parser.add_argument("player_exe")
    parser.add_argument("--guest")
    run(parser.parse_args())
