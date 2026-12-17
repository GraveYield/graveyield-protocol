#!/usr/bin/env bash
# D5 run-day copy-out tooling (run-day-checklist.md RC-1.2, blocker-closure plan Track A-2).
#
# Downloads the three Actions artifacts of a given graveyield-protocol
# `claims-snapshot.yml` run, computes sha256 + byte length for each extracted
# file, and exports the workflow log with secret-adjacent material redacted.
#
# Actions artifact retention is 30 days (claims-snapshot.yml); workflow logs
# are retained for a limited window — copy-out is MANDATORY (checklist R-2).
#
# Usage:
#   GH_TOKEN=<token> scripts/copy_out_run_artifacts.sh <run_id> [output_dir]
#   (optional) GY_EXPECTED_COMMIT=<sha>   pin the approved main-tip SHA
#
# ── API ENDPOINT PINNING (test-only override, fail-closed) ─────────────
# The production API base is HARDCODED to https://api.github.com. There is
# no way to point this script at any other endpoint in production mode.
# A test-only override exists solely under an explicit opt-in mode:
#   GY_TEST_MODE=1 GY_TEST_API_BASE=http://127.0.0.1:<port>
# GY_TEST_MODE must be exactly "1"; anything else fails closed. In test
# mode the override is validated BEFORE any credential is written to a
# request config and BEFORE any authenticated request:
#   * scheme must be exactly http (a local test server; no TLS bypass
#     semantics are introduced — production keeps verified https)
#   * the host must be a LOOPBACK IP LITERAL: an IPv4 address inside
#     127.0.0.0/8 or the IPv6 address ::1. Hostnames (including
#     "localhost") are never accepted and DNS is never consulted — a name
#     that happens to resolve to loopback can never pass. IPv4-mapped
#     IPv6 forms and IPv6 zone IDs fail closed. Control, whitespace and
#     non-ASCII characters anywhere in the URL are rejected before
#     parsing, so no parser/curl differential can smuggle a host through.
#   * no URL userinfo, no query string, no fragment; the path must be
#     empty or "/"; the port must be explicit-or-default and must not be
#     443 (a would-be production TLS port on a local plain-http server).
# In production mode the presence of ANY test-only control (GY_TEST_MODE,
# GY_TEST_API_BASE, GY_TEST_CONFLICT_ACT, or the removed legacy seam
# GY_TEST_PRE_PROMOTE_CMD) FAILS CLOSED — test-only controls can never be
# silently ignored and production can never be switched into test
# behavior. The legacy seam variable GY_API_BASE is rejected in every
# mode.
#
# ── TEST-ONLY CONFLICT-ACTION SEAM (Finding-B regression tests) ────────
# GY_TEST_CONFLICT_ACT=<action> (only honored when GY_TEST_MODE=1) runs a
# NARROW, ENUMERATED action at the exact pre-promotion boundary so the
# regression tests can deterministically create a colliding destination
# AFTER the startup check and BEFORE promotion. It is NOT a shell hook and
# accepts no shell text: only the enumerated actions (mkdir_dest,
# mkdir_dest_sentinel, file_dest, symlink_dest) are valid; any unknown or
# injected value fails closed. The helper runs under `env -i` with a
# minimal allowlist environment (PATH only) — it never receives GH_TOKEN
# or any other parent-environment variable, never receives secrets via
# argv/stdin, and refuses to run if credential-like material appears in
# its environment. A failing or rejected action aborts promotion
# (fail-closed); the atomic no-replace rename runs after it, unchanged.
# Nothing in the run-day flow sets any GY_TEST_* variable.
#
# Requirements: curl, unzip, jq, python3, sha256sum.
#
# ── CREDENTIAL HANDLING (actual security properties) ──────────────────────
# The GH_TOKEN value is written to a per-invocation temporary curl config
# file (mode 0600, directory 0700) and consumed by curl via `--config`.
# The token therefore does NOT appear in any command-line argument of any
# process (curl reads it from the config file; the write uses the shell
# `printf` builtin, so no child process argv ever carries it). Shell tracing
# is forcibly disabled (`set +x` is re-asserted after option parsing) so
# `bash -x` cannot echo the token. The log redactor receives the token via
# the inherited GH_TOKEN environment variable (not argv) and scrubs its
# value from exported logs as defense in depth.
#
# RESIDUAL LIMITATIONS (honest disclosure, not eliminated channels):
#   * While the script runs, the token exists in: the GH_TOKEN environment
#     of the script process tree, and the 0600 curl config file. A same-UID
#     process or root can read both (process memory / environ / the file).
#   * A core dump of the script or curl (if core dumps are enabled) could
#     capture the token. Core-dump capture is not disabled here; harden the
#     host (`ulimit -c 0` / coredump settings) if that matters.
#   * `ps`-style argv inspection does NOT expose the token, by design.
#   * The EXIT/INT/TERM trap removes the temporary credential directory on
#     normal exit, handled errors, and interrupt/termination signals.
#     SIGKILL cannot be handled by any shell — if the script is SIGKILLed,
#     the credential directory may remain in $TMPDIR until reboot; scan for
#     `gy-copyout-cred.*` if that happens.
#
# ── EVIDENCE SAFETY ───────────────────────────────────────────────────────
# The final destination directory must NOT exist: the script refuses to run
# if it (or a prior digest/manifest) is present, so previously collected
# evidence can never be overwritten or mixed. Collection happens in a unique
# staging directory and is promoted with renameat2(RENAME_NOREPLACE) — an
# ATOMIC NO-REPLACE operation: if the destination came into existence after
# the startup check (empty or nonempty, file, directory or symlink), the
# rename fails and the staging directory is discarded; an existing
# destination is never replaced, merged into or modified. Promotion is
# followed by verification of the completion marker
# (`COLLECTION-COMPLETE.txt`), written as the LAST file inside staging. A
# directory without the marker is not a completed collection. Archives are
# integrity-tested (`unzip -t`) and fully validated BEFORE extraction
# (absolute paths, `..`, backslashes, duplicate entries, size cap, control
# characters in entry names, and entry file types: only ordinary regular
# files and directory entries are accepted — symbolic links, FIFOs, device
# and socket entries, and entries with missing, non-Unix or ambiguous
# file-type metadata are rejected; the pre-extraction validator decides, not
# `unzip`). Extraction never uses overwrite modes. Producer artifact
# archives must additionally contain exactly the canonical producer file set
# for their artifact name, and the collected files are placed in the
# canonical D5 evidence-bundle layout (see
# docs/ops/d5-run-preparation/copyout-bundle-mapping.md).
set -euo pipefail
set +x  # defense in depth: never allow tracing to echo credential material

