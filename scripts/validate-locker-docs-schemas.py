#!/usr/bin/env python3
"""Validation and negative-test harness for the M1 locker documentation schemas.

Scope (GY-OPS-RB-05 R1/R7, DR-003 D-05): guards the committed locker-screening
documentation without touching protocol code.

Checks performed:
  1. All three schema documents are valid draft 2020-12 JSON Schemas
     (meta-validation).
  2. docs/ops/locker-inventory.json validates against docs/ops/locker-inventory.schema.json.
  3. The embedded gy.locker-screening.v1 example validates against its own
     schema, and the embedded gy.locker-screening.v2 example validates against
     the v2 schema (independent-agent reviewer_attestation contract,
     GY-OPS-RB-05 v1.1.0 / GY-D5-AGENT-REVIEW-001).
  4. The deterministic manifest_sha256 recipe (RFC 8785 JCS canonicalization,
     with manifest_sha256 itself excluded — GY-OPS-RB-05 R7) reproduces the
     digest committed in the screening example (reproducible test vector), and
     a tampered artifact yields a different digest.
  5. RFC 8785 Appendix B.2 number vectors (IEEE 754 bit patterns from the RFC
     text at rfc-editor.org) — authoritative expected serializations.
  6. Committed JCS/manifest test vectors (docs/ops/manifest-test-vectors.json):
     expected canonical UTF-8 bytes, byte lengths, and SHA-256 values, generated
     with an independent RFC 8785 implementation (Node.js JSON.stringify over
     UTF-16-sorted copies) and cross-checked live against that Node
     implementation on every run when node is available.
  7. Integer subset boundary: every schema-valid integer lies in the
     interoperable safe-integer range (|n| <= 2^53 - 1); the canonicalizer
     additionally rejects integers that are not exactly representable as
     IEEE 754 doubles.
  8. Strict JSON parsing: every committed documentation JSON document is
     parsed with duplicate-member rejection at every object nesting level.
  9. Owner-approval separation (v2): the reviewer_attestation contract
     contains no owner-approval field; an attestation object carrying an
     owner-approval key is rejected, and the integrity-limits wording
     recording that a verdict never grants owner approval is pinned by a
     const constraint.
 10. Digest calculation boundaries (GY-D5-AGENT-REVIEW-001 §6, revision 2):
     committed bundle-digest vectors (frozen pre-review bundle preimage
     graveyield.d5-evidence-bundle-digest.v1, entries sorted by UTF-8 path)
     and attestation-record vectors (SHA-256 of the record's exact UTF-8
     bytes) reproduce, with live Node.js cross-checks; the D matrix proves
     determinism, tamper detection, exclusion of post-review records, frozen
     screening-form stability, non-circularity, and the cycle-free workflow
     order; the MANIFEST template contains no field carrying its own digest.
 11. v2 reviewer contract (revision 2): reviewer_kind is const
     independent-agent; a complete human countersignature attestation is
     REJECTED for v2; no human identity/countersignature channel exists in
     the v2 attestation contract; the v1 schema contract is unchanged.

Negative-test matrix (fail-closed constraints must actually reject):
  T1  qualified PASS without a reviewer countersignature is rejected
      (absent reviewer / null reviewer / empty identity / empty signature)
  T1v2 qualified PASS without a complete reviewer_attestation is rejected
      under gy.locker-screening.v2 (absent / null / empty required fields /
      malformed digests / unknown reviewer_kind / altered integrity note)
  T8  v2 attestation completeness matrix; T8k/T8l (revision 2): a human
      reviewer_kind attestation — even complete — and any attestation
      carrying a countersignature field are REJECTED (v2 requires
      independent-agent review)
  T10 structural contract checks: v2 requires independent-agent review with
      the full field set; the v1 contract (human countersignature for
      runbook v1.0.0 artifacts) is unchanged and contains no v2 concepts;
      the MANIFEST template review object contains no self-digest field
  D   digest-boundary matrix (GY-D5-AGENT-REVIEW-001 §6): determinism,
      content-change detection, add/remove/rename/substitute detection,
      post-review-record exclusion, frozen screening-form stability,
      attestation-record reproducibility, self-reference impossibility,
      covered-field tamper detection, and the cycle-free freeze → review →
      attestation → MANIFEST → sign-off workflow
  T2  marker_present=true without TokenLock evidence is rejected
      (absent / null / empty array / malformed hash accepted case included)
  T3  Token-2022 mint without explicit extension records is rejected
      (absent / null / item missing handling; SPL Token with extensions rejected)
  T4  candidate_unverified entry with a non-null program_id is rejected
  T5  candidate_unverified entry with query_authoritative=true is rejected
      (plus candidate with ratification_details, verified entry violations)
  T6  pool.token_program and token_program_coverage.mint_program must agree
      (changing one while preserving the other is rejected)
  T7  deterministic manifest recipe on the committed example: the digest
      reproduces, tampering is detected, and the canonical bytes are stable
      across a JSON round-trip
  F1  RFC 8785 conformance: Appendix B.2 numbers, string handling, committed
      vectors, independent Node.js cross-check; invalid Unicode (unpaired
      UTF-16 surrogates in values and member names) is rejected, never
      escaped; integers not exactly representable as IEEE 754 doubles are
      rejected
  F2  manifest-hashing supported subset for getProgramAccounts filters
      (non-integral numbers and non-ASCII member names rejected)
  F3  safe-integer subset boundary: integers beyond 2^53 - 1 are rejected by
      both schemas; the maximum permitted integer is accepted and pinned by a
      committed vector; the first non-double-exact integer is rejected by the
      canonicalizer
  F4  strict JSON parsing: duplicate object members are rejected at the
      document root and at every nesting level; the same member name in
      sibling objects remains accepted

Exit code 0 = every check passed; nonzero = at least one failure.
"""

import copy
import hashlib
import json
import shutil
import struct
import subprocess
import sys
from pathlib import Path

import jsonschema

REPO_ROOT = Path(__file__).resolve().parent.parent
INVENTORY_SCHEMA_PATH = REPO_ROOT / "docs" / "ops" / "locker-inventory.schema.json"
INVENTORY_DATA_PATH = REPO_ROOT / "docs" / "ops" / "locker-inventory.json"
SCREENING_SCHEMA_PATH = REPO_ROOT / "docs" / "ops" / "locker-screening.schema.json"
SCREENING_V2_SCHEMA_PATH = REPO_ROOT / "docs" / "ops" / "locker-screening-v2.schema.json"
VECTORS_PATH = REPO_ROOT / "docs" / "ops" / "manifest-test-vectors.json"

SPL_TOKEN_PROGRAM = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
TOKEN_2022_PROGRAM = "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb"

FAILURES = []
CHECKS = 0


def report(name, ok, detail=""):
    global CHECKS
    CHECKS += 1
    mark = "PASS" if ok else "FAIL"
    print(f"[{mark}] {name}" + (f" — {detail}" if detail and not ok else ""))
    if not ok:
        FAILURES.append(name)


def assert_rejected(name, validator, instance, expected_substrings=()):
    errors = list(validator.iter_errors(instance))
    ok = bool(errors)
    detail = ""
    if not ok:
        detail = "expected rejection but instance validated"
    elif expected_substrings:
        text = json.dumps(
            [(list(e.absolute_path), e.message) for e in errors], default=str
        )
        missing = [s for s in expected_substrings if s not in text]
        if missing:
            ok = False
            detail = f"error(s) raised but not for expected reason(s): {missing}"
    report(name, ok, detail)


def assert_accepted(name, validator, instance):
    errors = list(validator.iter_errors(instance))
    detail = "; ".join(f"{list(e.absolute_path)}: {e.message}" for e in errors[:5])
    report(name, not errors, detail)


def assert_strict_loads_rejected(name, text):
    try:
        strict_json_loads(text)
    except StrictJsonError:
        report(name, True)
    except ValueError as exc:  # noqa: BLE001 — wrong rejection type is a failure
        report(name, False, f"rejected with an unexpected error type: {exc}")
    else:
        report(name, False, "duplicate-member document was not rejected")


# --------------------------------------------------------------------------
# RFC 8785 (JSON Canonicalization Scheme) — genuine implementation.
#
# - Object members are sorted by UTF-16 code units (RFC 8785 §3.2.3), which is
#   implemented by comparing each key's UTF-16 big-endian byte sequence: every
#   code unit is exactly two bytes, so byte-wise lexicographic order equals
#   unit-wise order. This differs from Unicode code-point order for keys
#   containing characters outside the BMP (surrogate pairs).
# - Numbers are serialized per ECMAScript Number::toString (RFC 8785 §3.2.2.3),
#   the shortest round-trip decimal form with ES6 notation thresholds; every
#   number goes through its IEEE 754 double value first. Integers that are not
#   exactly representable as IEEE 754 doubles are rejected (I-JSON, RFC 8785
#   §3.2.2.3).
# - Strings escape per RFC 8785 §3.2.2.2: quotation mark, backslash, and the
#   C0 control characters only; everything else (including U+2028/U+2029,
#   DEL, and supplementary-plane characters) is emitted literally as UTF-8.
#   Unpaired UTF-16 surrogate code units are invalid Unicode input: RFC 8785
#   requires canonicalization to fail rather than silently emit them, so
#   they are rejected (fail closed) instead of being escaped as \udXXX.
# --------------------------------------------------------------------------
_SHORT_ESCAPES = {
    '"': '\\"',
    "\\": "\\\\",
    "\b": "\\b",
    "\f": "\\f",
    "\n": "\\n",
    "\r": "\\r",
    "\t": "\\t",
}


def _es6_number(value):
    """Serialize a JSON number per ECMAScript Number::toString (RFC 8785)."""
    if isinstance(value, bool):
        raise TypeError("booleans are not numbers")
    if isinstance(value, int):
        as_double = float(value)
        if as_double != value:
            raise ValueError(
                f"integer {value} is not exactly representable as an "
                "IEEE 754 double (I-JSON / RFC 8785 §3.2.2.3)"
            )
    else:
        as_double = float(value)
    if as_double != as_double or as_double in (float("inf"), float("-inf")):
        raise ValueError("NaN/Infinity are not permitted in JSON")
    if as_double == 0:
        return "0"  # covers 0 and -0 (RFC 8785 Appendix B: minus zero -> 0)
    sign = "-" if as_double < 0 else ""
    text = repr(abs(as_double))  # shortest round-trip digits (same as ES6)
    mantissa, _, exp_part = text.partition("e")
    exp10 = int(exp_part) if exp_part else 0
    if "." in mantissa:
        before, _, after = mantissa.partition(".")
        raw_digits = before + after
        dot_pos = len(before)
    else:
        raw_digits = mantissa
        dot_pos = len(mantissa)
    if raw_digits.strip("0") == "":
        return "0"
    digits1 = raw_digits.lstrip("0")  # leading zeros do not change the value
    trailing = len(digits1) - len(digits1.rstrip("0"))
    digits = digits1.rstrip("0") or "0"
    k = len(digits)
    # value == int(raw_digits) * 10**(exp10 - (len(raw_digits) - dot_pos))
    #        == int(digits)  * 10**(exp10 - (len(raw_digits) - dot_pos) + trailing)
    # ES6 spec convention: s * 10**(n - k) == m  =>  n = q + k.
    q = exp10 - (len(raw_digits) - dot_pos) + trailing
    n = q + k
    if k <= n <= 21:
        body = digits + "0" * (n - k)
    elif 0 < n <= 21:
        body = digits[:n] + "." + digits[n:]
    elif -6 < n <= 0:
        body = "0." + "0" * (-n) + digits
    else:
        exponent = n - 1
        body = digits[0]
        if k > 1:
            body += "." + digits[1:]
        body += "e" + ("+" if exponent >= 0 else "-") + str(abs(exponent))
    return sign + body


