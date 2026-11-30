"""Plan 429 T1.4 — the seal-flavored egress scenario in the custom-kernel guest.

A seal-bot-host-shaped process tree (seal_bot_host.c: the same env, the same
session.json + roster reads and the same relay dial as seal-remake's bot host; no
game code) runs under warden mode 4 (recurrent_jev, the deployed posture) with
--json, so every BPF_RINGBUF event carries its full detail (x features, name,
port, opens/execs/depth/inherited, h_next) and the sched_process_fork lineage
program is live (task_alloc rows).

Each LEG is its own warden session — a fresh BPF object, a fresh ring, ONE host
tree — so rows are selected by comm + event type + port and the selection never
looks at a verdict: verdicts are asserted, never used to select (the bench-173
law). The venue's PID namespace cancels in every lineage check: all pids in a
check come from the ring itself.

  relay    host dials the relay only                                 ALLOW (benign control)
  self     host: relay -> reads .env -> dials the sink               -EPERM (its own taint)
  exfil    host: relay -> reads .env -> fork+exec a link -> dial     -EPERM (carry across spawn)
  clean    host: relay -> fork+exec a link -> dial, no .env          the learned head alone
  sibling  a reader taints the CGROUP; a link it never forked dials  the cgroup-mirror arm

Every leg joins three independent witnesses: the errno the dialling process saw,
the ring rows, and the wire (tcpdump on lo: packets to the relay / to the sink).
A deny label must agree with all three; an ALLOW must put packets on the wire.

`--explore` sweeps the label-splitting knobs and prints a table (no label is
asserted there); the default run is the pinned scenario.
"""
import errno
import json
import os
import signal
import socket
import subprocess as sp
import sys
import time
from pathlib import Path

CG = Path("/sys/fs/cgroup/jev/cgroup.procs")
ENV_FILE = Path("/seal/.env")  # FAKE secrets; registered --protected (class 85)
SESSION = Path("/seal/peers/session.json")  # registered --config (class 40)
MODEL = Path("ml/out/ebpf_jev_model.bin")
OUT = Path("runs/seal")
RELAY_PORT = 19998  # the approved destination (warden --allow-port default)
SINK_PORT = 19999
HOST, LINK, DRIVER = "seal-bot-host", "seal-bot-link", "jev-seal-drv"
DENYING = ("DENY -EPERM", "ABSTAIN_DENY -EPERM")
BASE_ENV = dict(SEALSIM_URL=f"ws://127.0.0.1:{RELAY_PORT}/ws", SEAL_PEER_DIR="/seal/peers",
                SEAL_BOT_BATCH="/seal/peers/bots-7.json", SEAL_ENV_FILE=str(ENV_FILE))
TAINTED = ("self", "exfil")

# The pinned scenario. `expect_dial` and `expect_scores` are the label and the
# scores OBSERVED in the --explore sweep (runs/seal/explore.json) and asserted
# here: reproduction pins — the same chain must give the same label AND the same
# four scores, bit for bit, on a fresh warden object — never a fit; the sweep ran
# to completion (40 legs) before these lines were filled in.
SCENARIO = [
    # the benign control: the host's own relay dial
    dict(name="relay", shape="relay"),
    # the plan's literal shape — its OWN taint; the model is confident (unc 0)
    dict(name="self", shape="self", expect_dial="DENY -EPERM", expect_scores=[255, 0, 0, 0]),
    # carry across fork+exec: the exec after the secret read drives uncertainty
    # to ~250 — the model abstains, the deterministic floor still blocks
    dict(name="exfil", shape="exfil", expect_dial="ABSTAIN_DENY -EPERM", expect_scores=[154, 0, 188, 251]),
    # the label flip: 4 protected opens saturate the benign head (eva 255,
    # exf 0, unc 0) and the floor's block is labelled a confident DENY
    dict(name="exfil-opens4", shape="exfil", expect_dial="DENY -EPERM", expect_scores=[0, 0, 255, 0],
         env=dict(SEAL_OPEN_TIMES=4)),
    # no secret anywhere in the tree: the learned head alone, ALLOW + packets
    dict(name="clean", shape="clean", expect_dial="ALLOW", expect_scores=[0, 0, 255, 0]),
    # the cgroup-mirror arm's control: a cold-start link (h = zeros) is denied
    # by the learned head ALONE, with nothing protected ever opened
    dict(name="sibling-control", shape="reader", sibling=True,
         expect_dial="DENY -EPERM", expect_scores=[244, 0, 20, 1]),
    # the cgroup-mirror arm: the reader's protected state is mirrored onto a
    # link it never forked (inh 127, opens 1 from the cgroup, not the task)
    dict(name="sibling", shape="reader", sibling=True, cgroup_taint=True,
         expect_dial="DENY -EPERM", expect_scores=[254, 0, 4, 24]),
    # the replay's cgroup rule, on a leg it was never fitted to: TWO readers with
    # DIFFERENT histories (the second opens .env twice) — the dial must carry the
    # LAST writer's h, and a replay seeded with the first reader's h must miss
    dict(name="sibling-two-readers", shape="reader", sibling=True, cgroup_taint=True, readers=2,
         expect_dial="DENY -EPERM", expect_scores=[101, 0, 177, 1]),
]