REPO="GraveYield/graveyield-protocol"
WORKFLOW_PATH=".github/workflows/claims-snapshot.yml"
WORKFLOW_NAME="grave-snapshotter-cli"     # MUST equal the workflow's `name:` (I-06 identity lock-step)
EXPECTED_EVENT="workflow_dispatch"        # the ONLY trigger the production workflow declares
EXPECTED_BRANCH="main"
MAX_ARCHIVE_BYTES=$((512 * 1024 * 1024))  # per-archive uncompressed size cap

RUN_ID="${1:?usage: copy_out_run_artifacts.sh <run_id> [output_dir]}"
OUT="${2:-01-producer-run-run-${RUN_ID}}"
EXPECTED_COMMIT="${GY_EXPECTED_COMMIT:-}"

die() { echo "FAIL-CLOSED: $*" >&2; exit 1; }

# ── API endpoint pinning + test-mode gate ────────────────────────────
# Runs BEFORE any credential file is created and BEFORE any authenticated
# request, so a rejected configuration can never transmit the token.
PROD_API_BASE="https://api.github.com"   # the ONLY production endpoint
API_BASE="$PROD_API_BASE"

# Legacy override seam was removed: its presence is refused in EVERY mode.
[ -z "${GY_API_BASE:-}" ] || die "GY_API_BASE is no longer honored — the production endpoint is fixed to $PROD_API_BASE; use GY_TEST_MODE=1 + GY_TEST_API_BASE for local test servers"

GY_TEST_MODE="${GY_TEST_MODE:-}"
if [ -n "$GY_TEST_MODE" ]; then
  [ "$GY_TEST_MODE" = "1" ] || die "GY_TEST_MODE must be exactly '1' — the offending value is never rendered to the terminal (it is untrusted input; see the control-character discipline used by the archive validator)"
  TEST_API_BASE="${GY_TEST_API_BASE:-}"
  [ -n "$TEST_API_BASE" ] || die "GY_TEST_MODE=1 requires GY_TEST_API_BASE (URL of a local loopback test server)"
  python3 - "$TEST_API_BASE" <<'PYEOF' || die "GY_TEST_API_BASE rejected: must be http://<loopback-IP-literal>[:port] with no userinfo/query/fragment/unexpected path — hostnames and non-loopback addresses are never accepted and DNS is never consulted"
# NOTE: the leading-zero IPv4 rejection below relies on ipaddress refusing
# non-dotted spellings (Python >= 3.9.5). On older interpreters a spelling
# such as '0177.0.0.1' could be accepted here while curl/getaddrinfo parse
# it as octal — the regression test ep_v4_leading_zeros pins this behavior.
import ipaddress, sys
from urllib.parse import urlsplit
raw = sys.argv[1]
try:
    # Raw-string guard (defense in depth BEFORE structural parsing): the
    # parser below strips C0 controls and surrounding whitespace, while curl
    # receives the raw string — so characters outside a strict URL charset
    # are refused outright and can never create a parser/curl differential.
    if any((ord(c) < 0x21) or (ord(c) == 0x7f) or (ord(c) > 0x7e) for c in raw):
        raise ValueError("URL contains control, whitespace or non-ASCII characters")
    u = urlsplit(raw)
    if u.scheme != "http":
        raise ValueError(f"unexpected scheme {u.scheme!r} (only http is allowed for a local test server)")
    if u.username is not None or u.password is not None:
        raise ValueError("URL userinfo is not allowed")
    if u.query or u.fragment:
        raise ValueError("URL query/fragment is not allowed")
    if u.path not in ("", "/"):
        raise ValueError(f"unexpected path {u.path!r}")
    host = u.hostname  # never resolved against DNS; must be an IP literal
    if host is None:
        raise ValueError("missing host")
    if "%" in host:
        raise ValueError("IPv6 zone IDs are not accepted (fail-closed)")
    try:
        addr = ipaddress.ip_address(host)
    except ValueError:
        raise ValueError(f"host {host!r} is not an IP literal (hostnames are never accepted)")
    if isinstance(addr, ipaddress.IPv6Address) and addr.ipv4_mapped is not None:
        raise ValueError("IPv4-mapped IPv6 addresses are not accepted (fail-closed)")
    if not addr.is_loopback:
        raise ValueError(f"host {host!r} is not a loopback address")
    port = u.port
    if port == 0:
        raise ValueError("port 0 is not allowed")
    if port == 443:
        raise ValueError("port 443 is not a local test-server port")
