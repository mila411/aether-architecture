#!/usr/bin/env bash
# Disposable localhost credentials. Generate only into a new directory.
set -euo pipefail
umask 077
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
dest="${1:-$root/certs}"
mkdir -m 700 "$dest" || { echo "Choose a new directory. Existing keys are never replaced." >&2; exit 1; }
cd "$dest"

openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -days 30 \
  -keyout ca.key -out ca.pem -subj "/CN=aether-local-ca" \
  -addext "basicConstraints=critical,CA:TRUE" -addext "keyUsage=critical,keyCertSign,cRLSign"

issue() {
  local name="$1" purpose="$2"
  openssl req -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes \
    -keyout "$name.key" -out "$name.csr" -subj "/CN=$name"
  {
    echo "basicConstraints=critical,CA:FALSE"
    echo "keyUsage=critical,digitalSignature"
    echo "extendedKeyUsage=$purpose"
    if [[ "$purpose" == "serverAuth" ]]; then
      echo "subjectAltName=DNS:localhost,IP:127.0.0.1"
    fi
  } > "$name.ext"
  openssl x509 -req -in "$name.csr" -CA ca.pem -CAkey ca.key -CAcreateserial \
    -out "$name.pem" -days 30 -extfile "$name.ext"
}

issue server serverAuth
issue client clientAuth
openssl rand -out wave.key 32
for source in service-alpha service-beta tls-sender; do
  openssl genpkey -algorithm ED25519 -outform DER -out "$source.der"
  # The final 32 bytes of an Ed25519 SubjectPublicKeyInfo are the raw key.
  openssl pkey -inform DER -in "$source.der" -pubout -outform DER | tail -c 32 > "$source.pub"
done
echo "Created 30-day development certificates and a binary wave key in $dest"
