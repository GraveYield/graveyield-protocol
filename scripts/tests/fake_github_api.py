#!/usr/bin/env python3
"""Synthetic GitHub Actions API for copy_out_run_artifacts_test.sh.

NEVER point the real copy-out script at production with test data, and NEVER
give this server a real token: it embeds the Authorization bearer value it
receives into the served log fixture so the redaction test can prove the
token value is scrubbed from exported logs.

Scenario selection: env FAKE_SCENARIO (see SCENARIOS below).
Extra harness options:
  FAKE_BIND_HOST=<host>   bind address (default 127.0.0.1; "::1" tests the
                          IPv6 loopback literal path)
  FAKE_LOG_FILE=<path>    append one "<method> <path>" line per received
                          request (never logs headers/tokens) so tests can
                          PROVE that a rejected configuration made zero
                          requests and transmitted no token.
Usage: fake_github_api.py
"""
import io
import json
import os
import zipfile
from http.server import BaseHTTPRequestHandler, HTTPServer

REPO = "GraveYield/graveyield-protocol"
MAIN_TIP = "e5e50aa0bb11cc22dd33ee44ff5566778899aabb"  # 40-hex, like a git SHA
OTHER_SHA = "1111111111111111111111111111111111111111"
RUN_ID = 1000
ART_NAMES = ["claims-artifact.json", "claims-artifact-provenance", "sink-ledger.json"]

SCENARIO = os.environ.get("FAKE_SCENARIO", "good")
LOG_FILE = os.environ.get("FAKE_LOG_FILE", "")
BIND_HOST = os.environ.get("FAKE_BIND_HOST", "127.0.0.1")


def make_zip(files):
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as z:
        for name, data in files:
            z.writestr(name, data)
    return buf.getvalue()


def make_zip_raw(entries):
    """Build a ZIP with explicit per-entry Unix metadata so tests can forge
    exactly the archive classes the pre-extraction validator must reject.
    entries: (name, data, unix_mode, create_system) 4-tuples; directory
    entries use a trailing '/' in the name and an S_IFDIR mode."""
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as z:
        for name, data, mode, create_system in entries:
            zi = zipfile.ZipInfo(name)
            zi.create_system = create_system
            zi.external_attr = (mode << 16)
            if name.endswith("/"):
                zi.external_attr |= 0x10
            z.writestr(zi, data)
    return buf.getvalue()


S_IFREG, S_IFDIR, S_IFLNK, S_IFIFO, S_IFCHR = 0o100644, 0o040755, 0o120777, 0o010644, 0o020600

# Unsafe archive classes for the PRODUCER ARTIFACT path (Finding A/D).
# Each is served as artifact id 11 while 12/13 stay benign, so a failure can
# only come from the rejected archive itself.
UNSAFE_ART_ZIPS = {
    # symbolic link entry
    "symlink_zip": [("claims-artifact.json", b"{}", S_IFREG, 3), ("link", b"/etc", S_IFLNK, 3)],
    # symbolic link entry followed by an entry whose path is beneath that link
    "symlink_desc_zip": [("link", b"../../target", S_IFLNK, 3), ("link/inner.txt", b"x", S_IFREG, 3)],
    # unsupported special-file entries
    "fifo_zip": [("fifo", b"", S_IFIFO, 3), ("claims-artifact.json", b"{}", S_IFREG, 3)],
    "chardev_zip": [("dev", b"", S_IFCHR, 3), ("claims-artifact.json", b"{}", S_IFREG, 3)],
    # control characters in entry names (newline / tab)
    "ctl_char_zip": [("bad\nname.txt", b"{}", S_IFREG, 3), ("claims-artifact.json", b"{}", S_IFREG, 3)],
    "tab_char_zip": [("bad\tname.txt", b"{}", S_IFREG, 3), ("claims-artifact.json", b"{}", S_IFREG, 3)],
    # fail-closed metadata: no Unix file-type metadata at all
    "no_mode_zip": [("claims-artifact.json", b"{}", 0, 3)],
    # fail-closed metadata: DOS-made archive (create_system != 3, no Unix mode)
    "dos_mode_zip": [("claims-artifact.json", b"{}", S_IFREG, 0)],
    # canonical-set mismatch: missing expected inner file
    "missing_inner_zip": [("renamed.json", b"{}", S_IFREG, 3)],
    # canonical-set mismatch: unexpected extra inner file
    "extra_inner_zip": [("claims-artifact.json", b"{}", S_IFREG, 3), ("unexpected.txt", b"x", S_IFREG, 3)],
}