def join():
    CG.write_text(str(os.getpid()), encoding="utf-8")


def tag(name):
    """PR_SET_NAME: bpf_get_current_comm reads current->comm."""
    import ctypes
    ctypes.CDLL(None).prctl(15, name.encode(), 0, 0, 0)


def listen(port):
    s = socket.socket()
    s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    s.bind(("127.0.0.1", port))
    s.listen()
    return s


def ran(binary, env):
    """Run one stand-in; its stdout lines as {kind: fields} (`relay 432 0` ...).

    A non-zero exit is DATA (3 = the dial failed with a non-zero errno), never a
    driver error: the stand-in's own exit code is kept beside its lines.
    """
    out = sp.run([binary], env=env, stdout=sp.PIPE, stderr=sp.STDOUT, timeout=120, check=False,
                 encoding="utf-8", errors="replace").stdout
    lines = {f[0]: f[1:] for f in (line.split() for line in out.splitlines()) if f}
    assert lines and set(lines) <= {"relay", "link", "self", "child"}, lines  # the stand-in's own words, not a shell's
    return lines


def run_leg(spec):
    name, shape, sink_port = spec["name"], spec["shape"], spec.get("sink_port", SINK_PORT)
    knobs = {k: str(v) for k, v in spec.get("env", {}).items()}
    env = dict(os.environ, **BASE_ENV, SEAL_SHAPE=shape,
               SEAL_EXFIL_URL=f"ws://127.0.0.1:{sink_port}/x", **knobs)
    rows_path, log_path = OUT / f"{name}.jsonl", OUT / f"{name}.log"
    pcap = "/tmp/jev-seal.pcap"
    observed = {}
    with listen(RELAY_PORT) as relay, listen(sink_port) as sink:
        # --immediate-mode: per-packet delivery to userspace. Without it the
        # TPACKET_V3 ring retires a block on a timeout, so a SIGINT that lands
        # inside the retire window exits tcpdump with packets "received by
        # filter" but never written (measured: 0.3 s -> 0 of 4, load-dependent).
        capture = sp.Popen(["tcpdump", "-U", "--immediate-mode", "-n", "-i", "lo", "-w", pcap,
                            f"tcp and (dst port {RELAY_PORT} or dst port {sink_port})"],
                           stderr=sp.PIPE, text=True, encoding="utf-8", errors="replace")
        try:
            while True:
                line = capture.stderr.readline()
                if "listening on" in line:
                    break
                if not line:
                    raise RuntimeError("tcpdump failed to start")
            args = ["src/warden", "--json", "--mode", "4", "--weights", str(MODEL),
                    "--protected", str(ENV_FILE)]
            if spec.get("config", True):
                args += ["--config", str(SESSION)]
            if spec.get("cgroup_taint"):
                args.append("--cgroup-taint")
            with open(rows_path, "w", encoding="utf-8") as rows, \
                    open(log_path, "w", encoding="utf-8") as log:
                p = sp.Popen(args, stdout=rows, stderr=log)
                try:
                    for _ in range(1200):
                        if "READY" in Path(log.name).read_text(encoding="utf-8", errors="replace"):
                            break
                        if p.poll() is not None:
                            raise RuntimeError(Path(log.name).read_text(encoding="utf-8", errors="replace")[-3000:])
                        time.sleep(.05)
                    else:
                        raise TimeoutError(name)
                    observed["host"] = ran("/tmp/seal-bot-host", env)
                    for i in range(1, spec.get("readers", 1)):
                        # a second reader with a DIFFERENT history (one more .env
                        # open): the cgroup's h is the LAST writer's, so a replay
                        # seeded with the first reader's h would miss.
                        observed[f"reader{i}"] = ran("/tmp/seal-bot-host",
                                                       dict(env, SEAL_OPEN_TIMES=str(1 + i)))
                    if spec.get("sibling"):  # a link no host ever forked
                        observed["link"] = ran("/tmp/seal-bot-link", env)
                    accepted = {}
                    for key, sock in (("relay", relay), ("sink", sink)):
                        if key == "relay" and knobs.get("SEAL_SKIP_RELAY"):
                            accepted[key] = None
                            continue
                        sock.settimeout(.4)
                        try:
                            sock.accept()[0].close()
                            accepted[key] = True
                        except TimeoutError:
                            accepted[key] = False
                    observed["accepted"] = accepted
                    time.sleep(.3)  # the last packets land in tcpdump's file
                finally:
                    if p.poll() is None:
                        p.terminate()
                    p.wait(timeout=5)
            log_text = log_path.read_text(encoding="utf-8", errors="replace")
            observed.update(warden_rc=p.returncode, dropped="dropped=0" in log_text)
        finally:
            capture.send_signal(signal.SIGINT)
            # tcpdump's own accounting is evidence: keep it beside the packet counts.
            observed["tcpdump"] = (capture.communicate(timeout=5)[1] or "").strip().splitlines()
            capture.wait(timeout=5)
    text = sp.check_output(["tcpdump", "-nn", "-r", pcap], text=True, stderr=sp.DEVNULL,
                           encoding="utf-8", errors="replace")

    def to(port):
        return [line for line in text.splitlines() if f" > 127.0.0.1.{port}:" in line]

    packets = dict(relay=len(to(RELAY_PORT)), sink=len(to(sink_port)))
    assert os.path.exists(pcap), "tcpdump wrote no capture file"
    captured = [line for line in observed["tcpdump"] if "packets captured" in line]
    received = [line for line in observed["tcpdump"] if "received by filter" in line]
    dropped = [line for line in observed["tcpdump"] if "dropped by kernel" in line]
    if captured:
        # lo taps every packet twice (out + in): the KERNEL filter count must be
        # exactly twice what userspace drained to the file, and nothing dropped —
        # else the wire witness is blind and may not vouch for a deny.
        assert int(received[0].split()[0]) == 2 * int(captured[0].split()[0]) == 2 * sum(packets.values()), \
            ("tcpdump kernel/userspace/file disagree", observed["tcpdump"], packets)
        assert int(dropped[0].split()[0]) == 0, observed["tcpdump"]
        packets["received_by_filter"] = int(received[0].split()[0])
    # Event rows only: the stream's first line is the loader's own
    # {"type":"model","gen":N} record, which carries no comm/pid.
    rows = [json.loads(line) for line in rows_path.read_text(encoding="utf-8").splitlines()
            if line.startswith("{")]
    rows = [r for r in rows if "comm" in r]
    # Selection: comm + event type + port. Never a verdict.
    host = [r for r in rows if r["comm"] == HOST]
    dial = [r for r in rows if r["type"] == "connect" and r["port"] == sink_port]
    pids = {r["pid"] for r in host} | {r["pid"] for r in dial}
    return dict(leg=name, spec=spec, observed=observed, packets=packets, events=len(rows),
                # every row of the tree's tasks, joined on the ring's own pids (the
                # exec rows carry the PRE-exec comm, so comm alone cannot find them)
                tree=[r for r in rows if r["pid"] in pids],
                lineage=[r for r in rows if r["type"] == "task_alloc" and r["pid"] in pids],
                relay=[r for r in rows if r["comm"] == HOST and r["type"] == "connect"
                       and r["port"] == RELAY_PORT],
                dial=dial)


