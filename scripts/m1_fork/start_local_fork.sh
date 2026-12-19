#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# GY-M1-SPEC-001 §1.1 & §1.2 — Local Mainnet-fork validator launcher with
# persistent continuity logging.
#
# Enforces:
#   - Manifest + SHA-256 + ELF + D-01 validation before start (fail-closed)
#   - Loopback-only binding (127.0.0.1)
#   - ZERO clock acceleration, timestamp manipulation, or epoch skipping (§1.2)
#   - Persistent validator start/ready/stop continuity log in JSONL format
#
# Usage:
#   scripts/m1_fork/start_local_fork.sh [--manifest <path>] [--ledger <dir>] [--state-dir <dir>] [--rpc-port <port>] [--reset] [--dry-run]

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
MANIFEST_PATH="${SCRIPT_DIR}/fixtures/manifest.json"
STATE_DIR="${SCRIPT_DIR}/state"
LEDGER_DIR=""
RPC_PORT="8899"
EXTRA_ARGS=()
DRY_RUN="false"

require_arg() {
  if [[ "$2" -lt 2 ]]; then
    echo "error: option $1 requires a value" >&2
    exit 2
  fi
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --manifest)
      require_arg "$1" "$#"
      MANIFEST_PATH="$2"
      shift 2
      ;;
    --ledger)
      require_arg "$1" "$#"
      LEDGER_DIR="$2"
      shift 2
      ;;
    --state-dir)
      require_arg "$1" "$#"
      STATE_DIR="$2"
      shift 2
      ;;
    --rpc-port)
      require_arg "$1" "$#"
      RPC_PORT="$2"
      shift 2
      ;;
    --reset)
      EXTRA_ARGS+=("--reset")
      shift
      ;;
    --dry-run)
      DRY_RUN="true"
      shift
      ;;
    -h|--help)
      echo "Usage: $0 [--manifest <path>] [--ledger <dir>] [--state-dir <dir>] [--rpc-port <port>] [--reset] [--dry-run]"
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      exit 2
      ;;
  esac
done

if [[ -z "${LEDGER_DIR}" ]]; then
  LEDGER_DIR="${STATE_DIR}/ledger"
fi

mkdir -p "${STATE_DIR}"
CONTINUITY_LOG="${STATE_DIR}/validator-continuity.jsonl"

# 1. Fail-closed manifest validation (programs, ELFs, SHA-256, D-01 pool check)
VALIDATION_JSON="$(node "${SCRIPT_DIR}/fixture_manifest.mjs" --validate "${MANIFEST_PATH}")"

# 2. Build safe solana-test-validator args (loopback-only, boot-only forkSlot anchor on --reset, zero clock-acceleration flags)
ARGS_JSON="$(node "${SCRIPT_DIR}/fixture_manifest.mjs" --validator-args "${MANIFEST_PATH}" "${LEDGER_DIR}" "${RPC_PORT}" "${EXTRA_ARGS[@]}")"

