#!/usr/bin/env bash
# Install guess-game-sonar from the latest GitHub release.
#
#   /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/NicomDecision/guess-game-sonar/HEAD/script/install.sh)"
#
# Options:
#   --prefix DIR   install to DIR/bin (default: $PREFIX, else ~/.local)
#   --uninstall    remove the installed binary/app and desktop files
#   -h, --help     show this help
set -euo pipefail

repo="NicomDecision/guess-game-sonar"
bin="guess-game-sonar"
app_name="Sonar - Guess the Number"
app_id="com.nicomua.guessgamesonar"
prefix="${PREFIX:-$HOME/.local}"
prefix_explicit=0
[ -n "${PREFIX:-}" ] && prefix_explicit=1
uninstall=0

if [ -t 1 ] && [ "${TERM:-}" != "dumb" ]; then
  c_reset=$'\033[0m'
  c_bold=$'\033[1m'
  c_dim=$'\033[2m'
  c_cyan=$'\033[36m'
  c_green=$'\033[32m'
  c_yellow=$'\033[33m'
  show_progress=1
else
  c_reset="" c_bold="" c_dim="" c_cyan="" c_green="" c_yellow=""
  show_progress=0
fi

say() { printf '%s\n' "$*"; }
ok() { say "✅ ${c_green}$*${c_reset}"; }
fail() {
  printf '\n❌ %s\n' "$*" >&2
  exit 1
}

human_size() {
  local b=${1:-0}
  if [ "$b" -lt 1024 ]; then
    printf '%s B' "$b"
  elif [ "$b" -lt 1048576 ]; then
    printf '%s KB' "$((b / 1024))"
  else
    printf '%s.%s MB' "$((b / 1048576))" "$(((b % 1048576) * 10 / 1048576))"
  fi
}

repeat() {
  local n=$1 s=$2 out=""
  while [ "$n" -gt 0 ]; do
    out+="$s"
    n=$((n - 1))
  done
  printf '%s' "$out"
}

progress_render() {
  local cur=$1 total=$2 width=28 pct=0 filled=0
  if [ "$total" -gt 0 ]; then
    pct=$((cur * 100 / total))
    [ "$pct" -gt 100 ] && pct=100
    filled=$((pct * width / 100))
    [ "$filled" -lt 0 ] && filled=0
    [ "$filled" -gt "$width" ] && filled=$width
    printf '\r  ⬇️  [%s%s] %3d%%  %s / %s\033[K' \
      "$(repeat "$filled" '█')" "$(repeat "$((width - filled))" '░')" \
      "$pct" "$(human_size "$cur")" "$(human_size "$total")"
  else
    printf '\r  ⬇️  %s downloaded\033[K' "$(human_size "$cur")"
  fi
}

usage() {
  cat <<'EOF'
Install guess-game-sonar from the latest GitHub release.

  install.sh [--prefix DIR] [--uninstall]

Options:
  --prefix DIR   install to DIR/bin (default: $PREFIX, else ~/.local)
  --uninstall    remove the installed binary/app and desktop files
  -h, --help     show this help

Docs: https://github.com/NicomDecision/guess-game-sonar/blob/main/docs/README.md
EOF
}

while [ $# -gt 0 ]; do
  case "$1" in
    --prefix)
      prefix="${2:?--prefix needs a value}"
      prefix_explicit=1
      shift
      ;;
    --uninstall) uninstall=1 ;;
    -h | --help)
      usage
      exit 0
      ;;
    *) fail "unknown option $1" ;;
  esac
  shift
done

prefix="${prefix%/}"
bin_dir="$prefix/bin"
dest="$bin_dir/$bin"

platform="$(uname -s)"
arch="$(uname -m)"

case "$platform:$arch" in
  Linux:x86_64 | Linux:amd64)
    asset="$bin-linux"
    desktop_asset="$app_id.desktop"
    icon_asset="$app_id.png"
    ;;
  Linux:aarch64 | Linux:arm64)
    asset="$bin-linux-arm64"
    desktop_asset="$app_id.desktop"
    icon_asset="$app_id.png"
    ;;
  Darwin:arm64)
    asset="$bin-macos.zip"
    ;;
  Darwin:x86_64)
    fail "macOS releases are Apple Silicon only; there is no Intel build"
    ;;
  *)
    fail "unsupported platform: $platform $arch"
    ;;
esac

if [ "$platform" = Darwin ]; then
  app_dir="$HOME/Applications"
  app_bundle="$app_dir/$app_name.app"
  app_exe="$app_bundle/Contents/MacOS/$bin"