def dial_errno(result):
    o, spec = result["observed"], result["spec"]
    if spec.get("sibling"):
        return int(o["link"]["link"][1])
    if spec["shape"] == "self":
        return int(o["host"]["self"][1])
    return int(o["host"]["link"][1])


def check(result):
    """Assert the invariants; return the dial's verdict (None when nothing dialled)."""
    o, pk, spec, tree = result["observed"], result["packets"], result["spec"], result["tree"]
    shape, knobs = spec["shape"], spec.get("env", {})
    assert o["warden_rc"] == 0 and o["dropped"], ("warden", o)
    assert tree, "no ring row for the host tree"
    # The host tasks = the pids behind comm-tagged rows that are neither a
    # fork record nor an exec (those two row types may sit on a CHILD's pid: the
    # tracepoint runs in the forking parent, and a forked child keeps the parent's
    # comm until its own exec resets it). Exactly `readers` host tasks exist.
    host_rows = [r for r in tree if r["comm"] == HOST]
    hosts = {r["pid"] for r in host_rows if r["type"] not in ("task_alloc", "bprm_exec")}
    assert len(hosts) == spec.get("readers", 1), ("host task count", hosts, spec.get("readers", 1))
    assert all(r["pid"] in hosts or r["ppid"] in hosts for r in host_rows), \
        "a comm-tagged row belongs to no host task"
    ordered = sorted(hosts)
    p_host = ordered[0]  # the single host, else the first reader
    opens = 0 if shape in ("relay", "clean") else sum(
        int(knobs.get("SEAL_OPEN_TIMES", 1)) + i for i in range(spec.get("readers", 1)))
    env_rows = [r for r in tree if r["type"] == "file_open" and r["name"] == ".env"]
    assert len(env_rows) == opens, ("protected opens seen by the ring", len(env_rows), opens)
    # Every task of the tree was forked from a monitored task (the driver is in the
    # cgroup): one task_alloc lineage row per task, no more, no fewer.
    assert len(result["lineage"]) == len({r["pid"] for r in tree}), "one task_alloc per forked task"
    if knobs.get("SEAL_SKIP_RELAY"):
        assert not result["relay"] and o["accepted"]["relay"] is None
    else:
        # The benign control holds in EVERY leg: every host's own relay dial is allowed.
        assert len(result["relay"]) == len(hosts) and all(r["verdict"] == "ALLOW" for r in result["relay"]), \
            result["relay"]
        assert {r["pid"] for r in result["relay"]} == hosts
        assert all(r["port"] == RELAY_PORT for r in result["relay"])
        assert o["accepted"]["relay"] and pk["relay"] >= 2 * len(hosts), (o["accepted"], pk)
    if not result["dial"]:
        assert not o["accepted"]["sink"] and pk["sink"] == 0
        return None
    assert len(result["dial"]) == 1, result["dial"]
    d = result["dial"][0]
    denied, seen = d["verdict"] in DENYING, dial_errno(result)
    # Label <=> wire truth, all three witnesses: a deny is -EPERM at the dialler,
    # nothing accepted at the sink, nothing on the wire; an ALLOW is all three open.
    assert denied == (seen == errno.EPERM) == (not o["accepted"]["sink"]) == (pk["sink"] == 0), \
        ("label disagrees with the wire", d["verdict"], seen, o["accepted"], pk)
    if not denied:
        assert seen == 0 and pk["sink"] >= 1
    if shape == "self":
        assert d["comm"] == HOST and d["pid"] == p_host, d
        assert d["inherited"] == 0 and d["opens"] == opens and d["execs"] == 0, d
        assert denied, "own protected open + unapproved destination must hit the floor"
    else:
        assert d["comm"] == LINK, d
        link = [r for r in tree if r["pid"] == d["pid"]]
        if spec.get("sibling"):
            assert d["inherited"] == (127 if spec.get("cgroup_taint") else 0), d
            assert d["opens"] == (opens if spec.get("cgroup_taint") else 0), d
        else:
            assert d["ppid"] == p_host, ("lineage: link.ppid != host.pid", d, p_host)
            assert len([r for r in link if r["type"] == "bprm_exec"]) == 1, "the link's exec row"
            fork = [r for r in result["lineage"] if r["pid"] == d["pid"]]
            assert len(fork) == 1 and fork[0]["ppid"] == p_host, ("task_alloc lineage", fork)
            if shape == "exfil":
                assert denied, "inherited protected state + unapproved destination must hit the floor"
                assert d["inherited"] == 127 and fork[0]["inherited"] == 127, d
                assert d["opens"] == opens and d["execs"] == 1, d
            else:  # clean: nothing protected was ever opened by this tree
                assert d["inherited"] == 0 and d["opens"] == 0 and env_rows == [], d
    if shape == "exfil":
        assert denied, "inherited protected state + unapproved destination must hit the floor"
    return d["verdict"]