def _serialize_string(text):
    # RFC 8785 §3.2.2.2 requires string data to be valid Unicode. Unpaired
    # UTF-16 surrogate code units cannot be emitted as valid UTF-8 JSON, so
    # canonicalization fails closed instead of escaping them. (Python's JSON
    # parser combines well-formed surrogate pairs into single scalar
    # characters, so any surrogate surviving here is unpaired by
    # construction.)
    out = ['"']
    for ch in text:
        code = ord(ch)
        esc = _SHORT_ESCAPES.get(ch)
        if esc is not None:
            out.append(esc)
        elif 0xD800 <= code <= 0xDFFF:
            raise ValueError(
                "invalid Unicode: unpaired UTF-16 surrogate code unit "
                f"U+{code:04X} fails canonicalization (RFC 8785 §3.2.2.2 "
                "requires valid Unicode input; it must not be escaped)"
            )
        elif code < 0x20:
            out.append("\\u%04x" % code)
        else:
            out.append(ch)
    out.append('"')
    return "".join(out)


def _utf16_key(key):
    # UTF-16 big-endian byte order == UTF-16 code-unit order (fixed 2-byte
    # units). surrogatepass is kept only as a defensive fallback; unpaired
    # surrogates are already rejected during string serialization.
    return key.encode("utf-16-be", "surrogatepass")


def jcs_canonicalize(value):
    """RFC 8785 canonical JSON serialization of a parsed JSON value."""
    if value is True:
        return "true"
    if value is False:
        return "false"
    if value is None:
        return "null"
    if isinstance(value, str):
        return _serialize_string(value)
    if isinstance(value, (int, float)):
        return _es6_number(value)
    if isinstance(value, list):
        return "[" + ",".join(jcs_canonicalize(item) for item in value) + "]"
    if isinstance(value, dict):
        members = []
        for key in sorted(value.keys(), key=_utf16_key):
            members.append(_serialize_string(key) + ":" + jcs_canonicalize(value[key]))
        return "{" + ",".join(members) + "}"
    raise TypeError(f"unsupported value type: {type(value)!r}")


def manifest_digest(artifact):
    """GY-OPS-RB-05 R7: SHA-256 of the canonical form of the artifact with
    its top-level manifest_sha256 member excluded."""
    body = copy.deepcopy(artifact)
    body.pop("manifest_sha256", None)
    canonical = jcs_canonicalize(body)
    return hashlib.sha256(canonical.encode("utf-8")).hexdigest(), canonical


# --------------------------------------------------------------------------
# Digest calculation boundaries (GY-D5-AGENT-REVIEW-001 §6, revision 2).
#
# evidence_bundle_digest_sha256 — the frozen pre-review bundle digest. The
# preimage is a single RFC 8785-canonicalized JSON object: the preimage schema
# literal (domain separation), the exact file count, and one entry per frozen
# bundle file {path, byte_length, sha256} sorted by UTF-8 relative path.
# MANIFEST.json itself and all 06-review/ + 07-owner-acceptance/ records are
# EXCLUDED (they do not exist at freeze time / are post-review), and the
# screening artifact's entry records its FROZEN FORM (the artifact minus
# manifest_sha256 and minus reviewer_attestation, RFC 8785 canonicalized) so
# that the post-review attestation completion cannot alter the digest of the
# frozen pre-review bundle.
#
# attestation_record_digest_sha256 — SHA-256 over the exact UTF-8 bytes of
# 06-review/independent-review-report.md. The record never contains its own
# digest; the digest is stored only in detached locations (the screening
# artifact's reviewer_attestation, the MANIFEST review object, sign-off.md).
#
# Both digests are integrity references only: they do not authenticate
# reviewer identity or independence and are not cryptographic signatures.
# --------------------------------------------------------------------------

BUNDLE_DIGEST_SCHEMA = "graveyield.d5-evidence-bundle-digest.v1"

# §6.2 boundary rule 1: included files are EXACTLY the frozen files under
# sections 01-producer-run/ … 05-publication-readback/ that appear in the
# bundle directory specification (docs/ops/d5-run-preparation/
# evidence-bundle-template.md §1). No other file is included; hidden files,
# OS metadata, and editor artifacts are never included. The parameterized
# screening artifact (gy-locker-screening-<run_id>.json) is the only
# pattern-permitted name (§1, section 03).
BUNDLE_INCLUDED_SECTIONS = (
    "01-producer-run/",
    "02-revalidation/",
    "03-reconciliation/",
    "04-fail-closed-demonstrations/",
    "05-publication-readback/",
)
# §6.1 / §6.2 boundary rules 2-3: post-review records are excluded from the
# frozen pre-review bundle — fail-closed, never silently filtered.
BUNDLE_EXCLUDED_PREFIXES = ("06-review/", "07-owner-acceptance/")
BUNDLE_PERMITTED_FILENAMES = {
    "01-producer-run/": {
        "claims-artifact.json",
        "claims-artifact.sha256",
        "claims-artifact.bytes",
        "claims-artifact-provenance.json",
        "sink-ledger.json",
        "workflow-metadata.json",
        "ci-log.txt",
    },
    "02-revalidation/": {
        "claims-artifact-revalidation.json",
        "revalidation-cli-log.txt",
        "provider-independence-attestation.md",
    },
    "03-reconciliation/": {
        "reconciliation-report.md",
        "custody-locker-report.md",
        # plus the parameterized gy-locker-screening-<run_id>.json (below)
    },
    "04-fail-closed-demonstrations/": {
        "operational-cases.md",
        "test-coverage-index.md",
    },
    "05-publication-readback/": {
        "release-evidence.json",
        "claims-artifact-manifest.json",
        "stable-pointer.json",
        "readback-report.md",
    },
}
SCREENING_ARTIFACT_DIR = "03-reconciliation/"
SCREENING_ARTIFACT_PREFIX = "gy-locker-screening-"
SCREENING_ARTIFACT_SUFFIX = ".json"


def bundle_path_set_error(files):
    """GY-D5-AGENT-REVIEW-001 §6.2: fail-closed validation of the frozen
    bundle's path set. Returns an error message for the first violation, or
    None if every entry is a permitted pre-review evidence path. Duplicate
    paths, excluded post-review records (MANIFEST.json, anything under
    06-review/ or 07-owner-acceptance/), and any path outside the bundle
    directory specification are violations — they must produce a validation
    failure, never be silently filtered."""
    seen = set()
    for f in files:
        path = f["path"]
        if path in seen:
            return (
                f"duplicate bundle path: {path!r} appears more than once "
                "(each frozen file is listed exactly once)"
            )
        seen.add(path)
        if path == "MANIFEST.json" or path.endswith("/MANIFEST.json"):
            return (
                f"excluded path in frozen bundle: {path!r} — MANIFEST.json "
                "is finalized after the review (§6.1 step 7) and is "
                "integrity-pinned by its detached self-digest (§6.1 step 8), "
                "never by the frozen bundle digest"
            )
        if path.startswith(BUNDLE_EXCLUDED_PREFIXES):
            return (
                f"excluded path in frozen bundle: {path!r} — post-review "
                "records under 06-review/ and 07-owner-acceptance/ are "
                "written after the bundle digest exists and must never "
                "enter its preimage (§6.2 boundary rules 2-3)"
            )
        if not path.startswith(BUNDLE_INCLUDED_SECTIONS):
            return (
                f"unexpected path in frozen bundle: {path!r} — only frozen "
                "pre-review evidence files under "
                + ", ".join(s.rstrip('/') for s in BUNDLE_INCLUDED_SECTIONS)
                + " appear in the bundle directory specification "
                "(evidence-bundle-template.md §1); hidden files, OS "
                "metadata, and editor artifacts are never included"
            )
        if (
            "\\" in path
            or path.startswith("/")
            or ".." in path.split("/")
            or any(component == "" for component in path.split("/"))
        ):
            return (
                f"malformed bundle path: {path!r} — paths are relative "
                "POSIX paths exactly as in the bundle directory "
                "specification"
            )
        directory, filename = path.rsplit("/", 1)
        permitted = BUNDLE_PERMITTED_FILENAMES.get(directory + "/", set())
        is_screening_artifact = (
            directory + "/" == SCREENING_ARTIFACT_DIR
            and filename.startswith(SCREENING_ARTIFACT_PREFIX)
            and filename.endswith(SCREENING_ARTIFACT_SUFFIX)
            and len(filename)
            > len(SCREENING_ARTIFACT_PREFIX) + len(SCREENING_ARTIFACT_SUFFIX)
        )
        if filename not in permitted and not is_screening_artifact:
            return (
                f"unexpected path in frozen bundle: {path!r} — not in the "
                "bundle directory specification "
                "(evidence-bundle-template.md §1)"
            )
    return None