else
  share_dir="$prefix/share"
  desktop_dir="$share_dir/applications"
  desktop_file="$desktop_dir/$app_id.desktop"
  icon_dir="$share_dir/icons/hicolor/512x512/apps"
  icon_file="$icon_dir/$app_id.png"
fi

if [ -n "${XDG_DATA_HOME:-}" ]; then
  data_dir="$XDG_DATA_HOME/guess-game-sonar"
else
  data_dir="$HOME/.guess-game-sonar"
fi

refresh_desktop_caches() {
  if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$desktop_dir" >/dev/null 2>&1 || true
  fi
  if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$share_dir/icons/hicolor" >/dev/null 2>&1 || true
  fi
}

if [ "$uninstall" = 1 ]; then
  removed=0
  if [ "$platform" = Darwin ]; then
    if [ -d "$app_bundle" ]; then
      rm -rf "$app_bundle" || fail "cannot remove $app_bundle"
      ok "Removed $app_bundle 👋"
      removed=1
    fi
  fi
  if [ -L "$dest" ] || [ -e "$dest" ]; then
    rm -f "$dest" || fail "cannot remove $dest; rerun with sudo"
    ok "Removed $dest 👋"
    removed=1
  fi
  if [ "$platform" = Linux ]; then
    if [ -e "$desktop_file" ] || [ -e "$icon_file" ]; then
      rm -f "$desktop_file" "$icon_file" || fail "cannot remove desktop files"
      refresh_desktop_caches
      ok "Removed desktop entry and icon 👋"
      removed=1
    fi
  fi
  if [ "$removed" = 1 ]; then
    say ""
    say "ℹ️  Kept: ${c_dim}$data_dir${c_reset} (settings and stats)"
    say "   and the ${c_dim}# Added by the guess-game-sonar installer${c_reset} block in your shell profile."
    say "   Delete either one by hand if you want them gone."
  else
    say "ℹ️  Nothing to remove: ${c_dim}$dest${c_reset} is not installed."
  fi
  exit 0
fi

# Tag that `/releases/latest/download` will serve. Best effort: no curl or a
# blocked lookup just hides the line.
latest_version() {
  local tag=""
  if command -v curl >/dev/null 2>&1; then
    tag=$(curl -fsSI --proto '=https' --tlsv1.2 "https://github.com/$repo/releases/latest" 2>/dev/null |
      tr -d '\r' | sed -n 's|^[Ll]ocation: .*/releases/tag/||p' | tail -n 1) || tag=""
  fi
  printf '%s' "$tag"
}

url="https://github.com/$repo/releases/latest/download/$asset"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/guess-game-sonar.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

version="$(latest_version)"

say ""
say "🚀 ${c_bold}guess-game-sonar${c_reset} installer"
say "   🖥️  ${platform} ${arch}"
if [ -n "$version" ]; then
  say "   🔖 Installing ${c_bold}$version${c_reset}"
fi
say "   📦 ${c_dim}$url${c_reset}"
say ""

total=0
if [ "$show_progress" = 1 ] && command -v curl >/dev/null; then
  total=$(curl -fsSIL --proto '=https' --tlsv1.2 "$url" 2>/dev/null |
    tr -d '\r' | awk 'tolower($1) == "content-length:" { v = $2 } END { print v + 0 }' || true)
  [ "${total:-0}" -gt 0 ] 2>/dev/null || total=0
fi

download() {
  local url=$1 out=$2 pid cur
  : >"$out"
  if command -v curl >/dev/null; then
    curl -fsSL --proto '=https' --tlsv1.2 -o "$out" "$url" 2>/dev/null &
  elif command -v wget >/dev/null; then
    wget -qO "$out" "$url" 2>/dev/null &
  else
    fail "curl or wget is required to download"
  fi
  pid=$!

  if [ "$show_progress" = 1 ]; then
    while kill -0 "$pid" 2>/dev/null; do
      cur=$(( $(wc -c <"$out" 2>/dev/null || printf 0) ))
      progress_render "$cur" "$total"
      sleep 0.1
    done
  fi

  if ! wait "$pid"; then
    [ "$show_progress" = 1 ] && printf '\r\033[K'
    fail "download failed: $url"
  fi

  cur=$(( $(wc -c <"$out" 2>/dev/null || printf 0) ))
  if [ "$show_progress" = 1 ]; then
    [ "$total" -gt 0 ] || total=$cur
    progress_render "$cur" "$total"
    printf '\n'
  fi
  downloaded_size=$cur
}

