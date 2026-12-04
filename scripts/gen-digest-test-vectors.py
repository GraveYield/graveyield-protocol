#!/usr/bin/env python3
"""Generate committed test vectors for the GY-D5-AGENT-REVIEW-001 §6 digest
recipes (evidence-bundle digest + attestation-record digest) and write them
into docs/ops/manifest-test-vectors.json.

Run from the repository root: python3 scripts/gen-digest-test-vectors.py
followed by `npx prettier --write docs/ops/manifest-test-vectors.json`
(CI enforces prettier formatting via `pnpm fmt:ts:check`). The script is
idempotent: the description sentence is appended only when absent, and the
digest values are deterministic. (This is a maintenance script, not part
of CI.)
"""

import hashlib
import importlib.util
import json
import shutil
import subprocess
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
VECTORS_PATH = REPO_ROOT / "docs" / "ops" / "manifest-test-vectors.json"

spec = importlib.util.spec_from_file_location(
    "gy_validator", REPO_ROOT / "scripts" / "validate-locker-docs-schemas.py"
)
mod = importlib.util.module_from_spec(spec)
sys.modules["gy_validator"] = mod
spec.loader.exec_module(mod)

jcs_canonicalize = mod.jcs_canonicalize
BUNDLE_DIGEST_SCHEMA = "graveyield.d5-evidence-bundle-digest.v1"


def bundle_digest(files):
    entries = sorted(
        (
            {"path": f["path"], "byte_length": f["byte_length"], "sha256": f["sha256"]}
            for f in files
        ),
        key=lambda entry: entry["path"].encode("utf-8"),
    )
    preimage = {
        "schema": BUNDLE_DIGEST_SCHEMA,
        "file_count": len(entries),
        "files": entries,
    }
    canonical = jcs_canonicalize(preimage)
    digest = hashlib.sha256(canonical.encode("utf-8")).hexdigest()
    return digest, canonical


def h(seed: str) -> str:
    """Deterministic synthetic 32-byte content digest for vector inputs."""
    return hashlib.sha256(seed.encode("utf-8")).hexdigest()


# D-V1: three-file frozen bundle, entries deliberately listed out of path
# order to pin the UTF-8 path sorting rule.
FILES_V1 = [
    {
        "path": "03-reconciliation/gy-locker-screening-run1.json",
        "byte_length": 4821,
        "sha256": h("03-reconciliation/gy-locker-screening-run1.json"),
    },
    {
        "path": "01-producer-run/claims-artifact.json",
        "byte_length": 1536,
        "sha256": h("01-producer-run/claims-artifact.json"),
    },
    {
        "path": "02-revalidation/claims-artifact-revalidation.json",
        "byte_length": 907,
        "sha256": h("02-revalidation/claims-artifact-revalidation.json"),
    },
]

# D-V2: D-V1 plus a zero-byte file (SHA-256 of the empty string) and a file
# whose path sorts before every other entry.
EMPTY_SHA256 = hashlib.sha256(b"").hexdigest()
FILES_V2 = FILES_V1 + [
    {
        "path": "05-publication-readback/stable-pointer.json",
        "byte_length": 0,
        "sha256": EMPTY_SHA256,
    },
    {
        "path": "04-fail-closed-demonstrations/operational-cases.md",
        "byte_length": 21436,
        "sha256": h("04-fail-closed-demonstrations/operational-cases.md"),
    },
]

RECORD_V3 = (
    "# Independent review report (EXAMPLE VECTOR)\n\n"
    "reviewer_kind: independent-agent\n"
    "agent_identity: EXAMPLE independent review agent (separate invocation)\n"
    "agent_model_version: EXAMPLE model/example-reviewer-1\n"
    "reviewer_invocation_identity: EXAMPLE invocation-2026-12-04-reviewer-1\n"
    "review_scope: EXAMPLE frozen pre-review bundle; R2 re-executed; R3-R4 sampled\n"
    "review_procedure: EXAMPLE GY-D5-REVIEW-RUBRIC v1.0.0\n"
    "evidence_bundle_digest_sha256: EXAMPLE-BOUND-AT-REVIEW-TIME\n"
    "findings: EXAMPLE no tampering detected; frozen bundle digest reproduced\n"
    "verdict: EXAMPLE PASS-within-queried-inventory (never an owner approval)\n"
    "not_witnessed: EXAMPLE the reviewer did not witness the producer run\n"
    "integrity_limits_note: digests are integrity references only\n"
)

