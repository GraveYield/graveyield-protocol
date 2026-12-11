// SPDX-License-Identifier: Apache-2.0
//
// Validation tests for `.github/workflows/rc03-secret-preflight.yml`.
// Inspects the declared workflow structure and executes the embedded Node
// validation snippet locally against synthetic inputs in an isolated
// environment (no inherited secrets, no network/RPC, no workflow dispatch).

import { describe, test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";

interface Workflow {
  name: string;
  on: Record<string, unknown>;
  permissions: Record<string, string>;
  jobs: Record<
    string,
    {
      name?: string;
      permissions?: Record<string, string>;
      steps: Array<Record<string, unknown>>;
    }
  >;
}

const WORKFLOW_PATH = "../../.github/workflows/rc03-secret-preflight.yml";
const SAFE_PASS_HEADER = "SNAPSHOTTER_RPC_URL: PRESENT_AND_FORMAT_VALID\n";
const SAFE_FAIL_STDERR_RE = /^SNAPSHOTTER_RPC_URL: FAIL \([a-zA-Z0-9 ()-]+\)\n$/;

function loadWorkflow(): { raw: string; wf: Workflow } {
  const raw = readFileSync(new URL(WORKFLOW_PATH, import.meta.url), "utf8");
  const pyScript = [
    "import sys, yaml, json",
    "d = yaml.safe_load(sys.stdin.read())",
    "if True in d: d['on'] = d.pop(True)",
    "print(json.dumps(d))",
  ].join("\n");
  const json = execFileSync("python3", ["-c", pyScript], {
    encoding: "utf8",
    maxBuffer: 8 * 1024 * 1024,
    input: raw,
  });
  return { raw, wf: JSON.parse(json) as Workflow };
}

function extractNodeScript(runText: string): string {
  const match = runText.match(/node - << 'EOF'\n([\s\S]*?)\nEOF\s*$/);
  assert.ok(match && match[1], "expected embedded `node - << 'EOF'` script in run block");
  return match[1];
}

function runPreflightScript(
  script: string,
  env: Record<string, string | undefined>,
): { status: number | null; stdout: string; stderr: string } {
  const cleanEnv: Record<string, string> = {};
  for (const [k, v] of Object.entries(env)) {
    if (v !== undefined) cleanEnv[k] = v;
  }
  const res = spawnSync(process.execPath, ["-e", script], {
    env: cleanEnv,
    encoding: "utf8",
  });
  return { status: res.status, stdout: res.stdout, stderr: res.stderr };
}

describe("rc03-secret-preflight workflow (protocol)", () => {
  const { raw, wf } = loadWorkflow();
  const job = wf.jobs["preflight"];
  if (!job) throw new Error("preflight job must exist");
  assert.equal(job.steps.length, 1, "preflight job must have exactly 1 step");
  const step = job.steps[0];
  if (!step) throw new Error("preflight step must exist");
  const runText = step["run"];
  if (typeof runText !== "string") throw new Error("step run must be a string");
  const script = extractNodeScript(runText);

  test("uses workflow_dispatch only with no inputs and empty permissions", () => {
    assert.deepEqual(Object.keys(wf.on), ["workflow_dispatch"]);
    assert.equal(wf.on["workflow_dispatch"], null);
    assert.deepEqual(wf.permissions, {});
  });

  test("references only SNAPSHOTTER_RPC_URL in env and never interpolates secrets in run", () => {
    const env = (step["env"] ?? {}) as Record<string, unknown>;
    assert.deepEqual(Object.keys(env), ["SNAPSHOTTER_RPC_URL"]);
    assert.equal(env["SNAPSHOTTER_RPC_URL"], "${{ secrets.SNAPSHOTTER_RPC_URL }}");
    assert.doesNotMatch(runText, /\$\{\{[^}]*secrets/);
    assert.doesNotMatch(
      raw,
      /GY_REVALIDATION_RPC_URL|GY_CLAIMS_PRODUCER_TOKEN|GY_CLAIMS_GITHUB_TOKEN/,
    );
  });

  test("has no checkout, third-party actions, tracing, RPC, or operational commands", () => {
    for (const stepItem of job.steps) {
      assert.equal(
        stepItem["uses"],
        undefined,
        "must not use third-party actions or actions/checkout",
      );
    }
    assert.doesNotMatch(runText, /\bset -x\b/);
    assert.doesNotMatch(runText, /^\s*(printenv|env|export)\b/m);
    assert.doesNotMatch(
      runText,
      /grave-snapshotter-cli|claimsPublishCli|claimsRevalidationCli|getGenesisHash/,
    );
    assert.doesNotMatch(runText, /\b(curl|wget|fetch\(|https\.request|http\.request)\b/);
  });

  test("fails closed when SNAPSHOTTER_RPC_URL is missing, empty, or whitespace-only", () => {
    for (const bad of [undefined, "", "   ", "\t\n"]) {
      const res = runPreflightScript(script, { SNAPSHOTTER_RPC_URL: bad });
      assert.equal(res.status, 1);
      assert.equal(res.stdout, "");
      assert.match(res.stderr, SAFE_FAIL_STDERR_RE);
    }
  });

  test("fails closed on malformed, non-http(s), or hostname-less URLs with static error", () => {
    const cases = [
      "not-a-url",
      "ws://rpc.example.com",
      "wss://rpc.example.com",
      "ftp://rpc.example.com",
      "file:///tmp/rpc",
      "https://",
      "http://:8899",
    ];
    for (const bad of cases) {
      const res = runPreflightScript(script, { SNAPSHOTTER_RPC_URL: bad });
      assert.equal(res.status, 1, `expected failure for ${bad}`);
      assert.equal(res.stdout, "");
      assert.match(res.stderr, SAFE_FAIL_STDERR_RE);
    }
  });

  test("prints only lowercase hostname and never leaks credentials, path, query, or fragment", () => {
    const cases: Array<{ url: string; expectedHost: string; forbidden: string[] }> = [
      {
        url: "https://MainNet.Helius-RPC.Example/?api-key=TEST_SYNTHETIC_KEY_123",
        expectedHost: "mainnet.helius-rpc.example",
        forbidden: ["api-key", "TEST_SYNTHETIC_KEY_123", "https://", "MainNet"],
      },
      {
        url:
          "http://synth_user:SYNTH_PASS_999@Alt-Node.Invalid:8899" +
          "/v1/SECRET_PATH_TOKEN?token=Q_SECRET_456#FRAG_SECRET_789",
        expectedHost: "alt-node.invalid",
        forbidden: [
          "synth_user",
          "SYNTH_PASS_999",
          "8899",
          "/v1/SECRET_PATH_TOKEN",
          "SECRET_PATH_TOKEN",
          "token=Q_SECRET_456",
          "Q_SECRET_456",
          "FRAG_SECRET_789",
          "http://",
        ],
      },
    ];

    for (const { url, expectedHost, forbidden } of cases) {
      const res = runPreflightScript(script, { SNAPSHOTTER_RPC_URL: url });
      assert.equal(res.status, 0);
      assert.equal(res.stderr, "");
      assert.equal(
        res.stdout,
        `${SAFE_PASS_HEADER}SNAPSHOTTER_RPC_URL_HOSTNAME: ${expectedHost}\n`,
      );
      for (const secretPart of forbidden) {
        assert.ok(
          !res.stdout.includes(secretPart) && !res.stderr.includes(secretPart),
          `output must not contain ${secretPart}`,
        );
      }
    }
  });
});