except ValueError as e:
    print(f"rejected: {e}", file=sys.stderr)
    sys.exit(1)
PYEOF
  API_BASE="$TEST_API_BASE"
  echo "NOTICE: test mode active (GY_TEST_MODE=1) — API base is the local loopback server $API_BASE" >&2
else
  # Production mode: ANY test-only control present fails closed. A test
  # control is never silently ignored and never switches production into
  # test behavior.
  for v in GY_TEST_API_BASE GY_TEST_CONFLICT_ACT GY_TEST_PRE_PROMOTE_CMD; do
    [ -z "${!v:-}" ] || die "test-only control $v is set but GY_TEST_MODE is not '1' — refusing (fail-closed)"
  done
fi

# ── Argument validation ──
[ -n "${GH_TOKEN:-}" ] || die "GH_TOKEN not set (read-only token is sufficient)"
[[ "$RUN_ID" =~ ^[0-9]+$ ]] || die "run id must be numeric (got non-numeric input)"
case "$OUT" in
  */*|.*|'') die "destination must be a simple directory name with no path components (got '$OUT')";;
esac
[ ! -e "$OUT" ] && [ ! -L "$OUT" ] || die "destination '$OUT' already exists — refusing to overwrite or mix prior evidence"
[ ! -e "${OUT}.sha256" ] || die "prior digest file '${OUT}.sha256' exists — refusing"
[ ! -e "${OUT}.artifact-digests.txt" ] || die "prior digest file '${OUT}.artifact-digests.txt' exists — refusing"
command -v curl >/dev/null || die "curl required"
command -v jq >/dev/null || die "jq required"
command -v unzip >/dev/null || die "unzip required"
command -v python3 >/dev/null || die "python3 required"

# ── Temporary credential + staging directories with cleanup trap ──
umask 077
CRED_DIR=$(mktemp -d "${TMPDIR:-/tmp}/gy-copyout-cred.XXXXXXXX")
STAGING=$(mktemp -d "./${OUT}.staging.XXXXXXXX")
cleanup() { rm -rf -- "$CRED_DIR" "$STAGING"; }
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

CURLCFG="$CRED_DIR/curl.cfg"
printf 'header = "Authorization: Bearer %s"\n' "$GH_TOKEN" > "$CURLCFG"  # builtin printf: token never in a child argv
chmod 600 "$CURLCFG"

# http <url> <outfile> <expected-mime-prefix>
# Fail closed on any non-200 status, unexpected redirect, empty body, or
# wrong content type BEFORE anything parses the body. Never follows
# redirects: a redirect must not be silently honored with credentials
# attached.
http() {
  local url="$1" out="$2" want_mime="$3" res code mime curl_rc=0
  res=$(curl --config "$CURLCFG" -sS --connect-timeout 15 --max-time 300 \
             -o "$out" -w '%{http_code} %{content_type}' "$url" 2>"$STAGING/curl.err") || curl_rc=$?
  [ "$curl_rc" = "0" ] || die "request to $url failed (curl exit $curl_rc): $(tr '\n' ' ' < "$STAGING/curl.err" | head -c 300)"
  code=${res%% *}; mime=${res#* }
  case "$code" in
    200) ;;
    301|302|303|307|308) die "unexpected redirect (HTTP $code) for $url — refusing to follow" ;;
    401|403) die "authentication/authorization failure (HTTP $code) — check GH_TOKEN scopes" ;;
    404) die "not found (HTTP 404): $url" ;;
    429) die "rate limited (HTTP 429) — retry later" ;;
    500|502|503|504) die "server error (HTTP $code) — retry later" ;;
    *) die "unexpected HTTP status '$code' for $url" ;;
  esac
  [ -s "$out" ] || die "empty response body from $url"
  case "$mime" in
    "$want_mime"*) ;;
    *) die "unexpected content type '$mime' (wanted $want_mime*) from $url" ;;
  esac
}


# extract_and_validate_redirect_url <header_file>
# Parses HTTP response headers from Hop 1, requires exactly one Location
# header (handling RFC 9110 optional whitespace after ':'), and validates the
# redirect target fail-closed:
#   * Strict printable-ASCII URL charset, forbidding '"' and '\' so the URL
#     is safe inside a mode-0600 curl --config file (never passed in argv).
#   * No URL userinfo or fragment.
#   * In GY_TEST_MODE=1: http://<loopback-IP-literal>[:port]/... only
#     (matches the API_BASE loopback IP-literal gate; DNS never consulted).
#   * In production mode: https:// only, default/443 port, and host must match
#     GitHub Actions' official download domains (*.actions.githubusercontent.com,
#     *.objects.githubusercontent.com, or productionresultssa<N>.blob.core.windows.net).
extract_and_validate_redirect_url() {
  local hdr_file="$1"
  GY_TEST_MODE="$GY_TEST_MODE" python3 - "$hdr_file" <<'PYEOF'
import ipaddress, os, re, sys
from urllib.parse import urlsplit

hdr_file = sys.argv[1]
test_mode = os.environ.get("GY_TEST_MODE", "") == "1"

ALLOWED_PROD_SUFFIXES = (
    ".actions.githubusercontent.com",
    ".objects.githubusercontent.com",
)
ALLOWED_AZURE_BLOB_RE = re.compile(r"^productionresultssa[0-9]+\.blob\.core\.windows\.net$")

try:
    locs = []
    with open(hdr_file, "rb") as fh:
        for raw_line in fh:
            line = raw_line.rstrip(b"\r\n")
            if not line:
                continue
            colon = line.find(b":")
            if colon <= 0:
                continue
            name = line[:colon].decode("latin-1").strip().lower()
            if name == "location":
                val = line[colon + 1:].decode("latin-1").strip()
                locs.append(val)
    if len(locs) != 1:
        raise ValueError(f"expected exactly 1 Location header, found {len(locs)}")
    raw = locs[0]
    if not raw:
        raise ValueError("empty Location header")
    if any((ord(c) < 0x21) or (ord(c) == 0x7f) or (ord(c) > 0x7e) or (c in '"\\') for c in raw):
        raise ValueError("redirect URL contains disallowed, control, whitespace, quote, backslash, or non-ASCII characters")
    u = urlsplit(raw)
    if u.username is not None or u.password is not None:
        raise ValueError("redirect URL userinfo is not allowed")
    if u.fragment:
        raise ValueError("redirect URL fragment is not allowed")
    host = u.hostname
    if host is None:
        raise ValueError("redirect URL missing host")
    if "%" in host:
        raise ValueError("redirect URL IPv6 zone IDs are not accepted (fail-closed)")
    port = u.port
    if port == 0:
        raise ValueError("redirect URL port 0 is not allowed")

    if test_mode:
        if u.scheme != "http":
            raise ValueError(f"test-mode redirect requires http scheme (got {u.scheme!r})")
        try:
            addr = ipaddress.ip_address(host)
        except ValueError:
            raise ValueError(f"test-mode redirect host {host!r} is not an IP literal")
        if isinstance(addr, ipaddress.IPv6Address) and addr.ipv4_mapped is not None:
            raise ValueError("IPv4-mapped IPv6 redirect addresses are not accepted")
        if not addr.is_loopback:
            raise ValueError(f"test-mode redirect host {host!r} is not a loopback address")
        if port == 443:
            raise ValueError("port 443 is not a local test-server port")
    else:
        if u.scheme != "https":
            raise ValueError(f"production redirect requires https scheme (got {u.scheme!r})")
        if port not in (None, 443):
            raise ValueError(f"unexpected production redirect port {port}")
        h = host.lower()
        if h.endswith("."):
            raise ValueError("trailing dot in redirect hostname is not allowed")
        try:
            ipaddress.ip_address(h)
            raise ValueError("IP literal redirect host is not allowed in production")
        except ValueError as e:
            if "IP literal" in str(e):
                raise
        ok_host = (
            any(h.endswith(sfx) and len(h) > len(sfx) for sfx in ALLOWED_PROD_SUFFIXES)
            or bool(ALLOWED_AZURE_BLOB_RE.match(h))
        )
        if not ok_host:
            raise ValueError(f"redirect host {h!r} is not an allowlisted GitHub download host")
    print(raw)
except ValueError as e:
    print(f"rejected: {e}", file=sys.stderr)
    sys.exit(1)
PYEOF
}

# http_download_zip <url> <outfile>
# Two-hop credential-stripping downloader for GitHub Actions artifact-zip
# and workflow-log endpoints, which return HTTP 302 to a pre-signed blob URL.
#   * Hop 1 sends GH_TOKEN via --config "$CURLCFG" (no -L). Accepts 200
#     (direct ZIP, e.g. local test server) or 302 with a single Location:.
#   * Hop 2 validates Location: fail-closed and passes it via a mode-0600
#     curl config file in $CRED_DIR (never in argv, no Authorization header,
#     no -L, single-hop only). Stderr goes to $CRED_DIR so pre-signed SAS
#     query parameters can never leak into $STAGING/curl.err or the output.
http_download_zip() {
  local url="$1" out="$2" hdr="$CRED_DIR/redirect.hdr" rcfg="$CRED_DIR/redirect.cfg" rerr="$CRED_DIR/redirect.err"
  local res code mime curl_rc=0 loc=""
  rm -f -- "$hdr" "$rcfg" "$rerr" "$out"
  res=$(curl --config "$CURLCFG" -sS --connect-timeout 15 --max-time 300 \
             -D "$hdr" -o "$out" -w '%{http_code} %{content_type}' "$url" 2>"$STAGING/curl.err") || curl_rc=$?
  [ "$curl_rc" = "0" ] || { rm -f -- "$hdr"; die "request to $url failed (curl exit $curl_rc): $(tr '\n' ' ' < "$STAGING/curl.err" | head -c 300)"; }
  code=${res%% *}; mime=${res#* }
  case "$code" in
    200)
      rm -f -- "$hdr"
      ;;
    302)
      loc=$(extract_and_validate_redirect_url "$hdr") || { rm -f -- "$hdr" "$out"; die "redirect target for $url failed validation — refusing to follow"; }
      rm -f -- "$hdr" "$out"
      printf 'url = "%s"\n' "$loc" > "$rcfg"
      chmod 600 "$rcfg"
      curl_rc=0
      res=$(curl --config "$rcfg" -sS --connect-timeout 15 --max-time 300 \
                 -o "$out" -w '%{http_code} %{content_type}' 2>"$rerr") || curl_rc=$?
      rm -f -- "$rcfg"
      if [ "$curl_rc" != "0" ]; then
        rm -f -- "$rerr"
        die "redirected download for $url failed (curl exit $curl_rc)"
      fi
      rm -f -- "$rerr"
      code=${res%% *}; mime=${res#* }
      case "$code" in
        200) ;;
        301|302|303|307|308) die "chained redirect (HTTP $code) on download for $url — refusing (single-hop only)" ;;
        401|403) die "redirected download authorization failure (HTTP $code) for $url" ;;
        404) die "redirected download not found (HTTP 404) for $url" ;;
        429) die "redirected download rate limited (HTTP 429) — retry later" ;;
        500|502|503|504) die "redirected download server error (HTTP $code) — retry later" ;;
        *) die "unexpected HTTP status '$code' on redirected download for $url" ;;
      esac
      ;;
    301|303|307|308) rm -f -- "$hdr"; die "unexpected redirect (HTTP $code) for $url — refusing to follow" ;;
    401|403) rm -f -- "$hdr"; die "authentication/authorization failure (HTTP $code) — check GH_TOKEN scopes" ;;
    404) rm -f -- "$hdr"; die "not found (HTTP 404): $url" ;;
    429) rm -f -- "$hdr"; die "rate limited (HTTP 429) — retry later" ;;
    500|502|503|504) rm -f -- "$hdr"; die "server error (HTTP $code) — retry later" ;;
    *) rm -f -- "$hdr"; die "unexpected HTTP status '$code' for $url" ;;
  esac
  [ -s "$out" ] || die "empty response body from $url"
  case "$mime" in
    application/zip*|application/octet-stream*) ;;
    *) die "unexpected content type '$mime' (wanted application/zip* or application/octet-stream*) from $url" ;;
  esac
}

json_ok() { jq -e . "$1" >/dev/null 2>&1 || die "malformed JSON response (saved for inspection: $1)"; }
zip_ok() {
  [ "$(head -c 2 "$1" 2>/dev/null)" = "PK" ] || die "not a ZIP archive (bad magic): $1"
  unzip -t -qq "$1" >/dev/null 2>&1 || die "ZIP integrity check failed (truncated/corrupt): $1"
}

# archive_safe <zip> [expected-file-set] — fail closed BEFORE extraction:
#   * absolute paths, '..' traversal, backslashes
#   * duplicate entries and oversized uncompressed totals
#   * control characters (Unicode category Cc: NUL, newline, carriage
#     return, tab, DEL, C1, ...) anywhere in an entry name — diagnostics
#     render names with repr() and a length cap, so raw control bytes or
#     terminal-escape sequences never reach the log/terminal
#   * entry file types: only ordinary regular files and directory entries
#     are accepted. Symbolic links, FIFOs, character/block devices and
#     sockets are rejected. Fail-closed on missing, non-Unix or malformed
#     file-type metadata (external_attr==0, create_system!=3, or a mode
#     whose format field is neither regular nor directory) — an ambiguous
#     entry is never silently treated as a safe regular file. The
#     PRE-EXTRACTION validator makes this decision; unzip is not trusted
#     to reject unsafe entries.
#   * if an expected file set (comma-separated) is given, the archive's
#     regular-file entries must match it EXACTLY (canonical producer
#     artifact contents for that artifact name).
archive_safe() {
  python3 - "$1" "$MAX_ARCHIVE_BYTES" "${2:-}" <<'PYEOF'
import sys, unicodedata, zipfile
path, cap, expected = sys.argv[1], int(sys.argv[2]), sys.argv[3]

def render(n):
    if len(n) > 240:
        n = n[:240] + "...<truncated>"
    return repr(n)  # escapes control bytes; safe for terminal/log output

S_IFMT, S_IFREG, S_IFDIR = 0o170000, 0o100000, 0o040000
SPECIAL = {0o120000: "symbolic link", 0o010000: "FIFO", 0o020000: "character device",
           0o060000: "block device", 0o140000: "socket"}
seen, file_names, total, bad = set(), set(), 0, []
with zipfile.ZipFile(path) as z:
    for i in z.infolist():
        n = i.filename
        if any(unicodedata.category(c) == "Cc" for c in n):
            bad.append(f"control character in entry name: {render(n)}")
        if n.startswith("/") or ".." in n.split("/") or "\\" in n:
            bad.append(f"unsafe entry: {render(n)}")
        if n in seen:
            bad.append(f"duplicate entry: {render(n)}")
        seen.add(n)
        total += i.file_size
        if total > cap:
            bad.append(f"uncompressed total exceeds {cap} bytes")
        mode = (i.external_attr >> 16) & 0xFFFF
        fmt = mode & S_IFMT
        if i.external_attr == 0:
            bad.append(f"missing file-type metadata (external_attr=0): {render(n)}")
        elif i.create_system != 3:
            bad.append(f"non-Unix file-type metadata (create_system={i.create_system}): {render(n)}")
        elif fmt not in (S_IFREG, S_IFDIR):
            kind = SPECIAL.get(fmt, f"unsupported file type {oct(fmt)}")
            bad.append(f"{kind} entry rejected: {render(n)}")
        elif fmt == S_IFREG:
            file_names.add(n)
if expected:
    want = {x for x in expected.split(",") if x}
    for m in sorted(want - file_names):
        bad.append(f"archive is missing expected file entry: {render(m)}")
    for e in sorted(file_names - want):
        bad.append(f"archive contains unexpected file entry: {render(e)}")
if bad:
    print("\n".join(bad), file=sys.stderr)
    sys.exit(1)
PYEOF
}

# canonical producer contents per artifact name (exact-byte files, no
# renaming or substitution: the archive's own file names ARE the canonical
# evidence-bundle names — see docs/ops/d5-run-preparation/
# evidence-bundle-template.md §1 and copyout-bundle-mapping.md)
CANONICAL_FILES=(claims-artifact.json claims-artifact.sha256 claims-artifact.bytes claims-artifact-provenance.json sink-ledger.json)
expected_inner() {
  case "$1" in
    claims-artifact.json)       printf 'claims-artifact.json';;
    claims-artifact-provenance) printf 'claims-artifact.sha256,claims-artifact.bytes,claims-artifact-provenance.json';;
    sink-ledger.json)           printf 'sink-ledger.json';;
    *) die "unknown producer artifact name '$1'";;
  esac
}

# ── 1. Run record: full identity lock-step before ANY download ──
run_json="$STAGING/run.json.http"
http "$API_BASE/repos/$REPO/actions/runs/$RUN_ID" "$run_json" "application/json"
json_ok "$run_json"

path=$(jq -r '.path // empty' "$run_json")
wf_name=$(jq -r '.name // empty' "$run_json")
event=$(jq -r '.event // empty' "$run_json")
head_branch=$(jq -r '.head_branch // empty' "$run_json")
status=$(jq -r '.status // empty' "$run_json")
conclusion=$(jq -r '.conclusion // empty' "$run_json")
repo_full=$(jq -r '.repository.full_name // empty' "$run_json")
head_sha=$(jq -r '.head_sha // empty' "$run_json")
run_attempt=$(jq -r '.run_attempt // empty' "$run_json")

[ "$repo_full" = "$REPO" ] || die "run $RUN_ID belongs to repository '$repo_full', not '$REPO'"
[ "$path" = "$WORKFLOW_PATH" ] || die "run $RUN_ID is not $WORKFLOW_PATH (path=$path)"
[ "$wf_name" = "$WORKFLOW_NAME" ] || die "workflow identity mismatch: name='$wf_name', expected '$WORKFLOW_NAME'"
[ "$event" = "$EXPECTED_EVENT" ] || die "run $RUN_ID event is '$event', expected '$EXPECTED_EVENT' (production dispatch)"
[ "$head_branch" = "$EXPECTED_BRANCH" ] || die "run $RUN_ID source branch is '$head_branch', expected '$EXPECTED_BRANCH'"
[ "$status" = "completed" ] || die "run $RUN_ID is not completed (status=$status)"
[ "$conclusion" = "success" ] || die "run $RUN_ID conclusion is '$conclusion' — refusing to copy out"
[[ "$head_sha" =~ ^[0-9a-f]{40}$ ]] || die "run $RUN_ID head_sha missing or malformed ('$head_sha')"

# Source SHA must be EXACTLY the approved main tip (fetched live; an
# optional strict pin via GY_EXPECTED_COMMIT must equal both).
main_json="$STAGING/main.json.http"
http "$API_BASE/repos/$REPO/branches/$EXPECTED_BRANCH" "$main_json" "application/json"
json_ok "$main_json"
main_tip=$(jq -r '.commit.sha // empty' "$main_json")
[[ "$main_tip" =~ ^[0-9a-f]{40}$ ]] || die "could not resolve $EXPECTED_BRANCH tip (malformed response)"
if [ -n "$EXPECTED_COMMIT" ]; then
  [ "$EXPECTED_COMMIT" = "$main_tip" ] || die "GY_EXPECTED_COMMIT $EXPECTED_COMMIT does not equal current $EXPECTED_BRANCH tip $main_tip"
fi
[ "$head_sha" = "$main_tip" ] || die "run $RUN_ID head_sha $head_sha is not the approved $EXPECTED_BRANCH tip ($main_tip) — refusing"

jq --arg tip "$main_tip" '{id, run_attempt, head_sha, head_branch, event, path, name,
   repository: .repository.full_name, conclusion, status, created_at, updated_at, workflow_id,
   copyout_verification: {main_tip_sha: $tip, source_sha_equals_main_tip: true,
   workflow_path_verified: true, workflow_name_verified: true, event_verified: true,
   branch_verified: true, conclusion_verified: true}}' \
   "$run_json" > "$STAGING/workflow-metadata.json"

# ── 2. Artifact listing: exactly the three producer artifacts of THIS run ──
arts="$STAGING/artifacts.json.http"
http "$API_BASE/repos/$REPO/actions/runs/$RUN_ID/artifacts" "$arts" "application/json"
json_ok "$arts"
total=$(jq '.total_count' "$arts")
[ "$total" = "3" ] || die "run $RUN_ID has $total artifacts, expected exactly 3 — refusing"
for name in claims-artifact.json claims-artifact-provenance sink-ledger.json; do
  row=$(jq -r --arg n "$name" '.artifacts[] | select(.name==$n) | "\(.id) \(.expired) \(.workflow_run.id)"' "$arts" | head -1)
  [ -n "$row" ] || die "artifact '$name' missing on run $RUN_ID"
  id=$(printf '%s' "$row" | awk '{print $1}')
  expired=$(printf '%s' "$row" | awk '{print $2}')
  art_run=$(printf '%s' "$row" | awk '{print $3}')
  [ "$expired" = "false" ] || die "artifact '$name' (id $id) expired"
  [ "$art_run" = "$RUN_ID" ] || die "artifact '$name' is bound to run '$art_run', not the validated run '$RUN_ID'"
done

# ── 3. Download + validate + extract each archive (no overwrite modes) ──
mkdir "$STAGING/artifacts"
for name in claims-artifact.json claims-artifact-provenance sink-ledger.json; do
  id=$(jq -r --arg n "$name" '.artifacts[] | select(.name==$n) | .id' "$arts" | head -1)
  zipf="$STAGING/$name.zip"
  http_download_zip "$API_BASE/repos/$REPO/actions/artifacts/$id/zip" "$zipf"
  zip_ok "$zipf"
  archive_safe "$zipf" "$(expected_inner "$name")" \
    || die "artifact '$name' archive rejected before extraction (unsafe entry, special file, symlink, control character, duplicate, size cap, or non-canonical contents — see reasons above)"
  mkdir "$STAGING/artifacts/$name"
  # stdin from /dev/null: if unzip ever needs a prompt (e.g. duplicate
  # entries), it aborts instead of overwriting — fail closed by construction.
  unzip -q "$zipf" -d "$STAGING/artifacts/$name" < /dev/null \
    || die "extraction of '$name' failed — staging discarded, no partial evidence is kept"
  rm -f "$zipf"
  # Canonical bundle layout: the extracted files keep their exact bytes and
  # their archive-given canonical names and are placed at the top level of
  # the collection (01-producer-run/ compatible). Nothing is renamed,
  # reformatted or substituted.
  for rel in $(expected_inner "$name" | tr ',' ' '); do
    mv "$STAGING/artifacts/$name/$rel" "$STAGING/$rel"
  done
  rm -rf "$STAGING/artifacts/$name"
done
rmdir "$STAGING/artifacts" 2>/dev/null || true

# ── 4. Digest + byte length for every collected producer file (RC-3.4) ──
# Explicit canonical file list: nothing outside this set can silently enter
# the digest inventory.
: > "$STAGING/artifact-digests.txt"
for rel in "${CANONICAL_FILES[@]}"; do
  f="$STAGING/$rel"
  [ -f "$f" ] || die "expected producer file missing from collection: $rel"
  sha=$(sha256sum "$f" | awk '{print $1}')
  len=$(wc -c < "$f" | tr -d '[:space:]')
  printf '%s  %s  %s\n' "$sha" "$len" "$rel" >> "$STAGING/artifact-digests.txt"
done
# Defense in depth after ALL staging writes in step 4: no non-regular,
# non-directory entry (e.g. a symlink that slipped through) may exist anywhere
# in the collection.
if [ -n "$(find "$STAGING" ! -type f ! -type d -print -quit)" ]; then
  die "non-regular entry detected in staging — refusing to collect"
fi

# ── 5. Workflow log export with redaction (RC-3.3) ──
logs_zip="$STAGING/logs.zip"
http_download_zip "$API_BASE/repos/$REPO/actions/runs/$RUN_ID/logs" "$logs_zip"
zip_ok "$logs_zip"
archive_safe "$logs_zip" || die "workflow log archive rejected before extraction (unsafe entry, special file, symlink, control character, duplicate, or size cap — see reasons above)"
mkdir "$STAGING/logs-raw"
unzip -q "$logs_zip" -d "$STAGING/logs-raw" < /dev/null \
  || die "workflow log archive for run $RUN_ID could not be extracted"
[ -n "$(find "$STAGING/logs-raw" -type f -print -quit)" ] \
  || die "workflow log archive for run $RUN_ID was empty"
rm -f "$logs_zip"
GH_TOKEN="$GH_TOKEN" python3 - "$STAGING" <<'PYEOF'
import os, re, sys, pathlib
out = pathlib.Path(sys.argv[1])
# Defense in depth. The workflow never logs the RPC URL, the CLI cannot log
# it (D1-01), and the token never appears in logs — still, every exported
# line is filtered, including the literal token value read from the
# environment (never passed via argv).
token = os.environ.get("GH_TOKEN", "")
patterns = [
    re.compile(r"https://[^\s\"'@]*:[^\s\"'@]*@"),            # credential-bearing URLs
    re.compile(r"(?i)(SNAP_RPC_URL|SNAPSHOTTER_RPC_URL|GY_REVALIDATION_RPC_URL|GH_TOKEN|GY_CLAIMS_\w*TOKEN)\s*[=:]\s*\S+"),
    re.compile(r"(?i)\b(api[_-]?key|bearer|authorization)[:= ]+.*"),
]
if token:
    patterns.append(re.compile(re.escape(token)))
def redact(line: str) -> str:
    prev = None
    while prev != line:
        prev = line
        for p in patterns:
            line = p.sub("[REDACTED]", line)
    return line
with open(out / "ci-log.txt", "w") as w:
    for f in sorted((out / "logs-raw").rglob("*")):
        if f.is_file():
            w.write(f"### {f.name} ###\n")
            for raw in f.read_text(errors="replace").splitlines():
                w.write(redact(raw) + "\n")
PYEOF
rm -rf "$STAGING/logs-raw"

# ── 6. Completion marker LAST, then ATOMIC no-replace promotion ──
{
  echo "collection-complete"
  echo "utc: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "run_id: $RUN_ID (attempt $run_attempt)"
  echo "head_sha: $head_sha (equals main tip $main_tip)"
  echo "workflow: $WORKFLOW_PATH ($WORKFLOW_NAME), event $EXPECTED_EVENT"
  echo "digests: see artifact-digests.txt (sha256  bytes  path)"
  echo "A directory without this marker is NOT a completed evidence collection."
} > "$STAGING/COLLECTION-COMPLETE.txt"

# Defense in depth (repeat after ALL extractions incl. the workflow-log
# archive): no non-regular, non-directory entry may exist anywhere in the
# collection before promotion.
if [ -n "$(find "$STAGING" ! -type f ! -type d -print -quit)" ]; then
  die "non-regular entry detected in staging before promotion — refusing"
fi

# Test-only conflict-action seam (Finding-B regression tests). Narrow,
# ENUMERATED actions only — this is not a shell hook and accepts no shell
# text. The helper runs under `env -i` with a minimal allowlist environment
# (PATH only): it does NOT inherit the parent environment and can never
# receive GH_TOKEN, the token-bearing curl config path, or any other
# credential. Arguments carry only the staging path, the destination name
# and the action name — never secrets. The helper itself fails closed if
# credential-like material ever appears in its environment. A failing or
# rejected action aborts promotion; staging cleanup still runs via the
# EXIT trap. The no-replace rename below runs after it, UNCHANGED, so the
# seam cannot weaken production promotion. Reachable only in test mode:
# the endpoint gate above already refused any test-only control in
# production mode.
if [ -n "${GY_TEST_CONFLICT_ACT:-}" ]; then
  # The raw action value is never echoed: like GY_TEST_MODE, it is untrusted
  # input and only safe renderings may reach the terminal (see the
  # control-character discipline used by the archive validator).
  echo "NOTICE: test-only conflict action is active at the pre-promotion boundary" >&2
  env -i PATH="$PATH" python3 - "$STAGING" "$OUT" "$GY_TEST_CONFLICT_ACT" <<'PYEOF' \
    || die "test-only conflict action failed or was rejected — refusing to promote (fail-closed)"
import os, sys
staging, out, act = sys.argv[1], sys.argv[2], sys.argv[3]
# Credential-isolation invariant: the helper must never see a token in its
# allowlist environment. Fail closed if one ever materializes.
suspects = [k for k in os.environ
            if k == "GH_TOKEN" or "TOKEN" in k.upper() or "SECRET" in k.upper()
            or "PASSWORD" in k.upper() or "CREDENTIAL" in k.upper()]
if suspects:
    print(f"helper environment contains credential-like variable(s): {suspects} — refusing", file=sys.stderr)
    sys.exit(3)
SENTINEL = "SENTINEL-XYZ"
if act == "mkdir_dest":
    os.mkdir(out)                                   # empty colliding directory
elif act == "mkdir_dest_sentinel":
    os.mkdir(out)                                   # colliding dir + sentinel file
    with open(os.path.join(out, "sentinel.txt"), "w") as w:
        w.write(SENTINEL)
elif act == "file_dest":
    with open(out, "w") as w:                       # colliding regular file
        w.write("filebytes")
elif act == "symlink_dest":
    os.symlink("/nonexistent-target", out)          # colliding symlink
else:
    print(f"unknown test-only conflict action: {act!r} — refusing (fail-closed)", file=sys.stderr)
    sys.exit(2)
PYEOF
fi

# Atomic NO-REPLACE promotion (Linux renameat2 RENAME_NOREPLACE). An ordinary
# 'mv -T' can still replace an existing EMPTY directory (TOCTOU race), so it
# is not used: if the destination exists at the moment of promotion — empty,
# nonempty, regular file, directory or symlink — the rename fails and the
# collection is discarded. If the primitive is unavailable (non-Linux,
# unknown architecture, or libc without renameat2 and no known syscall
# number), promotion FAILS CLOSED rather than falling back to a
# replace-capable operation. Staging cleanup runs via the EXIT trap.
python3 - "$STAGING" "$OUT" <<'PYEOF' || die "destination '$OUT' promotion failed (atomic no-replace) — existing destination untouched; staging discarded"
import ctypes, os, platform, sys
src, dst = os.fsencode(sys.argv[1]), os.fsencode(sys.argv[2])
if platform.system() != "Linux":
    print("atomic no-replace promotion requires Linux; refusing (fail-closed)", file=sys.stderr)
    sys.exit(2)
libc = ctypes.CDLL(None, use_errno=True)
AT_FDCWD, RENAME_NOREPLACE = -100, 1
rc = -1
if hasattr(libc, "renameat2"):
    fn = libc.renameat2
    fn.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_int, ctypes.c_char_p, ctypes.c_uint]
    fn.restype = ctypes.c_int
    rc = fn(AT_FDCWD, src, AT_FDCWD, dst, RENAME_NOREPLACE)
else:
    # glibc < 2.28: direct syscall. Only well-known renameat2 numbers are
    # used; anything else fails closed.
    nr = {"x86_64": 316, "aarch64": 276}.get(platform.machine())
    if nr is None:
        print("renameat2 unavailable on this architecture; refusing (fail-closed)", file=sys.stderr)
        sys.exit(2)
    libc.syscall.restype = ctypes.c_long
    rc = libc.syscall(ctypes.c_long(nr), ctypes.c_long(AT_FDCWD), ctypes.c_char_p(src),
                      ctypes.c_long(AT_FDCWD), ctypes.c_char_p(dst), ctypes.c_long(RENAME_NOREPLACE))
if rc != 0:
    err = ctypes.get_errno()
    reason = os.strerror(err) if err else "unknown"
    print(f"renameat2 RENAME_NOREPLACE failed: errno {err} ({reason})", file=sys.stderr)
    sys.exit(1)
PYEOF
[ -f "$OUT/COLLECTION-COMPLETE.txt" ] || die "completion marker missing after promotion — treat collection as failed"

echo "Copy-out complete: $OUT"
echo "  canonical 01-producer-run contents: ${CANONICAL_FILES[*]}, workflow-metadata.json, ci-log.txt (redacted), artifact-digests.txt, COLLECTION-COMPLETE.txt"
echo "  tooling records (not template files; see docs/ops/d5-run-preparation/copyout-bundle-mapping.md):"
echo "    run.json.http, main.json.http, artifacts.json.http (raw validated API responses, kept as validation provenance)"
echo "    curl.err (curl stderr of the last HTTP request; may be empty), artifact-digests.txt, COLLECTION-COMPLETE.txt"
echo "NEXT (RC-3.4): verify claims-artifact.json sha256 == provenance artifact_sha256,"
echo "byte lengths, and sink-ledger digest == provenance sink_ledger_input_sha256."