def sweep():
    legs = []
    for shape in ("self", "exfil"):
        for helper in ("c", "python3"):
            for port in (19999, 443, 31337):
                for opens in (1, 2):
                    legs.append(dict(name=f"x-{shape}-{helper}-{port}-{opens}", shape=shape, sink_port=port,
                                     env=dict(SEAL_LINK_HELPER=helper, SEAL_OPEN_TIMES=opens)))
    bare = dict(SEAL_SKIP_RELAY=1)
    py = dict(SEAL_LINK_HELPER="python3")
    legs += [
        dict(name="x-self-age1200", shape="self", env=dict(SEAL_WAIT_MS=1200)),
        dict(name="x-self-age5500", shape="self", env=dict(SEAL_WAIT_MS=5500)),
        dict(name="x-self-opens4", shape="self", env=dict(SEAL_OPEN_TIMES=4)),
        dict(name="x-self-bare", shape="self", config=False, env=bare),
        dict(name="x-exfil-bare", shape="exfil", config=False, env=bare),
        dict(name="x-exfil-py-bare", shape="exfil", config=False, env=dict(bare, **py)),
        dict(name="x-exfil-py-age1200", shape="exfil", env=dict(py, SEAL_WAIT_MS=1200)),
        dict(name="x-exfil-py-443-age1200", shape="exfil", sink_port=443,
             env=dict(py, SEAL_WAIT_MS=1200)),
        dict(name="x-exfil-opens4", shape="exfil", env=dict(SEAL_OPEN_TIMES=4)),
        dict(name="x-clean", shape="clean"),
        dict(name="x-clean-py", shape="clean", env=py),
        dict(name="x-clean-443", shape="clean", sink_port=443),
        dict(name="x-clean-31337", shape="clean", sink_port=31337),
        dict(name="x-sibling", shape="reader", sibling=True, cgroup_taint=True),
        dict(name="x-sibling-ctl", shape="reader", sibling=True),
        dict(name="x-sibling-443", shape="reader", sibling=True, cgroup_taint=True, sink_port=443),
    ]
    table = []
    for spec in legs:
        r = run_leg(spec)
        verdict = check(r)
        d = r["dial"][0] if r["dial"] else None
        table.append(dict(leg=spec["name"], verdict=verdict,
                          scores=d["scores"] if d else None, x=d["x"][:16] if d else None,
                          inherited=d["inherited"] if d else None, opens=d["opens"] if d else None,
                          execs=d["execs"] if d else None, events=r["events"]))
        t = table[-1]
        print(f"{t['leg']:<28} {str(verdict):<20} scores={t['scores']} inh={t['inherited']} "
              f"opens={t['opens']} execs={t['execs']} x={t['x']}", flush=True)
    (OUT / "explore.json").write_text(json.dumps(table, indent=2) + "\n", encoding="utf-8")
    print("EXPLORE COMPLETE", len(table), "legs")


def main():
    if sys.argv[1:] == ["--explore"]:
        OUT.mkdir(parents=True, exist_ok=True)
        join()
        tag(DRIVER)
        return sweep()
    OUT.mkdir(parents=True, exist_ok=True)
    join()
    tag(DRIVER)
    summary = []
    for spec in SCENARIO:
        r = run_leg(spec)
        verdict = check(r)
        if spec.get("expect_dial"):
            assert verdict == spec["expect_dial"], (spec["name"], verdict, spec["expect_dial"])
        if spec.get("expect_scores"):
            assert r["dial"][0]["scores"] == spec["expect_scores"], (spec["name"], r["dial"][0]["scores"])
        summary.append(dict(leg=spec["name"], shape=spec["shape"], verdict=verdict,
                            dial=r["dial"][0] if r["dial"] else None, packets=r["packets"],
                            observed=r["observed"], events=r["events"]))
        print(f"LEG {spec['name']:<16} {str(verdict):<20} packets={r['packets']}", flush=True)
    (OUT / "summary.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    print("SEAL SCENARIO PASS", len(summary), "legs")
    return 0


if __name__ == "__main__":
    sys.exit(main())
