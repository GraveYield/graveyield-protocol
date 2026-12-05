#!/usr/bin/env python3
"""Synthetic GitHub Actions API for copy_out_run_artifacts_test.sh.

NEVER point the real copy-out script at production with test data, and NEVER
give this server a real token: it embeds the Authorization bearer value it
receives into the served log fixture so the redaction test can prove the
token value is scrubbed from exported logs.

Scenario selection: env FAKE_SCENARIO (see SCENARIOS below).
Usage: fake_github_api.py <port>
"""
import io
import json
import os
import sys
import zipfile
from http.server import BaseHTTPRequestHandler, HTTPServer

REPO = "GraveYield/graveyield-protocol"
MAIN_TIP = "e5e50aa0bb11cc22dd33ee44ff5566778899aabb"  # 40-hex, like a git SHA
OTHER_SHA = "1111111111111111111111111111111111111111"
RUN_ID = 1000
ART_NAMES = ["claims-artifact.json", "claims-artifact-provenance", "sink-ledger.json"]

SCENARIO = os.environ.get("FAKE_SCENARIO", "good")


def make_zip(files):
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as z:
        for name, data in files:
            z.writestr(name, data)
    return buf.getvalue()


def artifact_payload(art_id, token):
    body = {
        11: json.dumps({"version": "gy.claims-artifact.v2", "pool": "PoolSynthetic", "holders": 2}).encode(),
        12: json.dumps({"artifact_sha256": "f" * 64, "sink_ledger_input_sha256": "a" * 64,
                        "producer_identity": "grave-snapshotter-cli"}).encode(),
        13: json.dumps({"schema": "gy.sink-ledger.v1", "exclusions": []}).encode(),
    }[art_id]
    name = f"artifact-{art_id}.json"
    return make_zip([(name, body)])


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
            if s == "traversal_zip" and art_id == 11:
                data = make_zip([("artifact-11.json", b"{}"), ("../escaped.txt", b"evil")])
            elif s == "dup_entry_zip" and art_id == 11:
                buf = io.BytesIO()
                with zipfile.ZipFile(buf, "w") as z:
                    z.writestr("artifact-11.json", b"{}")
                    z.writestr("artifact-11.json", b'{"evil":true}')
                data = buf.getvalue()
            elif s == "corrupt_zip":
                data = make_zip([("artifact-11.json", b"{}")])[:20]  # truncated
            else:
                data = artifact_payload(art_id, token)
            self._send(200, data, ctype="application/zip")
        elif p == f"/repos/{REPO}/actions/runs/{RUN_ID}/logs":
            # Embed the token value and a credential-bearing URL into the
            # fixture log to prove redaction scrubs them.
            log = (
                "2026-12-05T00:01:00Z ##[group]Run grave-snapshotter-cli\n"
                f"SNAP_RPC_URL=https://user:{token}@mainnet.example/\n"
                f"Authorization: Bearer {token}\n"
                "GET pool ok\n"
                f"GH_TOKEN={token}\n"
                "2026-12-05T00:04:00Z artifact uploaded\n"
            )
            self._send(200, make_zip([("0_run.txt", log.encode())]), ctype="application/zip")
        else:
            self._send(404, b'{"message":"Not Found"}')


if __name__ == "__main__":
    server = HTTPServer(("127.0.0.1", 0), Handler)
    print(f"Serving on port {server.server_address[1]}", flush=True)
    server.serve_forever()