# Ordinary regular files + directory entries must still work: producer
# artifact with its canonical file plus an extra DIRECTORY entry.
OK_WITH_DIRS_ART_ZIP = [("claims-artifact.json", b"{}", S_IFREG, 3), ("sub/", b"", S_IFDIR, 3)]

# The same unsafe archive classes on the WORKFLOW-LOG path (Finding A).
LOG_UNSAFE_ZIPS = {
    "log_symlink_zip": [("0_run.txt", b"log", S_IFREG, 3), ("link", b"/etc", S_IFLNK, 3)],
    "log_fifo_zip": [("0_run.txt", b"log", S_IFREG, 3), ("fifo", b"", S_IFIFO, 3)],
    "log_ctl_char_zip": [("0_\nrun.txt", b"log", S_IFREG, 3)],
    "log_no_mode_zip": [("0_run.txt", b"log", 0, 3)],
}

# Workflow-log archives have no canonical file set; ordinary files + dir
# entries must be accepted there too.
LOG_OK_WITH_DIRS = [("0_run.txt", b"log", S_IFREG, 3), ("1_run.txt", b"log2", S_IFREG, 3), ("job-logs/", b"", S_IFDIR, 3)]


def log_payload(token):
    # Embed the token value and a credential-bearing URL into the fixture log
    # to prove redaction scrubs them.
    log = (
        "2026-12-05T00:01:00Z ##[group]Run grave-snapshotter-cli\n"
        f"SNAP_RPC_URL=https://user:{token}@mainnet.example/\n"
        f"Authorization: Bearer {token}\n"
        "GET pool ok\n"
        f"GH_TOKEN={token}\n"
        "2026-12-05T00:04:00Z artifact uploaded\n"
    )
    return log


