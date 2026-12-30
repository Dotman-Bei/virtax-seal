#!/usr/bin/env bash
# Bootstraps the Virtax SecretStore for virtax-seal using environment variables only.
# Required env vars: VIRTAX_API, VIRTAX_API_KEY, SEAL_CA_SEED, SEAL_ADMIN_TOKEN,
#                    UPSTREAM_PROD_API_KEY, UPSTREAM_SANDBOX_API_KEY
set -euo pipefail

STORE_NAME="${SEAL_SECRET_STORE_NAME:-virtax-seal}"

for var in SEAL_CA_SEED SEAL_ADMIN_TOKEN UPSTREAM_PROD_API_KEY UPSTREAM_SANDBOX_API_KEY; do
  if [ -z "${!var:-}" ]; then
    echo "ERROR: required environment variable $var is unset" >&2
    exit 1
  fi
done

STORE_ID="$(vx secret store create --name "$STORE_NAME" --json | node -e 'const d=JSON.parse(require("fs").readFileSync(0,"utf8")); console.log(d.id);')"
echo "Created SecretStore: $STORE_ID ($STORE_NAME)"

printf '%s' "$SEAL_CA_SEED" | vx secret set "$STORE_ID/ca-seed" >/dev/null
printf '%s' "$SEAL_ADMIN_TOKEN" | vx secret set "$STORE_ID/admin-token" >/dev/null
printf '%s' "$UPSTREAM_PROD_API_KEY" | vx secret set "$STORE_ID/upstream-prod-api-key" >/dev/null
printf '%s' "$UPSTREAM_SANDBOX_API_KEY" | vx secret set "$STORE_ID/upstream-sandbox-api-key" >/dev/null

echo "Secrets populated in $STORE_ID (ca-seed, admin-token, upstream-prod-api-key, upstream-sandbox-api-key)."
echo "Substitute $STORE_ID into deploy/cluster.seal.toml.example before running 'virtax-install up cluster.toml'."
