// SPDX-License-Identifier: Apache-2.0
//
// claims-snapshot.yml — producer-workflow validation (workstream D,
// I-06). YAML parsing alone proves nothing about behavior, so these
// tests pin the SECURITY-CRITICAL structure of the companion producer
// workflow:
//
//   * the workflow `name` is exactly `grave-snapshotter-cli` — the
//     identity the indexer publication pipeline pins as
//     GY_CLAIMS_PRODUCER_WORKFLOW (a rename on either side breaks the
//     handoff FAIL-CLOSED, which is the intent);
//   * workflow_dispatch is the ONLY trigger (no push/PR/schedule
//     producer runs);
//   * least-privilege permissions (contents: read, nothing else);
//   * FAIL-CLOSED BRANCH GATE (P125-01): the FIRST step rejects every
//     dispatch whose github.ref is not exactly refs/heads/main — proven
//     BEHAVIORALLY by executing the extracted gate script (feature
//     branch / tag ref ⇒ non-zero exit; main ⇒ passes) — and the gate
//     runs before checkout, build, and any RPC access;
//   * REQUIRED governed inputs, fail-closed on empty/missing — the
//     sink ledger and the RPC secret gate run immediately after, still
//     before build and before any network call;
//   * the RPC URL crosses into the shell ONLY as env, is consumed only
//     as a quoted "$SNAP_RPC_URL", and is never echoed;
//   * no dispatch input or secret reaches a run script via ${{ }}
//     interpolation (static injection check);
//   * the build is pinned (toolchain 1.91.1 = rust-toolchain.toml,
//     `cargo build --release --locked`);
//   * the real CLI runs with `--lock-evidence rpc` and
//     `--sink-ledger` (never silently empty);
//   * the Actions artifact is named EXACTLY `claims-artifact.json` (the
//     name the indexer handoff retrieves) with if-no-files-found: error;
//   * third-party actions are pinned to full commit SHAs;
//   * NO release, ref, push, or transaction commands exist anywhere in
//     the file (artifact-only, read-only safety envelope).
//
// KNOWN LIMITATION (stated explicitly): these tests inspect DECLARED
// structure, not GitHub's runtime behavior. The fail-closed gate order,
// secret masking, and artifact upload behavior rest on documented
// GitHub Actions semantics; the workflow's own end-to-end behavior is
// demonstrated separately (see docs/claims-snapshot-workflow.md).