download_quiet() {
  local url=$1 out=$2
  if command -v curl >/dev/null; then
    curl -fsSL --proto '=https' --tlsv1.2 -o "$out" "$url" 2>/dev/null || return 1
  elif command -v wget >/dev/null; then
    wget -qO "$out" "$url" 2>/dev/null || return 1
  else
    fail "curl or wget is required to download"
  fi
}

downloaded_size=0

# Assets are listed in SHA256SUMS so a tampered download is rejected before it
# runs; a release older than the list installs unverified and says so.
checksums="$tmp/SHA256SUMS"
checksums_loaded=""
load_checksums() {
  if [ -z "$checksums_loaded" ]; then
    if download_quiet "https://github.com/$repo/releases/latest/download/SHA256SUMS" "$checksums"; then
      checksums_loaded=yes
    else
      checksums_loaded=no
    fi
  fi
  [ "$checksums_loaded" = yes ]
}

file_sha256() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | cut -d' ' -f1
  else
    return 1
  fi
}

verify_checksum() {
  local file=$1 name=$2 expected actual
  if ! load_checksums; then
    say "⚠️  This release has no SHA256SUMS; $name could not be verified."
    return 0
  fi
  expected=$(awk -v name="$name" '$2 == name || $2 == "*" name { print $1 }' "$checksums")
  [ -n "$expected" ] || fail "SHA256SUMS has no entry for $name"
  actual=$(file_sha256 "$file") || fail "no sha256sum or shasum found to verify $name"
  [ "$actual" = "$expected" ] || fail "checksum mismatch for $name; refusing to install"
}

download "$url" "$tmp/$asset"
ok "Downloaded $(human_size "$downloaded_size")"
verify_checksum "$tmp/$asset" "$asset"

if [ "$platform" = Darwin ]; then
  say "🔍 Verifying the app…"
  mkdir -p "$tmp/extract"
  ditto -x -k "$tmp/$asset" "$tmp/extract" || fail "cannot extract $asset"
  app_src="$tmp/extract/$app_name.app"
  [ -d "$app_src" ] || fail "downloaded archive does not contain $app_name.app"
  chmod +x "$app_src/Contents/MacOS/$bin"
  if ! "$app_src/Contents/MacOS/$bin" --help >/dev/null 2>&1; then
    fail "downloaded app failed to run; see https://github.com/$repo#requirements"
  fi
  ok "App verified"

  mkdir -p "$app_dir" || fail "cannot create $app_dir"
  rm -rf "$app_bundle"
  mv "$app_src" "$app_bundle" || fail "cannot install $app_bundle"
  mkdir -p "$bin_dir" 2>/dev/null ||
    fail "cannot create $bin_dir; rerun with sudo or pass --prefix DIR"
  rm -f "$dest"
  ln -s "$app_exe" "$dest" || fail "cannot link $dest"
else
  say "🔍 Verifying the binary runs…"
  chmod +x "$tmp/$asset"
  if ! "$tmp/$asset" --help >/dev/null 2>&1; then
    fail "downloaded binary failed to run; see https://github.com/$repo#requirements"
  fi
  ok "Binary verified"

  mkdir -p "$bin_dir" 2>/dev/null ||
    fail "cannot create $bin_dir; rerun with sudo or pass --prefix DIR"
  [ -w "$bin_dir" ] ||
    fail "$bin_dir is not writable; rerun with sudo or pass --prefix DIR"

  # Remove first: overwriting a running binary fails with ETXTBSY on Linux.
  rm -f "$dest"
  install -m 755 "$tmp/$asset" "$dest"

  say "🔍 Installing the desktop entry and icon…"
  if download_quiet "https://github.com/$repo/releases/latest/download/$desktop_asset" "$tmp/$desktop_asset" &&
    download_quiet "https://github.com/$repo/releases/latest/download/$icon_asset" "$tmp/$icon_asset"; then
    verify_checksum "$tmp/$desktop_asset" "$desktop_asset"
    verify_checksum "$tmp/$icon_asset" "$icon_asset"
    mkdir -p "$desktop_dir" "$icon_dir"
    awk -v exec="$dest" '
      /^Exec=/ { print "Exec=\"" exec "\""; next }
      /^TryExec=/ { print "TryExec=" exec; next }
      { print }
    ' "$tmp/$desktop_asset" >"$desktop_file"
    install -m 644 "$tmp/$icon_asset" "$icon_file"
    refresh_desktop_caches
    ok "Desktop entry installed"
  else
    say "⚠️  Desktop entry/icon unavailable for this release; the app still runs."
  fi