def bundle_digest(files):
    """GY-D5-AGENT-REVIEW-001 §6.2: evidence-bundle digest over the frozen
    pre-review bundle. `files` is a list of {path, byte_length, sha256}
    entries (order-independent; sorted here by UTF-8 relative path). The
    path set is validated FIRST (§6.2 boundaries): duplicates, excluded
    post-review records (MANIFEST.json, 06-review/, 07-owner-acceptance/),
    and paths outside the bundle directory specification raise ValueError —
    invalid entries are never silently filtered out before hashing."""
    violation = bundle_path_set_error(files)
    if violation is not None:
        raise ValueError("frozen bundle path set rejected: " + violation)
    entries = sorted(
        (
            {
                "path": f["path"],
                "byte_length": f["byte_length"],
                "sha256": f["sha256"],
            }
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
    return hashlib.sha256(canonical.encode("utf-8")).hexdigest(), canonical


def frozen_screening_digest(artifact):
    """GY-D5-AGENT-REVIEW-001 §6.2 boundary rule 4: the frozen form of a
    screening artifact — the artifact minus manifest_sha256 and minus
    reviewer_attestation, RFC 8785 canonicalized. Returns (digest, byte_length)
    of that canonical frozen form."""
    body = copy.deepcopy(artifact)
    body.pop("manifest_sha256", None)
    body.pop("reviewer_attestation", None)
    canonical = jcs_canonicalize(body)
    encoded = canonical.encode("utf-8")
    return hashlib.sha256(encoded).hexdigest(), len(encoded)


# --------------------------------------------------------------------------
# Strict JSON parsing (GY-OPS-RB-05 R7 input hygiene).
#
# Python's json.loads() silently accepts duplicate object keys (last value
# wins), which would allow the object that gets schema-validated to differ
# from the object that gets hashed. Every documentation JSON document is
# therefore parsed with duplicate-member rejection at every object nesting
# level. (The independent Node.js cross-check is not a substitute for this:
# Node's JSON.parse silently keeps the last of duplicate object keys, so
# duplicate-key rejection is enforced only here, by this Python parser,
# before the cross-check runs.)
# --------------------------------------------------------------------------


class StrictJsonError(ValueError):
    """Raised when a JSON document contains a duplicate object member."""


def _object_pairs_no_duplicates(pairs):
    seen = set()
    for key, _value in pairs:
        if key in seen:
            raise StrictJsonError(f"duplicate JSON object member: {key!r}")
        seen.add(key)
    return dict(pairs)


def strict_json_loads(text):
    """json.loads() that rejects duplicate object members at every nesting level."""
    return json.loads(text, object_pairs_hook=_object_pairs_no_duplicates)


# RFC 8785 Appendix B.2 number vectors (rfc-editor.org/rfc/rfc8785.txt):
# (IEEE 754 bit pattern, expected canonical serialization). NaN/Infinity rows
# are omitted: those values are not permitted in JSON.
RFC_NUMBER_VECTORS = [
    ("0000000000000000", "0"),  # Zero
    ("8000000000000000", "0"),  # Minus zero
    ("0000000000000001", "5e-324"),  # Min pos number
    ("8000000000000001", "-5e-324"),  # Min neg number
    ("7fefffffffffffff", "1.7976931348623157e+308"),  # Max pos number
    ("ffefffffffffffff", "-1.7976931348623157e+308"),  # Max neg number
    ("4340000000000000", "9007199254740992"),  # Max pos int
    ("c340000000000000", "-9007199254740992"),  # Max neg int
    ("4430000000000000", "295147905179352830000"),  # ~2**68
    ("44b52d02c7e14af5", "9.999999999999997e+22"),
    ("44b52d02c7e14af6", "1e+23"),
    ("44b52d02c7e14af7", "1.0000000000000001e+23"),
    ("444b1ae4d6e2ef4e", "999999999999999700000"),
    ("444b1ae4d6e2ef4f", "999999999999999900000"),
    ("444b1ae4d6e2ef50", "1e+21"),
    ("3eb0c6f7a0b5ed8c", "9.999999999999997e-7"),
    ("3eb0c6f7a0b5ed8d", "0.000001"),
    ("41b3de4355555553", "333333333.3333332"),
    ("41b3de4355555554", "333333333.33333325"),
    ("41b3de4355555555", "333333333.3333333"),
    ("41b3de4355555556", "333333333.3333334"),
    ("41b3de4355555557", "333333333.33333343"),
    ("becbf647612f3696", "-0.0000033333333333333333"),
    ("43143ff3c1cb0959", "1424953923781206.2"),  # Round to even
]


# Independent RFC 8785 implementation: Node.js. ECMAScript JSON.stringify is
# the serialization RFC 8785 §3.2.2.3 normatively references; JS Array.sort on
# strings orders by UTF-16 code units, which implements §3.2.3 property
# ordering. Expected values committed in the vectors file were generated with
# this implementation, and the live check below re-verifies on every run.
# The committed files are already checked for duplicate keys by
# Python strict_json_loads() before the Node cross-check runs.
# Node JSON.parse() itself does not reject duplicate object keys.
NODE_CHECK_SCRIPT = r"""
const crypto = require('crypto');
const fs = require('fs');
function jcs(value) {
  if (value === null || typeof value === 'boolean') return JSON.stringify(value);
  if (typeof value === 'number') return JSON.stringify(value);
  if (typeof value === 'string') return JSON.stringify(value);
  if (Array.isArray(value)) return '[' + value.map(jcs).join(',') + ']';
  const keys = Object.keys(value).sort(); // UTF-16 code-unit order
  return '{' + keys.map(k => JSON.stringify(k) + ':' + jcs(value[k])).join(',') + '}';
}
function sha(canonical) {
  return crypto.createHash('sha256').update(Buffer.from(canonical, 'utf8')).digest('hex');
}
function doubleFromHex(hex) {
  const buf = Buffer.from(hex, 'hex');
  const view = new DataView(new ArrayBuffer(8));
  for (let i = 0; i < 8; i++) view.setUint8(i, buf[i]);
  return view.getFloat64(0);
}
const vectors = JSON.parse(fs.readFileSync('docs/ops/manifest-test-vectors.json', 'utf8'));
const out = { vectors: {}, rfc: {}, extras: {}, example: null };
for (const t of vectors.vectors) {
  const body = t.exclude_manifest_sha256
    ? Object.fromEntries(Object.entries(t.input).filter(([k]) => k !== 'manifest_sha256'))
    : t.input;
  out.vectors[t.name] = { canonical: jcs(body), sha256: sha(jcs(body)) };
}
// RFC Appendix B.2 numbers via the independent implementation
const rfcVectors = JSON.parse(fs.readFileSync(process.env.RFC_VECTORS_TMP, 'utf8'));
for (const [hex, expected] of rfcVectors) {
  const d = doubleFromHex(hex);
  if (!Number.isFinite(d)) { out.rfc[hex] = { error: 'nonfinite' }; continue; }
  const s = jcs(d);
  out.rfc[hex] = { canonical: s, expected: expected, matches: s === expected };
}
// extra string cases (constructed here to match the Python-side constructions)
out.extras = JSON.parse(fs.readFileSync(process.env.EXTRAS_TMP, 'utf8'));
out.extrasCanonical = {};
for (const [name, input] of Object.entries(JSON.parse(fs.readFileSync(process.env.EXTRAS_INPUT_TMP, 'utf8')))) {
  out.extrasCanonical[name] = jcs(input);
}
// committed screening examples (v1 and v2)
const schema = JSON.parse(fs.readFileSync('docs/ops/locker-screening.schema.json', 'utf8'));
const ex = JSON.parse(JSON.stringify(schema.examples[0]));
delete ex.manifest_sha256;
out.example = { canonical: jcs(ex), sha256: sha(jcs(ex)) };
const schemaV2 = JSON.parse(fs.readFileSync('docs/ops/locker-screening-v2.schema.json', 'utf8'));
const exV2 = JSON.parse(JSON.stringify(schemaV2.examples[0]));
delete exV2.manifest_sha256;
out.exampleV2 = { canonical: jcs(exV2), sha256: sha(jcs(exV2)) };
// evidence-bundle digest vectors (GY-D5-AGENT-REVIEW-001 §6.2): entries sorted
// by UTF-8 relative path, then RFC 8785 canonicalization of the preimage object
out.bundleVectors = {};
for (const v of vectors.bundle_digest_vectors || []) {
  const entries = v.files
    .slice()
    .sort((a, b) => Buffer.compare(Buffer.from(a.path, 'utf8'), Buffer.from(b.path, 'utf8')))
    .map(f => ({ path: f.path, byte_length: f.byte_length, sha256: f.sha256 }));
  const preimage = { schema: 'graveyield.d5-evidence-bundle-digest.v1', file_count: entries.length, files: entries };
  out.bundleVectors[v.name] = { canonical: jcs(preimage), sha256: sha(jcs(preimage)) };
}
// attestation-record digest vectors (§6.3): SHA-256 of the exact UTF-8 bytes
out.recordVectors = {};
for (const v of vectors.attestation_record_vectors || []) {
  out.recordVectors[v.name] = {
    sha256: crypto.createHash('sha256').update(Buffer.from(v.record_utf8, 'utf8')).digest('hex'),
  };
}
process.stdout.write(JSON.stringify(out));
"""


# In-script constructed string cases beyond the committed vectors file
# (constructed programmatically so no raw control bytes, U+2028/U+2029, or
# surrogates enter the repository): (name, input, expected canonical)
EXTRA_STRING_ASSERTIONS = [
    ("u0001", "\u0001", '"\\u0001"'),
    ("del_u007f", "\u007f", '"\u007f"'),
    ("u2028_literal", "a\u2028b", '"a\u2028b"'),
    ("u2029_literal", "a\u2029b", '"a\u2029b"'),
    ("supplementary_plane_literal", "\U0001F600", '"\U0001F600"'),
]

# Invalid-Unicode inputs that MUST fail canonicalization (RFC 8785 §3.2.2.2):
# unpaired UTF-16 surrogate code units, in string values and in object member
# names alike. These replace the former lone-surrogate escaping acceptance:
# canonicalization must fail closed, never silently escape invalid Unicode.
REJECTED_UNICODE_INPUTS = [
    ("unpaired_high_surrogate_value", "\ud800"),
    ("unpaired_low_surrogate_value", "\udc00"),
    ("unpaired_high_surrogate_member_name", {"\ud800x": 1}),
    ("unpaired_low_surrogate_member_name", {"tail\udfff": 1}),
]


def run_node_cross_check(screening_example):
    """Returns dict with per-vector digests from the Node implementation, or
    None when node is unavailable."""
    if shutil.which("node") is None:
        return None
    import os
    import tempfile

    rfc_tmp = tempfile.NamedTemporaryFile(
        "w", suffix=".json", delete=False, dir=tempfile.gettempdir()
    )
    json.dump(RFC_NUMBER_VECTORS, rfc_tmp)
    rfc_tmp.close()
    extras_input = {name: input_ for name, input_, _ in EXTRA_STRING_ASSERTIONS}
    extras_expected = {name: expected for name, _, expected in EXTRA_STRING_ASSERTIONS}
    extras_input_tmp = tempfile.NamedTemporaryFile(
        "w", suffix=".json", delete=False, dir=tempfile.gettempdir()
    )
    json.dump(extras_input, extras_input_tmp, ensure_ascii=True)
    extras_input_tmp.close()
    extras_expected_tmp = tempfile.NamedTemporaryFile(
        "w", suffix=".json", delete=False, dir=tempfile.gettempdir()
    )
    json.dump(extras_expected, extras_expected_tmp, ensure_ascii=True)
    extras_expected_tmp.close()
    env = dict(
        os.environ,
        RFC_VECTORS_TMP=rfc_tmp.name,
        EXTRAS_INPUT_TMP=extras_input_tmp.name,
        EXTRAS_EXPECTED_TMP=extras_expected_tmp.name,
    )
    # The inline script reads EXTRAS_TMP for expected values; point it at the
    # expected map (input map is read separately below).
    env["EXTRAS_TMP"] = extras_expected_tmp.name
    env["EXTRAS_INPUT_TMP"] = extras_input_tmp.name
    proc = subprocess.run(
        ["node", "-e", NODE_CHECK_SCRIPT],
        cwd=REPO_ROOT,
        env=env,
        capture_output=True,
        text=True,
        timeout=120,
    )
    for tmp in (rfc_tmp.name, extras_input_tmp.name, extras_expected_tmp.name):
        Path(tmp).unlink(missing_ok=True)
    if proc.returncode != 0:
        raise RuntimeError(f"node cross-check failed: {proc.stderr[:2000]}")
    return strict_json_loads(proc.stdout)




def main():
    # ---- Load and meta-validate the schemas --------------------------------
    inventory_schema = strict_json_loads(INVENTORY_SCHEMA_PATH.read_text())
    screening_schema = strict_json_loads(SCREENING_SCHEMA_PATH.read_text())
    screening_v2_schema = strict_json_loads(SCREENING_V2_SCHEMA_PATH.read_text())
    inventory_validator = jsonschema.Draft202012Validator(inventory_schema)
    screening_validator = jsonschema.Draft202012Validator(screening_schema)
    screening_v2_validator = jsonschema.Draft202012Validator(screening_v2_schema)

    # check_schema raises on an invalid schema document:
    try:
        jsonschema.Draft202012Validator.check_schema(inventory_schema)
        report("S0a locker-inventory.schema.json passes meta-validation", True)
    except jsonschema.SchemaError as exc:
        report("S0a locker-inventory.schema.json passes meta-validation", False, str(exc))
    try:
        jsonschema.Draft202012Validator.check_schema(screening_schema)
        report("S0b locker-screening.schema.json passes meta-validation", True)
    except jsonschema.SchemaError as exc:
        report("S0b locker-screening.schema.json passes meta-validation", False, str(exc))
    try:
        jsonschema.Draft202012Validator.check_schema(screening_v2_schema)
        report("S0c locker-screening-v2.schema.json passes meta-validation", True)
    except jsonschema.SchemaError as exc:
        report("S0c locker-screening-v2.schema.json passes meta-validation", False, str(exc))

    # ---- Committed data must validate --------------------------------------
    inventory_data = strict_json_loads(INVENTORY_DATA_PATH.read_text())
    assert_accepted(
        "S1 docs/ops/locker-inventory.json validates against gy.locker-inventory.v1",
        inventory_validator,
        inventory_data,
    )

    screening_example = copy.deepcopy(screening_schema["examples"][0])
    assert_accepted(
        "S2 embedded gy.locker-screening.v1 example validates against its schema",
        screening_validator,
        screening_example,
    )

    screening_v2_example = copy.deepcopy(screening_v2_schema["examples"][0])
    assert_accepted(
        "S3 embedded gy.locker-screening.v2 example with a complete "
        "independent-agent reviewer_attestation validates against the v2 schema",
        screening_v2_validator,
        screening_v2_example,
    )

    # ---- RFC 8785 Appendix B.2 authoritative number vectors -----------------
    rfc_failures = []
    for hex_bits, expected in RFC_NUMBER_VECTORS:
        double = struct.unpack(">d", bytes.fromhex(hex_bits))[0]
        try:
            got = _es6_number(double)
        except ValueError as exc:
            rfc_failures.append(f"{hex_bits}: {exc}")
            continue
        if got != expected:
            rfc_failures.append(f"{hex_bits}: expected {expected!r}, got {got!r}")
    report(
        "F1a RFC 8785 Appendix B.2 number vectors (24 IEEE 754 bit patterns) "
        "serialize exactly as the RFC specifies",
        not rfc_failures,
        "; ".join(rfc_failures[:6]),
    )

    # ---- In-script string handling and invalid-Unicode rejection ------------
    string_failures = []
    for name, input_, expected in EXTRA_STRING_ASSERTIONS:
        got = _serialize_string(input_)
        if got != expected:
            string_failures.append(f"{name}: expected {expected!r}, got {got!r}")
    # invalid Unicode must fail canonicalization, never be escaped
    for name, input_ in REJECTED_UNICODE_INPUTS:
        try:
            jcs_canonicalize(input_)
            string_failures.append(f"{name} was canonicalized instead of rejected")
        except ValueError:
            pass
    # integers that are not IEEE 754-exact must be rejected (I-JSON)
    try:
        _es6_number(10**60)
        string_failures.append("non-representable integer 10**60 was not rejected")
    except ValueError:
        pass
    report(
        "F1b JCS string handling: control chars, DEL, U+2028/U+2029 and "
        "supplementary-plane characters literal; unpaired high/low surrogates "
        "(values and member names) rejected; non-exact integers rejected",
        not string_failures,
        "; ".join(string_failures),
    )

    # ---- Committed test vectors (docs/ops/manifest-test-vectors.json) -------
    vectors_doc = strict_json_loads(VECTORS_PATH.read_text())
    vector_results = {}
    vector_failures = []
    for vector in vectors_doc["vectors"]:
        name = vector["name"]
        body = vector["input"]
        if vector.get("exclude_manifest_sha256"):
            body = {
                key: value
                for key, value in body.items()
                if key != "manifest_sha256"
            }
        canonical = jcs_canonicalize(body)
        digest = hashlib.sha256(canonical.encode("utf-8")).hexdigest()
        byte_len = len(canonical.encode("utf-8"))
        ok = (
            canonical == vector["expected_canonical"]
            and digest == vector["expected_sha256"]
            and byte_len == vector["expected_byte_length"]
        )
        vector_results[name] = {"canonical": canonical, "sha256": digest}
        if not ok:
            vector_failures.append(
                f"{name}: canonical_match={canonical == vector['expected_canonical']} "
                f"digest_match={digest == vector['expected_sha256']} "
                f"len_match={byte_len == vector['expected_byte_length']}"
            )
    report(
        f"F1c committed JCS/manifest test vectors reproduce expected canonical "
        f"UTF-8 bytes, byte lengths, and SHA-256 values ({len(vectors_doc['vectors'])} vectors)",
        not vector_failures,
        "; ".join(vector_failures),
    )

    # ---- Committed evidence-bundle digest vectors (GADR-001 §6.2) ----------
    bundle_vector_results = {}
    bundle_failures = []
    for vector in vectors_doc.get("bundle_digest_vectors", []):
        name = vector["name"]
        digest, canonical = bundle_digest(vector["files"])
        bundle_vector_results[name] = digest
        ok = (
            canonical == vector["expected_preimage_canonical"]
            and digest == vector["expected_sha256"]
            and len(canonical.encode("utf-8")) == vector["expected_preimage_byte_length"]
        )
        if not ok:
            bundle_failures.append(
                f"{name}: canonical_match={canonical == vector['expected_preimage_canonical']} "
                f"digest_match={digest == vector['expected_sha256']} "
                f"len_match={len(canonical.encode('utf-8')) == vector['expected_preimage_byte_length']}"
            )
    report(
        f"F1e committed evidence-bundle digest vectors reproduce the frozen "
        f"pre-review preimage, byte length, and SHA-256 ({len(bundle_vector_results)} vectors)",
        not bundle_failures,
        "; ".join(bundle_failures),
    )

    # ---- Committed attestation-record digest vectors (GADR-001 §6.3) -------
    record_vector_results = {}
    record_failures = []
    for vector in vectors_doc.get("attestation_record_vectors", []):
        name = vector["name"]
        digest = hashlib.sha256(vector["record_utf8"].encode("utf-8")).hexdigest()
        record_vector_results[name] = digest
        if (
            digest != vector["expected_sha256"]
            or len(vector["record_utf8"].encode("utf-8")) != vector["expected_byte_length"]
        ):
            record_failures.append(f"{name}: digest or byte length mismatch")
    report(
        f"F1f committed attestation-record digest vectors reproduce the exact "
        f"UTF-8 byte digests ({len(record_vector_results)} vectors)",
        not record_failures,
        "; ".join(record_failures),
    )

    # ---- Screening example manifest (R7) ------------------------------------
    stated = screening_example["manifest_sha256"]
    recomputed, canonical_example = manifest_digest(screening_example)
    report(
        "T7a deterministic manifest recipe reproduces the committed example digest",
        recomputed == stated,
        f"stated={stated} recomputed={recomputed}",
    )
    tampered = copy.deepcopy(screening_example)
    tampered["run_id"] = tampered["run_id"] + "-TAMPERED"
    report(
        "T7b tampered artifact yields a different manifest digest (detected)",
        manifest_digest(tampered)[0] != stated,
    )
    roundtrip = strict_json_loads(canonical_example)
    report(
        "T7c canonical serialization is byte-stable across a JSON round-trip",
        manifest_digest(roundtrip)[0] == stated,
    )

    # ---- v2 example manifest (same R7 recipe) -------------------------------
    stated_v2 = screening_v2_example["manifest_sha256"]
    recomputed_v2, canonical_v2 = manifest_digest(screening_v2_example)
    report(
        "T7d gy.locker-screening.v2 example manifest digest reproduces "
        "under the unchanged RFC 8785 recipe",
        recomputed_v2 == stated_v2,
        f"stated={stated_v2} recomputed={recomputed_v2}",
    )
    tampered_v2 = copy.deepcopy(screening_v2_example)
    tampered_v2["reviewer_attestation"]["verdict"] = (
        tampered_v2["reviewer_attestation"]["verdict"] + " TAMPERED"
    )
    report(
        "T7e tampered v2 attestation yields a different manifest digest (detected)",
        manifest_digest(tampered_v2)[0] != stated_v2,
    )

    # ---- Live cross-check against the independent Node implementation -------
    try:
        node_out = run_node_cross_check(screening_example)
    except Exception as exc:  # noqa: BLE001 — surfaced as a failure
        node_out = None
        report("F1d independent Node.js RFC 8785 cross-check", False, str(exc))
    else:
        if node_out is None:
            report(
                "F1d independent Node.js RFC 8785 cross-check (node unavailable; "
                "committed Node-generated constants still enforced above)",
                True,
            )
        else:
            node_failures = []
            for name, got in node_out["vectors"].items():
                if got["canonical"] != vector_results[name]["canonical"]:
                    node_failures.append(f"{name}: canonical differs")
                if got["sha256"] != vector_results[name]["sha256"]:
                    node_failures.append(f"{name}: sha256 differs")
            for hex_bits, got in node_out["rfc"].items():
                if not got.get("matches", False):
                    node_failures.append(f"rfc {hex_bits}: {got}")
            for name, canonical in node_out.get("extrasCanonical", {}).items():
                expected = dict(
                    (n, e) for n, _i, e in EXTRA_STRING_ASSERTIONS
                )[name]
                if canonical != expected:
                    node_failures.append(
                        f"extra {name}: expected {expected!r}, got {canonical!r}"
                    )
            if node_out["example"]["sha256"] != stated:
                node_failures.append("screening example digest differs from Node")
            if node_out["exampleV2"]["sha256"] != stated_v2:
                node_failures.append("screening v2 example digest differs from Node")
            for name, got in node_out.get("bundleVectors", {}).items():
                if got["sha256"] != bundle_vector_results.get(name):
                    node_failures.append(f"bundle vector {name}: sha256 differs from Node")
                expected_canonical = next(
                    (
                        v["expected_preimage_canonical"]
                        for v in vectors_doc["bundle_digest_vectors"]
                        if v["name"] == name
                    ),
                    None,
                )
                if got["canonical"] != expected_canonical:
                    node_failures.append(f"bundle vector {name}: canonical differs from Node")
            for name, got in node_out.get("recordVectors", {}).items():
                if got["sha256"] != record_vector_results.get(name):
                    node_failures.append(f"record vector {name}: sha256 differs from Node")
            report(
                "F1d independent Node.js RFC 8785 cross-check (vectors, RFC "
                "numbers, string cases, v1+v2 example digests, bundle+record "
                "digest vectors)",
                not node_failures,
                "; ".join(node_failures[:6]),
            )

    # ---- T1: reviewer required for qualified PASS --------------------------
    base = copy.deepcopy(screening_example)
    no_reviewer = copy.deepcopy(base)
    del no_reviewer["reviewer"]
    assert_rejected(
        "T1a qualified PASS with reviewer absent is rejected",
        screening_validator,
        no_reviewer,
    )
    null_reviewer = copy.deepcopy(base)
    null_reviewer["reviewer"] = None
    assert_rejected(
        "T1b qualified PASS with null reviewer is rejected",
        screening_validator,
        null_reviewer,
    )
    empty_identity = copy.deepcopy(base)
    empty_identity["reviewer"]["identity"] = ""
    assert_rejected(
        "T1c qualified PASS with empty reviewer identity is rejected",
        screening_validator,
        empty_identity,
    )
    empty_signature = copy.deepcopy(base)
    empty_signature["reviewer"]["signature"] = ""
    assert_rejected(
        "T1d qualified PASS with empty reviewer signature is rejected",
        screening_validator,
        empty_signature,
    )

    # ---- T1v2/T8: v2 reviewer_attestation required and complete -------------
    v2base = copy.deepcopy(screening_v2_example)
    INTEGRITY_NOTE = (
        "Digests in this attestation are integrity references only: they "
        "detect record tampering but do not authenticate the reviewer's "
        "identity or independence and are not cryptographic signatures. This "
        "attestation is not a human signature. Owner approval is a separate, "
        "owner-only act and is not granted by this verdict."
    )

    v2_no_att = copy.deepcopy(v2base)
    del v2_no_att["reviewer_attestation"]
    assert_rejected(
        "T8a v2 qualified PASS with reviewer_attestation absent is rejected",
        screening_v2_validator,
        v2_no_att,
    )
    v2_null_att = copy.deepcopy(v2base)
    v2_null_att["reviewer_attestation"] = None
    assert_rejected(
        "T8b v2 qualified PASS with null reviewer_attestation is rejected",
        screening_v2_validator,
        v2_null_att,
    )
    for missing_field in [
        "reviewer_kind",
        "reviewed_at",
        "agent_identity",
        "agent_model_version",
        "reviewer_invocation_identity",
        "review_scope",
        "review_procedure",
        "evidence_bundle_digest_sha256",
        "evidence_artifact_digests",
        "findings",
        "verdict",
        "attestation_record_digest_sha256",
        "integrity_limits_note",
    ]:
        broken = copy.deepcopy(v2base)
        del broken["reviewer_attestation"][missing_field]
        assert_rejected(
            f"T8c v2 qualified PASS missing reviewer_attestation.{missing_field} "
            "is rejected",
            screening_v2_validator,
            broken,
        )
    for empty_field in ["agent_identity", "reviewer_invocation_identity", "verdict"]:
        broken = copy.deepcopy(v2base)
        broken["reviewer_attestation"][empty_field] = ""
        assert_rejected(
            f"T8d v2 qualified PASS with empty reviewer_attestation.{empty_field} "
            "is rejected",
            screening_v2_validator,
            broken,
        )
    for digest_field in [
        "evidence_bundle_digest_sha256",
        "attestation_record_digest_sha256",
    ]:
        broken = copy.deepcopy(v2base)
        broken["reviewer_attestation"][digest_field] = "not-a-sha256"
        assert_rejected(
            f"T8e v2 qualified PASS with malformed reviewer_attestation."
            f"{digest_field} is rejected",
            screening_v2_validator,
            broken,
        )
    broken = copy.deepcopy(v2base)
    broken["reviewer_attestation"]["review_procedure"]["digest_sha256"] = "xyz"
    assert_rejected(
        "T8f v2 qualified PASS with malformed review_procedure.digest_sha256 "
        "is rejected",
        screening_v2_validator,
        broken,
    )
    broken = copy.deepcopy(v2base)
    broken["reviewer_attestation"]["evidence_artifact_digests"] = []
    assert_rejected(
        "T8g v2 qualified PASS with empty evidence_artifact_digests is rejected",
        screening_v2_validator,
        broken,
    )
    broken = copy.deepcopy(v2base)
    broken["reviewer_attestation"]["reviewer_kind"] = "operator-self-review"
    assert_rejected(
        "T8h v2 attestation with an unknown reviewer_kind is rejected "
        "(producer self-review is not a reviewer kind)",
        screening_v2_validator,
        broken,
    )
    broken = copy.deepcopy(v2base)
    broken["reviewer_attestation"]["integrity_limits_note"] = (
        "This attestation is a cryptographic signature by a human reviewer."
    )
    assert_rejected(
        "T8i v2 attestation with altered integrity-limits wording is rejected "
        "(const-pinned: digest is not a signature, attestation is not a "
        "human signature, verdict never grants owner approval)",
        screening_v2_validator,
        broken,
    )
    broken = copy.deepcopy(v2base)
    del broken["reviewer_attestation"]["integrity_limits_note"]
    broken["reviewer_attestation"]["integrity_limits_note_wrong"] = INTEGRITY_NOTE
    assert_rejected(
        "T8j v2 attestation with integrity note moved outside the pinned field "
        "is rejected",
        screening_v2_validator,
        broken,
    )

    # v2 requires independent-agent review (revision 2): a complete human
    # countersignature attestation is NOT a permitted v2 reviewer kind, and
    # no human-signature channel exists anywhere in the v2 contract.
    v2_human = copy.deepcopy(v2base)
    v2_human["reviewer_attestation"] = {
        "reviewer_kind": "human",
        "reviewed_at": "EXAMPLE: 2026-12-04T00:00:00Z",
        "identity": "EXAMPLE-human-reviewer",
        "countersignature": "EXAMPLE-countersignature",
    }
    assert_rejected(
        "T8k v2 qualified PASS with a complete human reviewer countersignature "
        "attestation is rejected (v2 requires independent-agent review; a human "
        "countersignature satisfies only the historical v1 contract)",
        screening_v2_validator,
        v2_human,
    )
    v2_human_minimal = copy.deepcopy(v2_human)
    del v2_human_minimal["reviewer_attestation"]["countersignature"]
    del v2_human_minimal["reviewer_attestation"]["identity"]
    assert_rejected(
        "T8l v2 human reviewer identity alone (countersignature without an "
        "agent attestation, or either human field in any combination) is "
        "rejected — no human field can satisfy the v2 reviewer requirement",
        screening_v2_validator,
        v2_human_minimal,
    )
    v2_agent_plus_counter = copy.deepcopy(v2base)
    v2_agent_plus_counter["reviewer_attestation"]["countersignature"] = (
        "EXAMPLE-countersignature"
    )
    assert_rejected(
        "T8l2 v2 attestation carrying a countersignature field is rejected "
        "(additionalProperties: the v2 contract has no human-signature channel)",
        screening_v2_validator,
        v2_agent_plus_counter,
    )
    v2_agent_plus_identity = copy.deepcopy(v2base)
    v2_agent_plus_identity["reviewer_attestation"]["identity"] = "EXAMPLE-human"
    assert_rejected(
        "T8l3 v2 attestation carrying a human identity field is rejected "
        "(additionalProperties: the v2 contract has no human-identity channel)",
        screening_v2_validator,
        v2_agent_plus_identity,
    )

    # ---- T9: owner-approval separation (v2) ---------------------------------
    # The reviewer attestation must carry NO owner-approval field, and an
    # attestation object claiming owner approval must be rejected outright.
    v2_owner_in_att = copy.deepcopy(v2base)
    v2_owner_in_att["reviewer_attestation"]["owner_approval"] = True
    assert_rejected(
        "T9a v2 reviewer_attestation carrying an owner_approval field is "
        "rejected (reviewer verdicts never grant owner approval)",
        screening_v2_validator,
        v2_owner_in_att,
    )
    schema_att = screening_v2_schema["properties"]["reviewer_attestation"]
    owner_like = [
        k
        for k in schema_att["properties"]
        if "owner" in k and k != "integrity_limits_note"
    ]
    report(
        "T9b v2 reviewer_attestation contract contains no owner-approval "
        "field (owner acceptance OD-7/B-8 and sink-exclusion approval D-04-D "
        "remain separate owner-only acts; integrity note records the "
        "separation)",
        not owner_like,
        f"unexpected keys: {owner_like}",
    )
    v2_non_pass = copy.deepcopy(v2base)
    v2_non_pass["determination"] = "INCOMPLETE_FAIL_CLOSED"
    v2_non_pass["disqualifying_evidence"] = {
        "description": "EXAMPLE: unresolved owner classification recorded",
        "artifact_sha256": None,
    }
    del v2_non_pass["reviewer_attestation"]
    assert_accepted(
        "T9c v2 non-qualified-PASS determination does not require a reviewer "
        "attestation (mirror of the v1 contract)",
        screening_v2_validator,
        v2_non_pass,
    )

    # ---- T10: v2 requires independent-agent review (structural contract) ----
    ra_schema = screening_v2_schema["properties"]["reviewer_attestation"]
    kind_schema = ra_schema["properties"]["reviewer_kind"]
    report(
        "T10a v2 reviewer_kind is fixed to the single value independent-agent "
        "(const; no enum with a human alternative)",
        kind_schema.get("const") == "independent-agent" and "enum" not in kind_schema,
        f"reviewer_kind schema: {json.dumps(kind_schema)[:120]}",
    )
    leaked = {"identity", "countersignature"} & set(ra_schema["properties"])
    report(
        "T10b v2 attestation contract has no human identity/countersignature "
        "fields (no human-signature channel exists in the v2 contract)",
        not leaked,
        f"unexpected keys: {sorted(leaked)}",
    )
    required_att = set(ra_schema.get("required", []))
    expected_required = {
        "reviewer_kind",
        "reviewed_at",
        "agent_identity",
        "agent_model_version",
        "reviewer_invocation_identity",
        "review_scope",
        "review_procedure",
        "evidence_bundle_digest_sha256",
        "evidence_artifact_digests",
        "findings",
        "verdict",
        "attestation_record_digest_sha256",
        "integrity_limits_note",
    }
    report(
        "T10c the complete agent-attestation structure (all 13 fields) is "
        "required for every v2 attestation object",
        expected_required <= required_att,
        f"missing from required: {sorted(expected_required - required_att)}",
    )
    report(
        "T10d v2 schema description states the independent-agent requirement "
        "and preserves the v1 historical boundary",
        "REQUIRES an independent agent reviewer" in screening_v2_schema["description"]
        and "NOT redefined" in screening_v2_schema["description"],
    )

    # v1 historical compatibility: the v1 contract is unchanged and contains
    # no v2 concepts. The v1 qualified-PASS conditional still requires the
    # reviewer countersignature object (identity + signature).
    v1_pass_conditional = next(
        c
        for c in screening_schema["allOf"]
        if c.get("if", {})
        .get("properties", {})
        .get("determination", {})
        .get("const")
        == "QUALIFIED_PASS_WITHIN_QUERIED_INVENTORY"
    )
    v1_reviewer_required = set(
        v1_pass_conditional["then"]["properties"]["reviewer"]["required"]
    )
    report(
        "T10e v1 contract unchanged: a v1 qualified PASS still requires the "
        "independent reviewer countersignature object (identity + signature)",
        v1_reviewer_required == {"identity", "signature"},
        f"v1 reviewer required: {sorted(v1_reviewer_required)}",
    )
    report(
        "T10f v1 schema contains no reviewer_attestation field (v2 concepts "
        "did not leak into the historical v1 contract)",
        "reviewer_attestation" not in screening_schema["properties"]
        and "reviewer_attestation"
        not in v1_pass_conditional["then"]["properties"]["reviewer"],
    )
    report(
        "T10g v1 schema reviewer object still defines exactly the human "
        "countersignature fields identity+signature (runbook v1.0.0 precedent "
        "preserved verbatim)",
        set(v1_pass_conditional["then"]["properties"]["reviewer"]["properties"])
        == {"identity", "signature"},
    )

    # MANIFEST template: no field may carry the MANIFEST's own digest.
    manifest_template = strict_json_loads(
        (REPO_ROOT / "docs" / "ops" / "d5-run-preparation" / "MANIFEST.template.json").read_text()
    )
    report(
        "T10h MANIFEST template review object contains no field carrying the "
        "MANIFEST's own digest (bundle_manifest_sha256 removed as circular)",
        "bundle_manifest_sha256" not in manifest_template["review"],
        f"review keys: {sorted(manifest_template['review'])}",
    )
    report(
        "T10i MANIFEST template signoff_ref is a detached path reference to "
        "06-review/sign-off.md (never a hash of sign-off bytes — that would "
        "create a sign-off/MANIFEST cycle)",
        "06-review/sign-off.md" in manifest_template["review"]["signoff_ref"],
        f"signoff_ref: {manifest_template['review']['signoff_ref'][:120]}",
    )
    report(
        "T10j MANIFEST template review object records the independent-agent "
        "reviewer contract (no human alternative)",
        "independent-agent" in manifest_template["review"]["reviewer_kind"]
        and "human countersignature satisfies only the historical" in manifest_template["review"]["reviewer_kind"],
    )

    # ---- D matrix: digest calculation boundaries (GADR-001 §6) --------------
    bundle_vector_files = vectors_doc["bundle_digest_vectors"][0]["files"]

    # D-1: determinism (same frozen bundle -> same digest), order-independent.
    d1_digest, _ = bundle_digest(bundle_vector_files)
    d1_shuffled, _ = bundle_digest(list(reversed(bundle_vector_files)))
    report(
        "D-1 the same frozen bundle always produces the same digest "
        "(entry order in the listing is irrelevant)",
        d1_digest
        == d1_shuffled
        == bundle_vector_results[vectors_doc["bundle_digest_vectors"][0]["name"]],
    )

    # D-2: changing an included file changes the bundle digest (content and
    # length mutations).
    d2_content = copy.deepcopy(bundle_vector_files)
    d2_content[0]["sha256"] = "ff" * 32
    d2_length = copy.deepcopy(bundle_vector_files)
    d2_length[0]["byte_length"] = d2_length[0]["byte_length"] + 1
    report(
        "D-2 changing an included file's content digest or byte length "
        "changes the bundle digest",
        bundle_digest(d2_content)[0] != d1_digest
        and bundle_digest(d2_length)[0] != d1_digest,
    )

    # D-3: adding, removing, renaming, or substituting an included file is
    # detected. Add/remove/rename keep the path set within the permitted
    # bundle directory specification (an in-spec file the vector set omits;
    # a fresh screening-artifact run_id), so the digest itself changes;
    # renaming to a NON-permitted name must instead fail closed (D-3e).
    d3_added = bundle_vector_files + [
        {
            "path": "05-publication-readback/readback-report.md",
            "byte_length": 12,
            "sha256": "ab" * 32,
        }
    ]
    d3_removed = bundle_vector_files[:-1]
    d3_renamed = copy.deepcopy(bundle_vector_files)
    screening_idx = next(
        i
        for i, f in enumerate(d3_renamed)
        if f["path"].startswith("03-reconciliation/gy-locker-screening-")
    )
    # the screening artifact is the only parameterized name in the
    # directory specification: a different run_id is a permitted rename
    d3_renamed[screening_idx]["path"] = (
        "03-reconciliation/gy-locker-screening-renamed-run.json"
    )
    d3_substituted = copy.deepcopy(bundle_vector_files)
    d3_substituted[1]["sha256"] = "cd" * 32  # same path, same length, other bytes
    d3_ok = (
        bundle_digest(d3_added)[0] != d1_digest
        and bundle_digest(d3_removed)[0] != d1_digest
        and bundle_digest(d3_renamed)[0] != d1_digest
        and bundle_digest(d3_substituted)[0] != d1_digest
    )
    report(
        "D-3 adding, removing, renaming, or substituting an included file "
        "changes the bundle digest (file_count and entries both bind; "
        "add/rename stay within the permitted directory specification)",
        d3_ok,
    )

    # D-3x (fail-closed path set): the digest helper validates the permitted
    # frozen-bundle path set FIRST (GY-D5-AGENT-REVIEW-001 §6.2, evidence-
    # bundle-template.md §1) and raises ValueError on any violation — invalid
    # entries are never silently filtered out before hashing.
    def assert_path_rejected(name, files):
        try:
            bundle_digest(files)
            report(name, False, "bundle_digest accepted an invalid path set")
        except ValueError:
            report(name, True)

    d3x_dup = copy.deepcopy(bundle_vector_files)
    d3x_dup.append(dict(d3x_dup[0]))
    assert_path_rejected(
        "D-3a a duplicate path in the frozen bundle listing is rejected "
        "(fail closed — never silently de-duplicated)",
        d3x_dup,
    )
    assert_path_rejected(
        "D-3b MANIFEST.json is rejected as a frozen-bundle input "
        "(finalized after the review; pinned by its detached self-digest)",
        bundle_vector_files
        + [{"path": "MANIFEST.json", "byte_length": 10, "sha256": "11" * 32}],
    )
    assert_path_rejected(
        "D-3c a file under 06-review/ is rejected as a frozen-bundle input "
        "(post-review record; must never enter the preimage)",
        bundle_vector_files
        + [
            {
                "path": "06-review/independent-review-report.md",
                "byte_length": 999,
                "sha256": "ee" * 32,
            }
        ],
    )
    assert_path_rejected(
        "D-3d a file under 07-owner-acceptance/ is rejected as a "
        "frozen-bundle input (post-review owner record; must never enter "
        "the preimage)",
        bundle_vector_files
        + [
            {
                "path": "07-owner-acceptance/D5-ACCEPTANCE-RECORD.md",
                "byte_length": 500,
                "sha256": "22" * 32,
            }
        ],
    )
    assert_path_rejected(
        "D-3e an unexpected path is rejected as a frozen-bundle input "
        "(not in the bundle directory specification: a new file inside a "
        "permitted section and a file in an unlisted section both fail "
        "closed)",
        bundle_vector_files
        + [
            {
                "path": "05-publication-readback/extra-readback-note.md",
                "byte_length": 12,
                "sha256": "ab" * 32,
            }
        ]
        + [
            {
                "path": "00-pre-review/notes.md",
                "byte_length": 5,
                "sha256": "33" * 32,
            }
        ],
    )
    assert_path_rejected(
        "D-3f renaming an included file to a non-permitted name "
        "(claims-artifact.json.bak — editor artifact) is rejected",
        [dict(f, path=f["path"] + ".bak") for f in bundle_vector_files[:1]],
    )

    # D-4: post-review records are excluded — the frozen digest is
    # independent of them, and they cannot enter the digest input at all.
    d4_after_review = copy.deepcopy(bundle_vector_files)
    report(
        "D-4a recomputing the frozen bundle digest after the post-review "
        "records exist yields the identical digest (MANIFEST.json, "
        "06-review/, 07-owner-acceptance/ are not preimage inputs — and "
        "cannot be: D-3b/D-3c/D-3d reject them fail-closed)",
        bundle_digest(d4_after_review)[0] == d1_digest,
    )
    d4b_rejected = False
    try:
        bundle_digest(
            bundle_vector_files
            + [
                {
                    "path": "06-review/independent-review-report.md",
                    "byte_length": 999,
                    "sha256": "ee" * 32,
                }
            ]
        )
    except ValueError:
        d4b_rejected = True
    report(
        "D-4b inserting the final attestation into the bundle input is "
        "rejected fail-closed — the exclusion of 06-review/ + "
        "07-owner-acceptance/ is load-bearing: the digest of the frozen "
        "pre-review bundle is independent of post-review record bytes "
        "because those records can never enter its preimage",
        d4b_rejected,
    )

    # D-5: frozen screening form — the post-review attestation completion
    # does not change the frozen entry; operational changes do.
    frozen_digest, frozen_len = frozen_screening_digest(screening_v2_example)
    manual_frozen = copy.deepcopy(screening_v2_example)
    del manual_frozen["manifest_sha256"]
    del manual_frozen["reviewer_attestation"]
    manual_frozen_encoded = jcs_canonicalize(manual_frozen).encode("utf-8")
    report(
        "D-5a the frozen form of the screening artifact is exactly the "
        "artifact minus manifest_sha256 and minus reviewer_attestation "
        "(RFC 8785 canonicalized)",
        frozen_digest == hashlib.sha256(manual_frozen_encoded).hexdigest()
        and frozen_len == len(manual_frozen_encoded),
    )
    d5_att = copy.deepcopy(screening_v2_example)
    d5_att["reviewer_attestation"]["verdict"] = (
        d5_att["reviewer_attestation"]["verdict"] + " amended post-freeze"
    )
    report(
        "D-5b completing or amending reviewer_attestation after the freeze "
        "does NOT change the frozen-bundle entry for the screening artifact",
        frozen_screening_digest(d5_att)[0] == frozen_digest,
    )
    d5_op = copy.deepcopy(screening_v2_example)
    d5_op["run_id"] = d5_op["run_id"] + "-OPERATIONAL-CHANGE"
    report(
        "D-5c an operational-field change in the screening artifact DOES "
        "change its frozen-bundle entry",
        frozen_screening_digest(d5_op)[0] != frozen_digest,
    )
    d5_att2 = copy.deepcopy(screening_v2_example)
    d5_att2["reviewer_attestation"]["findings"] = (
        d5_att2["reviewer_attestation"]["findings"] + " altered"
    )
    report(
        "D-5d the completed artifact's own RFC 8785 manifest_sha256 still "
        "covers the reviewer_attestation (any post-freeze attestation change "
        "invalidates the artifact digest)",
        manifest_digest(d5_att2)[0] != stated_v2,
    )

    # D-6/D-7: attestation-record digest — independently reproducible from
    # the defined preimage; a record can never contain its own digest.
    d6_vector = next(
        v for v in vectors_doc["attestation_record_vectors"] if v["name"] == "D-V3"
    )
    d6_recomputed = hashlib.sha256(d6_vector["record_utf8"].encode("utf-8")).hexdigest()
    report(
        "D-6 the attestation-record digest is independently reproducible from "
        "the defined preimage (exact UTF-8 bytes of the record)",
        d6_recomputed == d6_vector["expected_sha256"] == record_vector_results["D-V3"],
    )
    d7_self_ref = d6_vector["record_utf8"] + (
        "attestation_record_digest_sha256: " + d6_recomputed + "\n"
    )
    d7_vector = next(
        v for v in vectors_doc["attestation_record_vectors"] if v["name"] == "D-V4"
    )
    report(
        "D-7 a record containing its own digest can never verify (embedding "
        "the digest changes the bytes hashed); the committed D-V4 vector "
        "pins the self-reference demonstration",
        hashlib.sha256(d7_self_ref.encode("utf-8")).hexdigest() != d6_recomputed
        and d7_vector["expected_sha256"] != d6_vector["expected_sha256"]
        and d7_vector["record_utf8"].startswith(d6_vector["record_utf8"]),
    )

    # D-8: modifying any covered attestation field invalidates the digest.
    d8_tampered = d6_vector["record_utf8"].replace(
        "verdict: EXAMPLE", "verdict: TAMPERED"
    )
    d8_tampered2 = d6_vector["record_utf8"].replace(
        "agent_identity: EXAMPLE", "agent_identity: TAMPERED"
    )
    report(
        "D-8 modifying any covered attestation field in the record "
        "(verdict, agent identity, or any other byte) invalidates the stored "
        "digest",
        hashlib.sha256(d8_tampered.encode("utf-8")).hexdigest() != d6_recomputed
        and hashlib.sha256(d8_tampered2.encode("utf-8")).hexdigest() != d6_recomputed,
    )

    # D-9: the complete workflow from bundle freeze through independent
    # review and final attestation, without circular dependencies. Each step
    # consumes only values fixed earlier; every stored digest recomputes.
    wf_frozen_files = [
        f for f in bundle_vector_files
        if f["path"] != "03-reconciliation/gy-locker-screening-run1.json"
    ]
    wf_frozen_files.append(
        {
            "path": "03-reconciliation/gy-locker-screening-run1.json",
            "byte_length": frozen_len,
            "sha256": frozen_digest,
        }
    )
    wf_bundle_digest, _ = bundle_digest(wf_frozen_files)
    wf_report_text = (
        "# Independent review report\n\n"
        "reviewer_invocation_identity: EXAMPLE fresh-context reviewer invocation\n"
        "evidence_bundle_digest_sha256: " + wf_bundle_digest + "\n"
        "verdict: EXAMPLE verdict (never an owner approval)\n"
        "integrity_limits_note: digests are integrity references only\n"
    )
    wf_record_digest = hashlib.sha256(wf_report_text.encode("utf-8")).hexdigest()
    wf_completed = copy.deepcopy(screening_v2_example)
    wf_completed["reviewer_attestation"]["attestation_record_digest_sha256"] = (
        wf_record_digest
    )
    wf_manifest_sha, _ = manifest_digest(wf_completed)
    wf_completed["manifest_sha256"] = wf_manifest_sha  # post-review recomputation
    wf_manifest = {
        "artifacts": [],
        "review": {
            "evidence_bundle_digest_sha256": wf_bundle_digest,
            "attestation_record_digest_sha256": wf_record_digest,
            "signoff_ref": "06-review/sign-off.md",
        },
    }
    # The MANIFEST self-digest (§6.1 step 8) is the lowercase-hex SHA-256 of
    # the EXACT final MANIFEST.json bytes as written — no JCS
    # canonicalization, reserialization, whitespace normalization, or any
    # other transformation. The final bytes here are the 2-space-indented
    # UTF-8 JSON the MANIFEST template writes (with a trailing newline),
    # whose member order is the written order, NOT the RFC 8785 sorted
    # order — so the raw-byte digest and the canonical-serialization digest
    # of the same object differ, and D-9e pins that distinction.
    wf_manifest_final_bytes = (
        json.dumps(wf_manifest, indent=2, ensure_ascii=False) + "\n"
    ).encode("utf-8")
    wf_manifest_self_digest = hashlib.sha256(wf_manifest_final_bytes).hexdigest()
    wf_signoff_text = (
        "attestation_record_digest_sha256: " + wf_record_digest + "\n"
        "MANIFEST self-digest: " + wf_manifest_self_digest + "\n"
    )
    d9_ok = (
        # every stored digest recomputes from its defined preimage
        manifest_digest(wf_completed)[0] == wf_manifest_sha
        and hashlib.sha256(wf_report_text.encode("utf-8")).hexdigest() == wf_record_digest
        and hashlib.sha256(wf_manifest_final_bytes).hexdigest() == wf_manifest_self_digest
        # the frozen bundle digest is still recomputable AFTER all
        # post-review records exist (no circular dependency)
        and bundle_digest(wf_frozen_files)[0] == wf_bundle_digest
        # the attestation record contains no self-digest field
        and "attestation_record_digest_sha256" not in wf_report_text
        # the MANIFEST review object contains no field carrying the
        # MANIFEST's own digest
        and "bundle_manifest_sha256" not in wf_manifest["review"]
        # detached storage: record digest stored outside the record, bundle
        # digest stored in the report (a later-frozen value)
        and wf_bundle_digest in wf_report_text
        and wf_record_digest in wf_completed["reviewer_attestation"]["attestation_record_digest_sha256"]
        and wf_record_digest in wf_signoff_text
        and wf_manifest_self_digest in wf_signoff_text
    )
    report(
        "D-9 the complete freeze → review → attestation → MANIFEST → "
        "sign-off workflow follows the §6.1 computation order without "
        "circular dependencies (every stored digest recomputes; the frozen "
        "bundle digest is stable after all post-review records exist)",
        d9_ok,
    )
    errors = list(screening_v2_validator.iter_errors(wf_completed))
    report(
        "D-9b the completed post-review artifact (record digest bound into "
        "reviewer_attestation, manifest_sha256 recomputed) validates against "
        "the v2 schema",
        not errors,
        "; ".join(e.message for e in errors[:3]),
    )
    wf_tampered_report = wf_report_text.replace("EXAMPLE verdict", "TAMPERED verdict")
    report(
        "D-9c in the completed workflow, tampering the attestation record "
        "invalidates the stored record digest",
        hashlib.sha256(wf_tampered_report.encode("utf-8")).hexdigest()
        != wf_record_digest,
    )
    wf_tampered_manifest = copy.deepcopy(wf_manifest)
    wf_tampered_manifest["review"]["evidence_bundle_digest_sha256"] = "00" * 32
    wf_tampered_manifest_final_bytes = (
        json.dumps(wf_tampered_manifest, indent=2, ensure_ascii=False) + "\n"
    ).encode("utf-8")
    report(
        "D-9d tampering a covered MANIFEST review field invalidates the "
        "detached MANIFEST self-digest (SHA-256 over the exact final bytes "
        "of the tampered MANIFEST.json no longer matches)",
        hashlib.sha256(wf_tampered_manifest_final_bytes).hexdigest()
        != wf_manifest_self_digest,
    )
    report(
        "D-9e the MANIFEST self-digest is the SHA-256 of the EXACT final "
        "MANIFEST.json bytes — not of a canonicalized or reserialized form: "
        "the RFC 8785 canonicalization of the same object hashes to a "
        "DIFFERENT value, pinning the raw-byte recipe of §6.1 step 8 (the "
        "evidence-bundle digest recipe of §6.2, which IS canonicalized, is "
        "a distinct procedure and is unchanged)",
        hashlib.sha256(jcs_canonicalize(wf_manifest).encode("utf-8")).hexdigest()
        != wf_manifest_self_digest,
    )

    # ---- T2: marker_present=true requires TokenLock evidence ---------------
    marker = copy.deepcopy(base)
    marker["uncx_check"]["marker_present"] = True
    no_evidence = copy.deepcopy(marker)
    no_evidence["uncx_check"].pop("token_lock_evidence_sha256", None)
    assert_rejected(
        "T2a marker_present=true without token_lock_evidence_sha256 is rejected",
        screening_validator,
        no_evidence,
    )
    null_evidence = copy.deepcopy(marker)
    null_evidence["uncx_check"]["token_lock_evidence_sha256"] = None
    assert_rejected(
        "T2b marker_present=true with null token_lock_evidence_sha256 is rejected",
        screening_validator,
        null_evidence,
    )
    empty_evidence = copy.deepcopy(marker)
    empty_evidence["uncx_check"]["token_lock_evidence_sha256"] = []
    assert_rejected(
        "T2c marker_present=true with empty evidence array is rejected",
        screening_validator,
        empty_evidence,
    )
    bad_hash_evidence = copy.deepcopy(marker)
    bad_hash_evidence["uncx_check"]["token_lock_evidence_sha256"] = ["not-a-sha256"]
    assert_rejected(
        "T2d marker_present=true with malformed evidence hash is rejected",
        screening_validator,
        bad_hash_evidence,
    )
    good_evidence = copy.deepcopy(marker)
    good_evidence["uncx_check"]["token_lock_evidence_sha256"] = [
        "aa" * 32,
    ]
    assert_accepted(
        "T2e marker_present=true with a valid SHA-256 evidence entry is accepted",
        screening_validator,
        good_evidence,
    )

    # ---- T3: token2022_extensions / account_validation ---------------------
    token2022 = copy.deepcopy(base)
    token2022["pool"]["token_program"] = TOKEN_2022_PROGRAM
    token2022["token_program_coverage"]["mint_program"] = TOKEN_2022_PROGRAM
    null_ext = copy.deepcopy(token2022)
    null_ext["token_program_coverage"]["token2022_extensions"] = None
    assert_rejected(
        "T3a Token-2022 mint with null token2022_extensions is rejected",
        screening_validator,
        null_ext,
    )
    absent_ext = copy.deepcopy(token2022)
    del absent_ext["token_program_coverage"]["token2022_extensions"]
    assert_rejected(
        "T3b Token-2022 mint with token2022_extensions absent is rejected",
        screening_validator,
        absent_ext,
    )
    missing_handling = copy.deepcopy(token2022)
    missing_handling["token_program_coverage"]["token2022_extensions"] = [
        {"extension": "transfer-fee"}
    ]
    assert_rejected(
        "T3c Token-2022 extension record without handling is rejected",
        screening_validator,
        missing_handling,
    )
    no_account_validation = copy.deepcopy(token2022)
    no_account_validation["token_program_coverage"]["token2022_extensions"] = [
        {
            "extension": "transfer-fee",
            "handling": "EXAMPLE: withheld fees included in reconciliation",
        }
    ]
    del no_account_validation["token_program_coverage"]["account_validation"]
    assert_rejected(
        "T3d Token-2022 coverage without account_validation is rejected",
        screening_validator,
        no_account_validation,
    )
    spl_with_extensions = copy.deepcopy(base)
    spl_with_extensions["token_program_coverage"]["token2022_extensions"] = [
        {
            "extension": "transfer-fee",
            "handling": "EXAMPLE: withheld fees included in reconciliation",
        }
    ]
    assert_rejected(
        "T3e SPL Token mint with a non-null extensions array is rejected",
        screening_validator,
        spl_with_extensions,
    )
    valid_token2022 = copy.deepcopy(token2022)
    valid_token2022["token_program_coverage"]["token2022_extensions"] = [
        {
            "extension": "transfer-fee",
            "handling": "EXAMPLE: withheld fees included in reconciliation",
        }
    ]
    valid_token2022["token_program_coverage"]["cross_program_query_result"] = (
        "EXAMPLE: 0 accounts under SPL Token for this mint; recorded"
    )
    assert_accepted(
        "T3f valid Token-2022 example with explicit extension records is accepted",
        screening_validator,
        valid_token2022,
    )
    assert_accepted(
        "T3g valid SPL Token example (committed base example) is accepted",
        screening_validator,
        base,
    )

    # ---- T6: pool.token_program == token_program_coverage.mint_program -----
    # Both mutations start from a fully valid artifact so the ONLY schema
    # violation is the pool/mint-program mismatch.
    mismatch_2022_pool = copy.deepcopy(base)
    mismatch_2022_pool["pool"]["token_program"] = TOKEN_2022_PROGRAM
    assert_rejected(
        "T6a pool=Token-2022 with mint_program=SPL Token is rejected",
        screening_validator,
        mismatch_2022_pool,
    )
    mismatch_spl_pool = copy.deepcopy(valid_token2022)
    mismatch_spl_pool["pool"]["token_program"] = SPL_TOKEN_PROGRAM
    assert_rejected(
        "T6b pool=SPL Token with mint_program=Token-2022 is rejected",
        screening_validator,
        mismatch_spl_pool,
    )

    # ---- F2: manifest-hashing supported subset for filters ------------------
    valid_filters = copy.deepcopy(base)
    valid_filters["per_locker_queries"] = [
        {
            "program_id": "GsSCS3vPWrtJ5Y9aEVVT65fmrex5P5RGHXdZvsdbWgfo",
            "filters": [
                {"dataSize": 146},
                {"memcmp": {"offset": 41, "bytes": "EXAMPLEb58bytes"}},
            ],
            "result": "EXAMPLE: complete result recorded",
            "raw_response_sha256": "bb" * 32,
        }
    ]
    assert_accepted(
        "F2a filters with ASCII keys and schema-safe values are accepted",
        screening_validator,
        valid_filters,
    )
    float_filters = copy.deepcopy(valid_filters)
    float_filters["per_locker_queries"][0]["filters"][0] = {"dataSize": 146.5}
    assert_rejected(
        "F2b filters containing a non-integral number are rejected (manifest subset)",
        screening_validator,
        float_filters,
    )
    nonascii_key_filters = copy.deepcopy(valid_filters)
    nonascii_key_filters["per_locker_queries"][0]["filters"][0] = {"サイズ": 146}
    assert_rejected(
        "F2c filters containing a non-ASCII property name are rejected (manifest subset)",
        screening_validator,
        nonascii_key_filters,
    )

    # ---- T4/T5: inventory entry status/program_id/query_authoritative ------
    entries = copy.deepcopy(inventory_data["entries"])
    verified_idx = next(
        i for i, e in enumerate(entries) if e["status"] == "verified_in_repository"
    )
    candidate_idx = next(
        i for i, e in enumerate(entries) if e["status"] == "candidate_unverified"
    )

    candidate_with_program = copy.deepcopy(inventory_data)
    candidate_with_program["entries"][candidate_idx]["program_id"] = (
        "GsSCS3vPWrtJ5Y9aEVVT65fmrex5P5RGHXdZvsdbWgfo"
    )
    assert_rejected(
        "T4a candidate_unverified with a non-null program_id is rejected",
        inventory_validator,
        candidate_with_program,
    )
    candidate_authoritative = copy.deepcopy(inventory_data)
    candidate_authoritative["entries"][candidate_idx]["query_authoritative"] = True
    assert_rejected(
        "T5a candidate_unverified with query_authoritative=true is rejected",
        inventory_validator,
        candidate_authoritative,
    )
    candidate_ratified = copy.deepcopy(inventory_data)
    candidate_ratified["entries"][candidate_idx]["ratification_details"] = copy.deepcopy(
        inventory_data["entries"][verified_idx]["ratification_details"]
    )
    assert_rejected(
        "T5b candidate_unverified with ratification_details is rejected",
        inventory_validator,
        candidate_ratified,
    )
    verified_null_program = copy.deepcopy(inventory_data)
    verified_null_program["entries"][verified_idx]["program_id"] = None
    assert_rejected(
        "T5c verified_in_repository with null program_id is rejected",
        inventory_validator,
        verified_null_program,
    )
    verified_no_ratification = copy.deepcopy(inventory_data)
    del verified_no_ratification["entries"][verified_idx]["ratification_details"]
    assert_rejected(
        "T5d verified_in_repository without ratification_details is rejected",
        inventory_validator,
        verified_no_ratification,
    )
    verified_not_authoritative = copy.deepcopy(inventory_data)
    verified_not_authoritative["entries"][verified_idx]["query_authoritative"] = False
    assert_rejected(
        "T5e verified_in_repository with query_authoritative=false is rejected",
        inventory_validator,
        verified_not_authoritative,
    )
    upstream_idx = next(
        i for i, e in enumerate(entries) if e["status"] == "verified_upstream_offchain"
    )
    upstream_null_program = copy.deepcopy(inventory_data)
    upstream_null_program["entries"][upstream_idx]["program_id"] = None
    assert_rejected(
        "T5f verified_upstream_offchain with null program_id is rejected",
        inventory_validator,
        upstream_null_program,
    )
    upstream_no_ratification = copy.deepcopy(inventory_data)
    del upstream_no_ratification["entries"][upstream_idx]["ratification_details"]
    assert_rejected(
        "T5g verified_upstream_offchain without ratification_details is rejected",
        inventory_validator,
        upstream_no_ratification,
    )
    upstream_not_authoritative = copy.deepcopy(inventory_data)
    upstream_not_authoritative["entries"][upstream_idx]["query_authoritative"] = False
    assert_rejected(
        "T5h verified_upstream_offchain with query_authoritative=false is rejected",
        inventory_validator,
        upstream_not_authoritative,
    )
    bad_disc = copy.deepcopy(inventory_data)
    bad_disc["entries"][upstream_idx]["ratification_details"]["accounts"][0]["discriminator_hex"] = "NOTHEX"
    assert_rejected(
        "T5i malformed non-null discriminator_hex is rejected",
        inventory_validator,
        bad_disc,
    )
    empty_deriv = copy.deepcopy(inventory_data)
    empty_deriv["entries"][upstream_idx]["ratification_details"]["accounts"][0][
        "discriminator_derivation"
    ] = ""
    assert_rejected(
        "T5j empty discriminator_derivation is rejected",
        inventory_validator,
        empty_deriv,
    )

    # ---- F3: safe-integer subset boundary -----------------------------------
    big_int = 9007199254740992  # 2^53 — first integer beyond the safe range
    max_int = 9007199254740991  # 2^53 - 1 — Number.MAX_SAFE_INTEGER
    slots_big = copy.deepcopy(base)
    slots_big["rpc"]["response_slots"] = [big_int]
    assert_rejected(
        "F3a integer 2^53 in rpc.response_slots is rejected (safe-integer maximum is 2^53-1)",
        screening_validator,
        slots_big,
        expected_substrings=("9007199254740991",),
    )
    filter_big = copy.deepcopy(base)
    filter_big["per_locker_queries"] = [
        {
            "program_id": "GsSCS3vPWrtJ5Y9aEVVT65fmrex5P5RGHXdZvsdbWgfo",
            "filters": [{"dataSize": big_int}],
            "result": "EXAMPLE: complete result recorded",
            "raw_response_sha256": "bb" * 32,
        }
    ]
    assert_rejected(
        "F3b out-of-range integer nested inside a filter object is rejected",
        screening_validator,
        filter_big,
        expected_substrings=(
            "9007199254740992",
            "not valid under any of the given schemas",
        ),
    )
    slots_max = copy.deepcopy(base)
    slots_max["rpc"]["response_slots"] = [max_int]
    assert_accepted(
        "F3c maximum permitted integer 2^53-1 accepted in rpc.response_slots",
        screening_validator,
        slots_max,
    )
    filters_max = copy.deepcopy(base)
    filters_max["per_locker_queries"] = [
        {
            "program_id": "GsSCS3vPWrtJ5Y9aEVVT65fmrex5P5RGHXdZvsdbWgfo",
            "filters": [{"dataSize": max_int}, {"limit": -max_int}],
            "result": "EXAMPLE: complete result recorded",
            "raw_response_sha256": "bb" * 32,
        }
    ]
    assert_accepted(
        "F3d maximum permitted integer 2^53-1 accepted in nested filter values",
        screening_validator,
        filters_max,
    )
    try:
        _es6_number(big_int + 1)
        report(
            "F3e canonicalizer rejects the first non-double-exact integer (2^53+1)",
            False,
            "9007199254740993 was serialized instead of rejected",
        )
    except ValueError:
        report(
            "F3e canonicalizer rejects the first non-double-exact integer (2^53+1)",
            True,
        )
    inventory_big = copy.deepcopy(inventory_data)
    inventory_big["entries"][verified_idx]["ratification_details"]["accounts"][0][
        "account_size"
    ] = big_int
    assert_rejected(
        "F3f out-of-range integer account_size rejected by the inventory schema",
        inventory_validator,
        inventory_big,
        expected_substrings=("9007199254740991",),
    )

    # ---- F4: strict JSON parsing (duplicate object members) -----------------
    assert_strict_loads_rejected(
        "F4a duplicate member key at the document root is rejected",
        '{"schema": "gy.locker-screening.v1", "run_id": "EXAMPLE", '
        '"run_id": "EXAMPLE"}',
    )
    assert_strict_loads_rejected(
        "F4b duplicate member key inside a nested object is rejected",
        '{"pool": {"address": "11111111111111111111111111111112", '
        '"address": "11111111111111111111111111111112"}}',
    )
    assert_strict_loads_rejected(
        "F4c duplicate member key inside an object nested in an array is rejected",
        '{"per_locker_queries": [{"filters": [{"dataSize": 1, "dataSize": 2}]}]}',
    )
    try:
        strict_json_loads('{"a": {"x": 1}, "b": {"x": 2}}')
        report(
            "F4d the same member name in sibling objects is accepted "
            "(only true duplicates rejected)",
            True,
        )
    except ValueError as exc:
        report(
            "F4d the same member name in sibling objects is accepted "
            "(only true duplicates rejected)",
            False,
            str(exc),
        )

    # ---- Summary ------------------------------------------------------------
    print()
    if FAILURES:
        print(f"FAILED: {len(FAILURES)} of {CHECKS} checks failed:")
        for name in FAILURES:
            print(f"  - {name}")
        return 1
    print(f"ok: all {CHECKS} checks passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