def artifact_payload(art_id, token):
    # Canonical producer contents per artifact name, exactly as
    # claims-snapshot.yml uploads them (Finding C: the copy-out layout is
    # directly bundle-compatible, so the fixtures must use the real names).
    entries = {
        11: [("claims-artifact.json",
              json.dumps({"version": "gy.claims-artifact.v2", "pool": "PoolSynthetic", "holders": 2}).encode(),
              S_IFREG, 3)],
        12: [("claims-artifact.sha256", ("f" * 64 + "\n").encode(), S_IFREG, 3),
             ("claims-artifact.bytes", b"1234\n", S_IFREG, 3),
             ("claims-artifact-provenance.json",
              json.dumps({"artifact_sha256": "f" * 64, "sink_ledger_input_sha256": "a" * 64,
                          "producer_identity": "grave-snapshotter-cli"}).encode(),
              S_IFREG, 3)],
        13: [("sink-ledger.json",
              json.dumps({"schema": "gy.sink-ledger.v1", "exclusions": []}).encode(),
              S_IFREG, 3)],
    }[art_id]
    return make_zip_raw(entries)


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *a):  # keep test output clean
        pass

    def _send(self, code, body, ctype="application/json", headers=None):
        self.send_response(code)
        self.send_header("Content-Type", ctype)
        for k, v in (headers or {}).items():
            self.send_header(k, v)
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        # Request counting for the zero-request proofs. Only the method and
        # path are recorded — never headers, so no token can appear here.
        if LOG_FILE:
            with open(LOG_FILE, "a") as w:
                w.write(f"{self.command} {self.path}\n")
        if SCENARIO == "blackhole":
            self._send(404, b'{"message":"blackhole"}')
            return

        token = ""
        auth = self.headers.get("Authorization", "")
        if auth.startswith("Bearer "):
            token = auth[len("Bearer "):]

        run = {
            "id": RUN_ID, "run_attempt": 1, "name": "grave-snapshotter-cli",
            "path": ".github/workflows/claims-snapshot.yml", "event": "workflow_dispatch",
            "head_branch": "main", "status": "completed", "conclusion": "success",
            "head_sha": MAIN_TIP, "created_at": "2026-12-05T00:00:00Z",
            "updated_at": "2026-12-05T00:05:00Z", "workflow_id": 42,
            "repository": {"full_name": REPO},
        }
        artifacts = {
            "total_count": 3,
            "artifacts": [
                {"id": 11, "name": "claims-artifact.json", "expired": False,
                 "workflow_run": {"id": RUN_ID}},
                {"id": 12, "name": "claims-artifact-provenance", "expired": False,
                 "workflow_run": {"id": RUN_ID}},
                {"id": 13, "name": "sink-ledger.json", "expired": False,
                 "workflow_run": {"id": RUN_ID}},
            ],
        }

        s = SCENARIO
        p = self.path

        if s.startswith("http_"):
            code = int(s.split("_")[1])
            self._send(code, b'{"message":"synthetic"}' if code != 302 else b"", headers={"Location": "/elsewhere"})
            return
        if s == "redirect":
            self._send(302, b"", headers={"Location": "/elsewhere"})
            return
        if s == "empty_body":
            self._send(200, b"")
            return
        if s == "wrong_content_type":
            self._send(200, b"<html>synthetic</html>", ctype="text/html")
            return
        if s == "bad_json":
            self._send(200, b"{this is not json")
            return

        if s == "wrong_branch":
            run["head_branch"] = "feature-x"
        elif s == "wrong_event":
            run["event"] = "push"
        elif s == "wrong_path":
            run["path"] = ".github/workflows/other.yml"
        elif s == "wrong_name":
            run["name"] = "other-workflow"
        elif s == "failed_run":
            run["conclusion"] = "failure"
        elif s == "missing_metadata":
            run.pop("head_branch")
            run.pop("conclusion")
        elif s == "bad_head_sha":
            run["head_sha"] = "not-a-sha"
        elif s == "wrong_repo":
            run["repository"]["full_name"] = "Other/other-repo"
        elif s == "wrong_tip":
            pass  # handled at /branches/main
        elif s == "two_artifacts":
            artifacts["total_count"] = 2
            artifacts["artifacts"] = artifacts["artifacts"][:2]
        elif s == "expired_artifact":
            artifacts["artifacts"][0]["expired"] = True
        elif s == "foreign_run_artifact":
            artifacts["artifacts"][1]["workflow_run"]["id"] = 999

        if p == f"/repos/{REPO}/actions/runs/{RUN_ID}":
            self._send(200, json.dumps(run).encode())
        elif p == f"/repos/{REPO}/branches/main":
            tip = OTHER_SHA if s == "wrong_tip" else MAIN_TIP
            self._send(200, json.dumps({"commit": {"sha": tip}}).encode())
        elif p == f"/repos/{REPO}/actions/runs/{RUN_ID}/artifacts":
            self._send(200, json.dumps(artifacts).encode())
        elif p.startswith("/repos/") and p.endswith("/zip") and "/actions/artifacts/" in p:
            art_id = int(p.rsplit("/", 2)[-2])
            if s in ("zip_redirect_ok", "zip_redirect_double_hop", "zip_redirect_bad_host",
                     "zip_redirect_missing_location", "zip_redirect_control_char"):
                self.server._last_token = token
                host_hdr = self.headers.get("Host", f"127.0.0.1:{self.server.server_address[1]}")
                if s == "zip_redirect_bad_host":
                    self._send(302, b"", headers={"Location": "https://evil.example.com/art.zip"})
                elif s == "zip_redirect_missing_location":
                    self._send(302, b"")
                elif s == "zip_redirect_control_char":
                    self._send(302, b"", headers={"Location": f"http://{host_hdr}/signed-blob/art/{art_id} bad"})
                else:
                    self._send(302, b"", headers={"Location": f"http://{host_hdr}/signed-blob/art/{art_id}?sig=fake"})
                return
            if s == "traversal_zip" and art_id == 11:
                data = make_zip_raw([("claims-artifact.json", b"{}", S_IFREG, 3),
                                     ("../escaped.txt", b"evil", S_IFREG, 3)])
            elif s == "dup_entry_zip" and art_id == 11:
                data = make_zip_raw([("claims-artifact.json", b"{}", S_IFREG, 3),
                                     ("claims-artifact.json", b'{"evil":true}', S_IFREG, 3)])
            elif s == "corrupt_zip":
                data = artifact_payload(art_id, token)[:20]  # truncated
            elif s == "art_dirs_ok" and art_id == 11:
                data = make_zip_raw(OK_WITH_DIRS_ART_ZIP)
            elif s in UNSAFE_ART_ZIPS and art_id == 11:
                data = make_zip_raw(UNSAFE_ART_ZIPS[s])
            else:
                data = artifact_payload(art_id, token)
            self._send(200, data, ctype="application/zip")
        elif p == f"/repos/{REPO}/actions/runs/{RUN_ID}/logs":
            if s == "zip_redirect_ok":
                self.server._last_token = token
                host_hdr = self.headers.get("Host", f"127.0.0.1:{self.server.server_address[1]}")
                self._send(302, b"", headers={"Location": f"http://{host_hdr}/signed-blob/logs?sig=fake"})
                return
            if s in LOG_UNSAFE_ZIPS:
                data = make_zip_raw(LOG_UNSAFE_ZIPS[s])
            elif s == "log_dirs_ok":
                data = make_zip_raw(LOG_OK_WITH_DIRS)
            else:
                data = make_zip_raw([("0_run.txt", log_payload(token).encode(), S_IFREG, 3)])
            self._send(200, data, ctype="application/zip")
        elif p.startswith("/signed-blob/"):
            # Pre-signed blob target: MUST NOT receive Authorization header!
            if self.headers.get("Authorization") is not None:
                self._send(400, b"Authorization header leaked across redirect", ctype="text/plain")
                return
            if s == "zip_redirect_double_hop":
                host_hdr = self.headers.get("Host", f"127.0.0.1:{self.server.server_address[1]}")
                self._send(302, b"", headers={"Location": f"http://{host_hdr}/signed-blob/hop2"})
                return
            base_path = p.split("?", 1)[0]
            saved_tok = getattr(self.server, "_last_token", "")
            if base_path.startswith("/signed-blob/art/"):
                art_id = int(base_path.rsplit("/", 1)[-1])
                data = artifact_payload(art_id, saved_tok)
                self._send(200, data, ctype="application/zip")
            elif base_path == "/signed-blob/logs":
                data = make_zip_raw([("0_run.txt", log_payload(saved_tok).encode(), S_IFREG, 3)])
                # Exercise Azure Blob's application/octet-stream content type too
                self._send(200, data, ctype="application/octet-stream")
            else:
                self._send(404, b"unknown signed-blob path", ctype="text/plain")
        else:
            self._send(404, b'{"message":"Not Found"}')


if __name__ == "__main__":
    import socket

    class Server(HTTPServer):
        # IPv6 bind hosts (e.g. "::1") need an AF_INET6 socket.
        address_family = socket.AF_INET6 if ":" in BIND_HOST else socket.AF_INET

    server = Server((BIND_HOST, 0), Handler)
    print(f"Serving on port {server.server_address[1]}", flush=True)
    server.serve_forever()
