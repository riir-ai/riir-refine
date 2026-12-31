#!/usr/bin/env python3
"""Issue 242 T1: the capped hosted run of `cargo refine --rule-rebuild-audit`.

One credential release covers the whole run:

    kat-secret exec cf-workers-ai-refine --env RIIR_HOSTED_EXPERT_TOKEN \
        --why "issue 242 hosted audit run" -- \
        python3 scripts/rule_rebuild_hosted_run.py --bin <cargo-refine> --out <new dir>

Order: one smoke call per candidate model (fixed order, first usable reply
wins), then the audit. The audit runs with cwd = --out, so the hosted row it
arms never reaches a live checkout's `.refine/`. A loopback relay sits between
the runner and Workers AI and saves every request and reply under
`<out>/calls/`, so a later re-score needs no second run. The token is read
from the environment only; it is never written, printed or put on argv.
"""
import argparse
import http.server
import json
import os
import pathlib
import subprocess
import sys
import threading
import time
import urllib.error
import urllib.request

TOKEN_ENV = "RIIR_HOSTED_EXPERT_TOKEN"
# The account of cloudflare/housekeeping/wrangler.toml.
UPSTREAM = "https://api.cloudflare.com/client/v4/accounts/7e11517c4dd4f6e9cede7da9b60d66eb/ai/v1"
# Pre-declared order: CfClient::DEFAULT_MODEL, then the Bench 049 winner.
MODELS = ("@cf/zai-org/glm-5.3-flash", "@cf/meta/llama-3.3-70b-instruct-fp8-fast")
CAP_USD = "10"  # issue 242; the runner takes min(this, KAT_LLM_DAILY_CAP_USD)
TIMEOUT_S = 175
SMOKE = ("Fix this Rust function so it returns its argument directly:\n"
         "fn f(b: bool) -> bool { if b { true } else { false } }")


def post(upstream, token, body):
    """Send one chat-completions body; return (status, reply bytes)."""
    req = urllib.request.Request(upstream + "/chat/completions", data=body, headers={
        "Authorization": "Bearer " + token, "Content-Type": "application/json"})
    try:
        with urllib.request.urlopen(req, timeout=TIMEOUT_S) as r:
            return r.status, r.read()
    except urllib.error.HTTPError as e:
        return e.code, e.read()
    except OSError as e:
        return 502, json.dumps({"error": type(e).__name__}).encode()


def content(raw):
    """The reply text, or '' when the shape is wrong or the reply is empty."""
    try:
        return (json.loads(raw)["choices"][0]["message"]["content"] or "").strip()
    except (ValueError, KeyError, IndexError, TypeError):
        return ""


def pick_model(upstream, token, out):
    for i, model in enumerate(MODELS):
        body = json.dumps({"model": model, "max_tokens": 4096, "temperature": 0.0,
                           "metadata": {"retention": "none"}, "messages": [
                               {"role": "system", "content": "Output exactly one fenced rust code block."},
                               {"role": "user", "content": SMOKE}]}).encode()
        status, raw = post(upstream, token, body)
        (out / f"smoke_{i}.json").write_bytes(raw)
        ok = status == 200 and content(raw).count("```") == 2
        print(f"smoke {model}: HTTP {status}, usable={ok}", flush=True)
        if ok:
            return model
        if status in (401, 403):
            sys.exit("token refused: it needs Workers AI Read + Edit on this account (see smoke_0.json)")
    sys.exit("no candidate model gave a usable reply; nothing was run (see smoke_*.json)")


def relay(upstream, token, calls):
    lock, seq = threading.Lock(), [0]

    class Handler(http.server.BaseHTTPRequestHandler):
        def do_POST(self):  # noqa: N802 (stdlib name)
            body = self.rfile.read(int(self.headers.get("Content-Length", 0)))
            if self.path != "/chat/completions" or self.headers.get("Authorization") != "Bearer " + token:
                self.send_error(403)
                return
            start = time.monotonic()
            status, raw = post(upstream, token, body)
            # The runner gives a call 180 s, so retry only early failures.
            while (status == 429 or status >= 500) and time.monotonic() - start < 60:
                time.sleep(10)
                status, raw = post(upstream, token, body)
            with lock:
                n = seq[0]
                seq[0] += 1
            (calls / f"{n:03}.request.json").write_bytes(body)
            (calls / f"{n:03}.reply.json").write_bytes(raw)
            self.send_response(status)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(raw)))
            self.end_headers()
            self.wfile.write(raw)

        def log_message(self, *_):
            pass

    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    return srv, seq


def main():
    ap = argparse.ArgumentParser(description="Issue 242 T1 hosted run")
    ap.add_argument("--bin", required=True, type=pathlib.Path)
    ap.add_argument("--out", required=True, type=pathlib.Path, help="must not exist yet")
    ap.add_argument("--upstream", default=UPSTREAM, help="tests point this at a loopback stub")
    a = ap.parse_args()
    token = os.environ.get(TOKEN_ENV, "").strip()
    if not token:
        sys.exit(f"{TOKEN_ENV} is empty: run this under kat-secret exec")
    if not a.upstream.startswith(("https://api.cloudflare.com/", "http://127.0.0.1:")):
        sys.exit("--upstream must be Cloudflare or loopback")
    binary = a.bin.resolve(strict=True)
    calls = a.out / "calls"
    calls.mkdir(parents=True)
    (a.out / ".refine").mkdir()
    model = pick_model(a.upstream, token, a.out)
    srv, seq = relay(a.upstream, token, calls)
    row = {"modelless_cap": 1.0, "max_rate": 0.99, "target": {
        "kind": "hosted_expert", "model": model,
        "endpoint": f"http://127.0.0.1:{srv.server_address[1]}"}}
    (a.out / ".refine" / "escalation_manifest.json").write_text(
        json.dumps({"domains": {"clippy": row}}, indent=1) + "\n", encoding="utf-8")
    env = dict(os.environ, RIIR_REFINE_CODE_EGRESS="snippet")
    with open(a.out / "report.txt", "w", encoding="utf-8") as f:
        rc = subprocess.run([str(binary), "--rule-rebuild-audit", "--rule-rebuild-writer", "hosted",
                             "--rule-rebuild-cap", CAP_USD], cwd=a.out, env=env,
                            stdout=f, stderr=subprocess.STDOUT, check=False).returncode
    srv.shutdown()
    if "BARS WITHHELD" in (a.out / "report.txt").read_text(encoding="utf-8"):
        rc = rc or 3
    print(f"audit exit {rc}, {seq[0]} call(s) saved, report: {a.out / 'report.txt'}")
    sys.exit(rc)


if __name__ == "__main__":
    main()