import { describe, test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

interface Workflow {
  name: string;
  on: Record<string, unknown>;
  permissions: Record<string, string>;
  concurrency?: { group: string; "cancel-in-progress": boolean };
  jobs: Record<
    string,
    {
      name?: string;
      permissions?: Record<string, string>;
      steps: Array<Record<string, unknown>>;
    }
  >;
}

const WORKFLOW_PATH = "../../.github/workflows/claims-snapshot.yml";

function loadWorkflow(): Workflow {
  const raw = readFileSync(new URL(WORKFLOW_PATH, import.meta.url), "utf8");
  const json = execFileSync(
    "python3",
    [
      "-c",
      "import sys,yaml,json;d=yaml.safe_load(sys.stdin.read());\nif True in d: d['on']=d.pop(True)\nprint(json.dumps(d))",
    ],
    { encoding: "utf8", maxBuffer: 8 * 1024 * 1024, input: raw },
  );
  return JSON.parse(json) as Workflow;
}

/** All shell snippets the job runs (run: blocks), in order. */
function runBlocks(job: Workflow["jobs"][string]): string[] {
  return job.steps.filter((s) => typeof s["run"] === "string").map((s) => s["run"] as string);
}

function stepEnv(step: Record<string, unknown>): Record<string, unknown> {
  return ((step["env"] ?? {}) as Record<string, unknown>) ?? {};
}

describe("claims-snapshot producer workflow — security-critical structure (I-06)", () => {
  const raw = readFileSync(new URL(WORKFLOW_PATH, import.meta.url), "utf8");
  const wf = loadWorkflow();
  const job = wf.jobs["snapshot"];
  assert.ok(job, "the snapshot job exists");

  test("the workflow name is EXACTLY grave-snapshotter-cli (indexer pin lock-step)", () => {
    assert.equal(wf.name, "grave-snapshotter-cli");
  });

  test("workflow_dispatch is the ONLY trigger; all governed inputs are required", () => {
    assert.deepEqual(Object.keys(wf.on), ["workflow_dispatch"]);
    const inputs =
      (wf.on["workflow_dispatch"] as { inputs?: Record<string, unknown> }).inputs ?? {};
    for (const required of ["pool", "amm", "lp_mint", "commitment", "sink_ledger"]) {
      const input = inputs[required] as { required?: boolean } | undefined;
      assert.ok(input, `input ${required} exists`);
      assert.equal(input.required, true, `input ${required} is required`);
    }
    const commitment = inputs["commitment"] as { type?: string; options?: string[] };
    assert.equal(commitment.type, "choice");
    assert.deepEqual(
      commitment.options,
      ["confirmed", "finalized"],
      "commitment never defaults; unsupported levels impossible",
    );
  });

  test("least-privilege permissions: contents read ONLY, job-level grants nothing more", () => {
    assert.deepEqual(wf.permissions, { contents: "read" });
    assert.equal(job.permissions, undefined, "the job does not elevate permissions");
  });

  test("the fail-closed BRANCH gate is step 1 and the input gate step 2 — both before checkout/build", () => {
    const steps = job.steps;
    const branchIdx = steps.findIndex((s) => String(s["name"] ?? "").includes("main branch"));
    const gateIdx = steps.findIndex((s) => String(s["name"] ?? "").includes("required inputs"));
    assert.equal(branchIdx, 0, "the branch gate (P125-01) is step 1");
    assert.equal(gateIdx, 1, "the input gate is step 2, immediately after the branch gate");
    const checkoutIdx = steps.findIndex((s) =>
      String(s["uses"] ?? "").startsWith("actions/checkout"),
    );
    const buildIdx = steps.findIndex((s) =>
      (s["name"] as string | undefined)?.includes("Build grave-snapshotter-cli"),
    );
    assert.ok(
      branchIdx < checkoutIdx && branchIdx < buildIdx,
      "the branch gate runs before checkout and build",
    );
    assert.ok(
      checkoutIdx > gateIdx && buildIdx > gateIdx,
      "input gate runs before checkout and build",
    );

    // Branch gate structure: github.ref crosses into the shell ONLY as
    // env, is compared by EXACT equality against refs/heads/main, and
    // exits non-zero otherwise (an explicit failure, never a skip).
    const branchStep = steps[branchIdx]!;
    const branchEnv = stepEnv(branchStep);
    assert.equal(branchEnv["EXPECTED_REF"], "refs/heads/main");
    assert.equal(branchEnv["ACTUAL_REF"], "${{ github.ref }}");
    const branchRun = runBlocks(job)[0]!;
    assert.ok(!branchRun.includes("${{"), "no expression inside the branch-gate script");
    assert.ok(
      branchRun.includes('"$ACTUAL_REF" = "$EXPECTED_REF"'),
      "the ref is compared by exact equality",
    );
    assert.ok(branchRun.includes("exit 1"), "a non-main ref is an explicit failure (never a skip)");
    assert.ok(branchStep["if"] === undefined, "no job/step `if` — a skip would look like success");

    // Input gate structure (unchanged by P125-01).
    const gateRun = runBlocks(job)[1]!;
    for (const check of [
      "SNAP_POOL",
      "SNAP_AMM",
      "SNAP_LP_MINT",
      "SNAP_COMMITMENT",
      "SNAP_SINK_LEDGER",
      "SNAP_RPC_URL",
    ]) {
      assert.ok(gateRun.includes(check), `the gate checks ${check}`);
    }
    assert.ok(/sink_ledger is required/.test(gateRun), "an empty sink ledger is refused");
    assert.ok(
      /SNAPSHOTTER_RPC_URL secret is not configured/.test(gateRun),
      "a missing RPC secret is refused",
    );
  });

  // ── P125-01 REGRESSION: the branch gate is executed BEHAVIORALLY.
  // The extracted step script runs under bash with a controlled
  // ACTUAL_REF; a feature-branch (or tag) dispatch must exit non-zero
  // with an explicit FAIL-CLOSED rejection.
  function runBranchGate(actualRef: string): { status: number; stderr: string } {
    const branchStep = job.steps[0]!;
    assert.ok(
      String(branchStep["name"] ?? "").includes("main branch"),
      "step 1 is the branch gate",
    );
    const script = String(branchStep["run"]);
    try {
      const out = execFileSync("bash", ["-c", script], {
        encoding: "utf8",
        env: { ...process.env, ACTUAL_REF: actualRef, EXPECTED_REF: "refs/heads/main" },
        stdio: ["ignore", "pipe", "pipe"],
      });
      return { status: 0, stderr: String(out) };
    } catch (err) {
      const e = err as { status?: number; stderr?: string | Buffer };
      return { status: e.status ?? -1, stderr: String(e.stderr ?? "") };
    }
  }

  test("REGRESSION (P125-01): a feature-branch dispatch is REJECTED by the branch gate", () => {
    const feature = runBranchGate("refs/heads/feat/claims-improvements");
    assert.notEqual(feature.status, 0, "a feature-branch ref must exit non-zero");
    assert.ok(
      feature.stderr.includes("FAIL-CLOSED"),
      "the failure is an explicit fail-closed rejection",
    );
    assert.ok(
      feature.stderr.includes("refs/heads/main"),
      "the refusal names the required protected ref",
    );
    const tag = runBranchGate("refs/tags/v1.2.3");
    assert.notEqual(tag.status, 0, "a tag ref must also be refused");
    const prRef = runBranchGate("refs/pull/125/merge");
    assert.notEqual(prRef.status, 0, "a PR merge ref must also be refused");
  });

  test("REGRESSION (P125-01): the protected main-branch dispatch passes the branch gate", () => {
    const main = runBranchGate("refs/heads/main");
    assert.equal(main.status, 0, "the protected main ref passes the gate");
  });

  test("the RPC URL crosses into the shell ONLY as env, consumed quoted, never echoed", () => {
    const cliStep = job.steps.find((s) =>
      (s["name"] as string | undefined)?.includes("Run grave-snapshotter-cli"),
    );
    assert.ok(cliStep, "the CLI step exists");
    const env = stepEnv(cliStep);
    assert.equal(env["SNAP_RPC_URL"], "${{ secrets.SNAPSHOTTER_RPC_URL }}");
    const run = String(cliStep["run"]);
    assert.ok(run.includes('"$SNAP_RPC_URL"'), "the RPC URL is consumed as a quoted env var");
    assert.ok(!run.includes("${{"), "no expression inside the run script");
    // The URL is never echoed anywhere in the workflow.
    for (const line of raw.split("\n")) {
      if (line.includes("SNAP_RPC_URL") || line.includes("SNAPSHOTTER_RPC_URL")) {
        assert.ok(!/\becho\b/.test(line), `the RPC URL is never echoed: ${line.trim()}`);
      }
    }
    // The CLI consumes the URL only via --url "$SNAP_RPC_URL".
    assert.ok(run.includes('--url "$SNAP_RPC_URL"'));
  });

  test("no dispatch input or secret is interpolated into any run script", () => {
    for (const run of runBlocks(job)) {
      assert.ok(!run.includes("${{"), `expression inside a run block: ${run.slice(0, 80)}`);
    }
  });

  test("the real CLI runs with mandatory locker evidence and governed sink ledger", () => {
    const run = runBlocks(job).find((r) => r.includes("--out claims-artifact.json"));
    assert.ok(run, "the CLI invocation exists");
    assert.ok(run.includes("--lock-evidence rpc"), "RPC-backed locker evidence is mandatory");
    assert.ok(
      run.includes("--sink-ledger sink-ledger.json"),
      "the governed sink ledger is applied",
    );
    assert.ok(run.includes("--out claims-artifact.json"), "the artifact path is deterministic");
  });

  test("the build is pinned: toolchain 1.91.1 + --locked + exact package/bin targets", () => {
    const toolchainStep = job.steps.find((s) =>
      String(s["uses"] ?? "").startsWith("dtolnay/rust-toolchain"),
    );
    assert.ok(toolchainStep, "the toolchain step exists");
    assert.equal(
      (toolchainStep["with"] as Record<string, unknown>)["toolchain"],
      "1.91.1",
      "matches rust-toolchain.toml",
    );
    const build = runBlocks(job).find((r) => r.includes("cargo build"));
    assert.ok(build?.includes("--locked"), "the build honors the committed Cargo.lock");
    assert.ok(
      build?.includes("-p grave-snapshotter --bin grave-snapshotter-cli"),
      "the exact producer binary is built",
    );
  });

  test("the Actions artifacts are named EXACTLY claims-artifact.json + sink-ledger.json with if-no-files-found: error", () => {
    const uploads = job.steps.filter((s) =>
      String(s["uses"] ?? "").startsWith("actions/upload-artifact"),
    );
    // R4 (D5 sink-ledger transport): artifact + provenance + the governed
    // sink ledger (retrieved by the indexer handoff from the SAME run).
    assert.equal(uploads.length, 3, "artifact + provenance + sink-ledger uploads exist");
    const names = uploads.map((u) => (u["with"] as Record<string, unknown>)["name"]);
    assert.ok(
      names.includes("claims-artifact.json"),
      "the handoff artifact name matches the indexer pin (GY_CLAIMS_ARTIFACT_NAME)",
    );
    assert.ok(
      names.includes("sink-ledger.json"),
      "the governed sink ledger is transported under its pinned name (indexer handoff R4)",
    );
    for (const u of uploads) {
      assert.equal(
        (u["with"] as Record<string, unknown>)["if-no-files-found"],
        "error",
        "an incomplete upload can never look like success",
      );
    }
  });

  test("every third-party action is pinned to a full commit SHA", () => {
    for (const s of job.steps) {
      const uses = String(s["uses"] ?? "");
      if (uses.length === 0) continue;
      assert.match(uses, /@[0-9a-f]{40}/, `action pinned to a full SHA: ${uses}`);
    }
  });

  test("NO release, ref, push, or transaction commands exist anywhere (artifact-only envelope)", () => {
    // Checked against EXECUTABLE content only (run blocks + action refs);
    // comments are documentation, not behavior.
    const executable = [...runBlocks(job), ...job.steps.map((s) => String(s["uses"] ?? ""))].join(
      "\n",
    );
    const banned = [
      "gh release",
      "git push",
      "git tag",
      "POST /git/tags",
      "git/refs",
      "anchor build",
      "solana-keygen",
      "solana program deploy",
      "sendTransaction",
      "send-transaction",
      "salvage",
    ];
    for (const b of banned) {
      assert.ok(!executable.includes(b), `banned command absent from executable content: ${b}`);
    }
  });

  test("a provenance sidecar records the exact producer commit and run identity", () => {
    const provStep = job.steps.find((s) =>
      (s["name"] as string | undefined)?.includes("provenance"),
    );
    assert.ok(provStep, "the provenance step exists");
    const run = String(provStep["run"]);
    for (const field of [
      "producer_commit_sha",
      "run_id",
      "toolchain",
      "artifact_sha256",
      "artifact_byte_length",
      "sink_ledger_input_sha256",
    ]) {
      assert.ok(run.includes(field), `provenance records ${field}`);
    }
    const env = stepEnv(provStep);
    assert.equal(env["PRODUCER_COMMIT"], "${{ github.sha }}", "the commit is the dispatch commit");
    assert.equal(env["RUN_ID"], "${{ github.run_id }}", "the run identity is recorded");
  });
});