mapfile -t VALIDATOR_ARGS < <(node -e '
  const arr = JSON.parse(process.argv[1]);
  for (const item of arr) process.stdout.write(item + "\n");
' "${ARGS_JSON}")

append_continuity_event() {
  local event_name="$1"
  local genesis_hash="${2:-null}"
  local slot="${3:-null}"
  local epoch="${4:-null}"
  node -e '
    const fs = require("node:fs");
    const rec = {
      environment: "local-mainnet-fork",
      liveMainnetMutation: false,
      event: process.argv[1],
      timestampIso: new Date().toISOString(),
      rpcPort: Number(process.argv[2]),
      ledgerDir: process.argv[3],
      manifestPath: process.argv[4],
      genesisHash: process.argv[5] === "null" ? null : process.argv[5],
      slot: process.argv[6] === "null" ? null : Number(process.argv[6]),
      epoch: process.argv[7] === "null" ? null : Number(process.argv[7]),
    };
    fs.appendFileSync(process.argv[8], JSON.stringify(rec) + "\n", "utf8");
  ' "${event_name}" "${RPC_PORT}" "${LEDGER_DIR}" "${MANIFEST_PATH}" "${genesis_hash}" "${slot}" "${epoch}" "${CONTINUITY_LOG}"
}

if [[ "${DRY_RUN}" == "true" ]]; then
  append_continuity_event "dry_run_validated"
  echo "${VALIDATION_JSON}"
  echo "Command: solana-test-validator ${VALIDATOR_ARGS[*]}"
  exit 0
fi

if ! command -v solana-test-validator >/dev/null 2>&1; then
  echo "error: solana-test-validator not found on PATH" >&2
  exit 1
fi

append_continuity_event "start"

cleanup() {
  local exit_code=$?
  local stop_slot="null"
  local stop_epoch="null"
  local stop_genesis="null"
  if command -v curl >/dev/null 2>&1; then
    local epoch_json
    epoch_json="$(curl -sS -X POST "http://127.0.0.1:${RPC_PORT}" -H 'Content-Type: application/json' -d '{"jsonrpc":"2.0","id":1,"method":"getEpochInfo"}' 2>/dev/null || true)"
    if [[ -n "${epoch_json}" ]]; then
      stop_slot="$(node -e 'try { const j = JSON.parse(process.argv[1]); console.log(j.result?.absoluteSlot ?? "null"); } catch { console.log("null"); }' "${epoch_json}")"
      stop_epoch="$(node -e 'try { const j = JSON.parse(process.argv[1]); console.log(j.result?.epoch ?? "null"); } catch { console.log("null"); }' "${epoch_json}")"
    fi
    local gen_json
    gen_json="$(curl -sS -X POST "http://127.0.0.1:${RPC_PORT}" -H 'Content-Type: application/json' -d '{"jsonrpc":"2.0","id":2,"method":"getGenesisHash"}' 2>/dev/null || true)"
    if [[ -n "${gen_json}" ]]; then
      stop_genesis="$(node -e 'try { const j = JSON.parse(process.argv[1]); console.log(j.result ?? "null"); } catch { console.log("null"); }' "${gen_json}")"
    fi
  fi
  if [[ -n "${VALIDATOR_PID:-}" ]] && kill -0 "${VALIDATOR_PID}" 2>/dev/null; then
    kill -TERM "${VALIDATOR_PID}" 2>/dev/null || true
    wait "${VALIDATOR_PID}" 2>/dev/null || true
  fi
  append_continuity_event "stop" "${stop_genesis}" "${stop_slot}" "${stop_epoch}"
  exit "${exit_code}"
}
trap cleanup EXIT INT TERM

solana-test-validator "${VALIDATOR_ARGS[@]}" &
VALIDATOR_PID=$!

# Poll loopback RPC until ready, then record genesis/slot/epoch in continuity log
READY="false"
for _ in $(seq 1 60); do
  if ! kill -0 "${VALIDATOR_PID}" 2>/dev/null; then
    echo "error: solana-test-validator exited before becoming ready" >&2
    wait "${VALIDATOR_PID}"
  fi
  if command -v curl >/dev/null 2>&1; then
    GEN_JSON="$(curl -sS -X POST "http://127.0.0.1:${RPC_PORT}" -H 'Content-Type: application/json' -d '{"jsonrpc":"2.0","id":1,"method":"getGenesisHash"}' 2>/dev/null || true)"
    GEN_HASH="$(node -e 'try { const j = JSON.parse(process.argv[1]); console.log(typeof j.result === "string" ? j.result : ""); } catch { console.log(""); }' "${GEN_JSON}")"
    if [[ -n "${GEN_HASH}" ]]; then
      EPOCH_JSON="$(curl -sS -X POST "http://127.0.0.1:${RPC_PORT}" -H 'Content-Type: application/json' -d '{"jsonrpc":"2.0","id":2,"method":"getEpochInfo"}' 2>/dev/null || true)"
      READY_SLOT="$(node -e 'try { const j = JSON.parse(process.argv[1]); console.log(j.result?.absoluteSlot ?? "null"); } catch { console.log("null"); }' "${EPOCH_JSON}")"
      READY_EPOCH="$(node -e 'try { const j = JSON.parse(process.argv[1]); console.log(j.result?.epoch ?? "null"); } catch { console.log("null"); }' "${EPOCH_JSON}")"
      append_continuity_event "ready" "${GEN_HASH}" "${READY_SLOT}" "${READY_EPOCH}"
      READY="true"
      break
    fi
  fi
  sleep 1
done

if [[ "${READY}" != "true" ]]; then
  echo "error: solana-test-validator did not become ready on 127.0.0.1:${RPC_PORT} within 60s" >&2
  exit 1
fi

wait "${VALIDATOR_PID}"