RECORD_V3_SELF_REF = RECORD_V3 + (
    "attestation_record_digest_sha256: EXAMPLE-IF-A-RECORD-CARRIED-ITS-OWN-DIGEST\n"
)

REVISION_2_SENTENCE = (
    " Revision 2 (2026-12-04) adds bundle_digest_vectors and"
    " attestation_record_vectors pinning the non-circular digest recipes of"
    " docs/decisions/GY-D5-AGENT-REVIEW-001.md §6: the evidence-bundle digest"
    " (RFC 8785 canonicalization of {schema: graveyield.d5-evidence-bundle-digest.v1,"
    " file_count, files[]} over the frozen pre-review bundle, entries sorted by UTF-8"
    " relative path) and the attestation-record digest (SHA-256 of the record's exact"
    " UTF-8 bytes; the record never contains its own digest)."
)


def build():
    doc = json.loads(VECTORS_PATH.read_text())
    # Idempotent: append the revision sentence only when not already present,
    # so repeated runs never duplicate it.
    description = doc["description"].rstrip()
    if REVISION_2_SENTENCE.strip() not in description:
        doc["description"] = description + REVISION_2_SENTENCE

    bundle_vectors = []
    for name, files in (("D-V1", FILES_V1), ("D-V2", FILES_V2)):
        digest, canonical = bundle_digest(files)
        bundle_vectors.append(
            {
                "name": name,
                "note": (
                    "Frozen pre-review bundle file entries, deliberately listed out of"
                    " path order; the recipe sorts entries by UTF-8 relative path and"
                    " RFC 8785-canonicalizes the preimage object"
                    " graveyield.d5-evidence-bundle-digest.v1"
                    " (GY-D5-AGENT-REVIEW-001 §6.2)."
                ),
                "files": files,
                "expected_preimage_canonical": canonical,
                "expected_preimage_byte_length": len(canonical.encode("utf-8")),
                "expected_sha256": digest,
            }
        )

    record_vectors = [
        {
            "name": "D-V3",
            "note": (
                "Attestation-record digest: SHA-256 over the record's exact UTF-8"
                " bytes, no canonicalization; the record contains NO field carrying"
                " its own digest (GY-D5-AGENT-REVIEW-001 §6.3)."
            ),
            "record_utf8": RECORD_V3,
            "expected_sha256": hashlib.sha256(RECORD_V3.encode("utf-8")).hexdigest(),
            "expected_byte_length": len(RECORD_V3.encode("utf-8")),
        },
        {
            "name": "D-V4",
            "note": (
                "Non-circularity demonstration: the SAME record text with a"
                " self-referential attestation_record_digest field appended hashes to a"
                " DIFFERENT value than D-V3 — a record containing its own digest could"
                " never verify, which is why §6.3 forbids it."
            ),
            "record_utf8": RECORD_V3_SELF_REF,
            "expected_sha256": hashlib.sha256(
                RECORD_V3_SELF_REF.encode("utf-8")
            ).hexdigest(),
            "expected_byte_length": len(RECORD_V3_SELF_REF.encode("utf-8")),
        },
    ]

    doc["bundle_digest_vectors"] = bundle_vectors
    doc["attestation_record_vectors"] = record_vectors

    # Write the values deterministically, then normalize formatting with
    # prettier (CI runs `pnpm fmt:ts:check` = `prettier --check .` over the
    # whole repository, including this JSON file). If prettier is not
    # available locally, tell the maintainer to run it before committing.
    raw = json.dumps(doc, indent=2, ensure_ascii=False) + "\n"
    VECTORS_PATH.write_text(raw, encoding="utf-8")
    formatted = False
    try:
        subprocess.run(
            ["npx", "--no-install", "prettier", "--write", str(VECTORS_PATH)],
            check=True,
            capture_output=True,
            text=True,
        )
        formatted = True
        print("formatted with: npx prettier --write")
    except (OSError, subprocess.CalledProcessError) as exc:
        print(
            "WARNING: prettier formatting failed (%s); run `pnpm fmt:ts`"
            " (or `npx prettier --write docs/ops/manifest-test-vectors.json`)"
            " before committing — CI enforces prettier formatting." % exc.__class__.__name__
        )
    for v in bundle_vectors:
        print(f"{v['name']}: bundle digest {v['expected_sha256']}")
    for v in record_vectors:
        print(f"{v['name']}: record digest {v['expected_sha256']}")
    print("written:", VECTORS_PATH)


if __name__ == "__main__":
    build()
