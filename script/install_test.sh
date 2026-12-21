#!/usr/bin/env bash
set -euo pipefail

dir=$(cd "$(dirname "$0")" && pwd)
tmp_test=$(mktemp -d "${TMPDIR:-/tmp}/installer-test.XXXXXX")
trap 'rm -rf "$tmp_test"' EXIT
mkdir -p "$tmp_test/mock" "$tmp_test/home" "$tmp_test/prefix/bin"

cat >"$tmp_test/mock/uname" <<'EOF'
#!/usr/bin/env bash
case "$1" in
  -s) echo Linux ;;
  -m) echo x86_64 ;;
esac
EOF
cat >"$tmp_test/mock/curl" <<'EOF'
#!/usr/bin/env bash
out="" url=""
while [ $# -gt 0 ]; do
  case "$1" in
    -o) out=$2; shift ;;
    https://*) url=$1 ;;
  esac
  shift
done
case "$url" in
  */SHA256SUMS)
    [ "$TEST_CASE" != download_failure ] || exit 1
    cp "$TEST_DIR/checksums" "$out"
    ;;
  */guess-game-sonar-linux) cp "$TEST_DIR/asset" "$out" ;;
  *) exit 1 ;;
esac
EOF
chmod +x "$tmp_test/mock/uname" "$tmp_test/mock/curl"
cat >"$tmp_test/asset" <<'EOF'
#!/usr/bin/env bash
touch "$TEST_DIR/executed"
EOF
if command -v sha256sum >/dev/null 2>&1; then
  digest=$(sha256sum "$tmp_test/asset")
else
  digest=$(shasum -a 256 "$tmp_test/asset")
fi
printf '%s  guess-game-sonar-linux\n' "${digest%% *}" >"$tmp_test/checksums"

run_installer() {
  TEST_CASE=$1 TEST_DIR="$tmp_test" HOME="$tmp_test/home" PATH="$tmp_test/mock:$PATH" \
    bash "$dir/install.sh" --prefix "$tmp_test/prefix" >"$tmp_test/output" 2>&1
}

printf 'existing installation\n' >"$tmp_test/prefix/bin/guess-game-sonar"
if run_installer download_failure; then
  echo 'checksum download failure unexpectedly succeeded' >&2; exit 1
fi
grep -q 'failed to download SHA256SUMS' "$tmp_test/output"
[ ! -e "$tmp_test/executed" ]
grep -q 'existing installation' "$tmp_test/prefix/bin/guess-game-sonar"

printf 'invalid  guess-game-sonar-linux\n' >"$tmp_test/checksums"
if run_installer mismatch; then
  echo 'checksum mismatch unexpectedly succeeded' >&2; exit 1
fi
grep -q 'checksum mismatch' "$tmp_test/output"
[ ! -e "$tmp_test/executed" ]
grep -q 'existing installation' "$tmp_test/prefix/bin/guess-game-sonar"

printf '%s  guess-game-sonar-linux\n' "${digest%% *}" >"$tmp_test/checksums"
run_installer success
grep -q 'НЕБОЩИТ installer' "$tmp_test/output"
grep -q 'НЕБОЩИТ is installed!' "$tmp_test/output"
[ -e "$tmp_test/executed" ]
cmp "$tmp_test/asset" "$tmp_test/prefix/bin/guess-game-sonar"
echo 'installer checksum tests passed'