fi

path_status="none"
rc_file=""

ensure_path() {
  case ":$PATH:" in
    *":$bin_dir:"*)
      path_status="already"
      return 0
      ;;
  esac

  local shell_name
  shell_name="${SHELL:-}"
  shell_name="${shell_name##*/}"

  case "$shell_name" in
    zsh)
      rc_file="${ZDOTDIR:-$HOME}/.zshrc"
      ;;
    bash)
      if [ "$platform" = Darwin ]; then
        for f in "$HOME/.bash_profile" "$HOME/.bashrc" "$HOME/.profile"; do
          [ -f "$f" ] && rc_file="$f" && break
        done
        [ -n "$rc_file" ] || rc_file="$HOME/.bash_profile"
      else
        for f in "$HOME/.bashrc" "$HOME/.profile"; do
          [ -f "$f" ] && rc_file="$f" && break
        done
        [ -n "$rc_file" ] || rc_file="$HOME/.bashrc"
      fi
      ;;
    *)
      if [ -f "$HOME/.profile" ]; then
        rc_file="$HOME/.profile"
      else
        path_status="manual"
        return 0
      fi
      ;;
  esac

  if [ -f "$rc_file" ] && grep -Fq "$bin_dir" "$rc_file"; then
    path_status="already"
    return 0
  fi
  if [ -e "$rc_file" ] && [ ! -w "$rc_file" ]; then
    path_status="manual"
    return 0
  fi

  if {
    printf '\n# Added by the guess-game-sonar installer\n'
    printf 'export PATH="%s:$PATH"\n' "$bin_dir"
  } >>"$rc_file" 2>/dev/null; then
    path_status="added"
  else
    rc_file=""
    path_status="manual"
  fi
}

if [ "$prefix_explicit" = 1 ]; then
  case ":$PATH:" in
    *":$bin_dir:"*) path_status="already" ;;
    *) path_status="manual" ;;
  esac
else
  ensure_path
fi

say ""
ok "${c_bold}guess-game-sonar is installed! 🎉${c_reset}"
if [ "$platform" = Darwin ]; then
  say "   🖥️  ${c_dim}$app_bundle${c_reset}"
  say "   📦 ${c_dim}$dest${c_reset}"
else
  say "   📦 ${c_dim}$dest${c_reset}"
  say "   🖥️  ${c_dim}$desktop_file${c_reset}"
fi

say ""
case "$path_status" in
  added)
    say "🧭 ${c_bold}One more step: activate PATH${c_reset}"
    say "   Added ${c_cyan}$bin_dir${c_reset} to ${c_cyan}$rc_file${c_reset}."
    say "   Restart your terminal, or run:"
    say "     ${c_dim}source \"$rc_file\"${c_reset}"
    ;;
  already)
    say "🧭 ${c_green}PATH is ready${c_reset} — ${c_dim}$bin_dir${c_reset}"
    ;;
  manual)
    say "🧭 ${c_yellow}Add the install dir to PATH${c_reset}"
    say "   Add this line to your shell profile:"
    say "     ${c_dim}export PATH=\"$bin_dir:\$PATH\"${c_reset}"
    ;;
esac

say ""
say "🎮 ${c_bold}Play now:${c_reset}"
if [ "$platform" = Darwin ]; then
  say "   ${c_cyan}open \"$app_bundle\"${c_reset}     ${c_dim}# 🖥️  desktop GUI${c_reset}"
else
  say "   ${c_cyan}guess-game-sonar${c_reset}              ${c_dim}# 🖥️  desktop GUI${c_reset}"
fi
say "   ${c_cyan}guess-game-sonar --cli${c_reset}        ${c_dim}# ⌨️  terminal UI${c_reset}"
say "   ${c_cyan}guess-game-sonar --level hard${c_reset}  ${c_dim}# 🚀 skip the difficulty menu${c_reset}"
say ""
say "🗑️  ${c_bold}Uninstall${c_reset}"
say "   ${c_dim}/bin/bash -c \"\$(curl -fsSL https://raw.githubusercontent.com/$repo/HEAD/script/install.sh)\" -- --uninstall${c_reset}"
say ""
say "💡 Docs: https://github.com/$repo/blob/main/docs/README.md"
say ""
