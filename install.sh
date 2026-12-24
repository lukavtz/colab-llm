#!/usr/bin/env bash
set -euo pipefail

REPO="lukavtz/colab-llm"
BIN_NAME="colab-llm"
INSTALL_DIR="${COLAB_LLM_INSTALL_DIR:-$HOME/.local/bin}"
VERSION="${COLAB_LLM_VERSION:-latest}"
UNINSTALL=0
SYSTEM_INSTALL=0

# Colors (disabled if stdout is not a TTY or NO_COLOR is set)
if [ -t 1 ] && [ -z "${NO_COLOR:-}" ]; then
  C_RESET="\033[0m"
  C_BOLD="\033[1m"
  C_DIM="\033[2m"
  C_CYAN="\033[38;5;87m"
  C_PURPLE="\033[38;5;141m"
  C_GREEN="\033[38;5;114m"
  C_YELLOW="\033[38;5;221m"
  C_RED="\033[38;5;203m"
else
  C_RESET="" C_BOLD="" C_DIM="" C_CYAN="" C_PURPLE="" C_GREEN="" C_YELLOW="" C_RED=""
fi

banner() {
  printf "\n"
  printf "${C_CYAN}${C_BOLD}   ______      __      __       __    __    __  ___${C_RESET}\n"
  printf "${C_CYAN}${C_BOLD}  / ____/___  / /___ _/ /_     / /   / /   /  |/  /${C_RESET}\n"
  printf "${C_PURPLE}${C_BOLD} / /   / __ \\/ / __ \`/ __ \\   / /   / /   / /|_/ / ${C_RESET}\n"
  printf "${C_PURPLE}${C_BOLD}/ /___/ /_/ / / /_/ / /_/ /  / /___/ /___/ /  / /  ${C_RESET}\n"
  printf "${C_CYAN}${C_BOLD}\\____/\\____/_/\\__,_/_.___/  /_____/_____/_/  /_/   ${C_RESET}\n"
  printf "${C_DIM}  One-button LLM & Image Studio orchestrator for Google Colab${C_RESET}\n\n"
}

step()  { printf "  ${C_CYAN}▸${C_RESET} %s\n" "$1"; }
ok()    { printf "  ${C_GREEN}✓${C_RESET} %s\n" "$1"; }
warn()  { printf "  ${C_YELLOW}!${C_RESET} %s\n" "$1"; }
fail()  { printf "  ${C_RED}✗${C_RESET} %s\n" "$1" >&2; exit 1; }

usage() {
  cat <<EOF
Usage: install.sh [OPTIONS]

Options:
  -v, --version <TAG>   Install a specific release tag (e.g. v0.2.2)
  -d, --dir <PATH>      Install directory (default: ~/.local/bin)
      --system          Install to /usr/local/bin (uses sudo if needed)
      --uninstall       Remove installed colab-llm binary
  -h, --help            Show this help message

Environment variables:
  COLAB_LLM_VERSION     Same as --version
  COLAB_LLM_INSTALL_DIR Same as --dir
  NO_COLOR              Disable ANSI colors
EOF
}

while [ $# -gt 0 ]; do
  case "$1" in
    -v|--version)
      [ $# -ge 2 ] || fail "Missing argument for $1"
      VERSION="$2"; shift 2 ;;
    -d|--dir)
      [ $# -ge 2 ] || fail "Missing argument for $1"
      INSTALL_DIR="$2"; shift 2 ;;
    --system)
      SYSTEM_INSTALL=1; INSTALL_DIR="/usr/local/bin"; shift ;;
    --uninstall)
      UNINSTALL=1; shift ;;
    -h|--help)
      usage; exit 0 ;;
    *)
      fail "Unknown option: $1 (try --help)" ;;
  esac
done

banner

if [ "$UNINSTALL" -eq 1 ]; then
  TARGET="$INSTALL_DIR/$BIN_NAME"
  if [ -f "$TARGET" ]; then
    if [ -w "$INSTALL_DIR" ]; then
      rm -f "$TARGET"
    else
      sudo rm -f "$TARGET"
    fi
    ok "Removed $TARGET"
  else
    warn "Not found at $TARGET"
  fi
  exit 0
fi

# Check required tools
for cmd in curl tar; do
  command -v "$cmd" >/dev/null 2>&1 || fail "Required tool '$cmd' is not installed."
done

# Detect OS
RAW_OS="$(uname -s)"
case "$RAW_OS" in
  Linux*)  OS="linux"; OS_LABEL="Linux" ;;
  Darwin*) OS="macos"; OS_LABEL="macOS" ;;
  MINGW*|MSYS*|CYGWIN*)
    fail "On Windows, please run install.ps1 in PowerShell:\n    irm https://raw.githubusercontent.com/$REPO/main/install.ps1 | iex" ;;
  *)
    fail "Unsupported operating system: $RAW_OS" ;;
esac

# Detect architecture
RAW_ARCH="$(uname -m)"
case "$RAW_ARCH" in
  x86_64|amd64)
    ARCH="x86_64"; ARCH_LABEL="amd64 (x86_64)" ;;
  arm64|aarch64)
    ARCH="arm64"; ARCH_LABEL="arm64 (aarch64)" ;;
  *)
    fail "Unsupported CPU architecture: $RAW_ARCH (supported: amd64/x86_64, arm64/aarch64)" ;;
esac

ASSET_NAME="colab-llm-${OS}-${ARCH}.tar.gz"

# Resolve release tag
if [ "$VERSION" = "latest" ]; then
  step "Checking latest release on github.com/${REPO}..."
  TAG="$(curl -fsSL -H "Accept: application/vnd.github+json" -H "User-Agent: colab-llm-installer" \
    "https://api.github.com/repos/${REPO}/releases/latest" \
    | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)"
  [ -n "$TAG" ] || fail "Could not determine latest release tag from GitHub API."
else
  TAG="$VERSION"
fi

DOWNLOAD_URL="https://github.com/${REPO}/releases/download/${TAG}/${ASSET_NAME}"

# Summary box
printf "  ${C_DIM}┌────────────────────────────────────────────────────┐${C_RESET}\n"
printf "  ${C_DIM}│${C_RESET}  ${C_BOLD}System${C_RESET}   : %-39s${C_DIM}│${C_RESET}\n" "${OS_LABEL} / ${ARCH_LABEL}"
printf "  ${C_DIM}│${C_RESET}  ${C_BOLD}Version${C_RESET}  : %-39s${C_DIM}│${C_RESET}\n" "${TAG}"
printf "  ${C_DIM}│${C_RESET}  ${C_BOLD}Archive${C_RESET}  : %-39s${C_DIM}│${C_RESET}\n" "${ASSET_NAME}"
printf "  ${C_DIM}│${C_RESET}  ${C_BOLD}Target${C_RESET}   : %-39s${C_DIM}│${C_RESET}\n" "${INSTALL_DIR}/${BIN_NAME}"
printf "  ${C_DIM}└────────────────────────────────────────────────────┘${C_RESET}\n\n"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

ARCHIVE_PATH="${TMP_DIR}/${ASSET_NAME}"
step "Downloading ${TAG} (${OS}-${ARCH})..."
if [ -t 1 ]; then
  curl -fL --progress-bar "$DOWNLOAD_URL" -o "$ARCHIVE_PATH" \
    || fail "Download failed. Verify that release '${TAG}' provides '${ASSET_NAME}'."
else
  curl -fsSL "$DOWNLOAD_URL" -o "$ARCHIVE_PATH" \
    || fail "Download failed. Verify that release '${TAG}' provides '${ASSET_NAME}'."
fi

step "Extracting archive..."
tar -xzf "$ARCHIVE_PATH" -C "$TMP_DIR"
[ -f "${TMP_DIR}/${BIN_NAME}" ] || fail "Binary '${BIN_NAME}' not found inside archive."

# macOS Gatekeeper quarantine cleanup (if present)
if [ "$OS" = "macos" ] && command -v xattr >/dev/null 2>&1; then
  xattr -d com.apple.quarantine "${TMP_DIR}/${BIN_NAME}" 2>/dev/null || true
fi

step "Installing to ${INSTALL_DIR}/${BIN_NAME}..."
if [ "$SYSTEM_INSTALL" -eq 1 ] && [ ! -w "$INSTALL_DIR" ]; then
  sudo mkdir -p "$INSTALL_DIR"
  sudo install -m 755 "${TMP_DIR}/${BIN_NAME}" "${INSTALL_DIR}/${BIN_NAME}"
else
  mkdir -p "$INSTALL_DIR"
  install -m 755 "${TMP_DIR}/${BIN_NAME}" "${INSTALL_DIR}/${BIN_NAME}"
fi

INSTALLED_VER="$("${INSTALL_DIR}/${BIN_NAME}" --version 2>/dev/null || echo "${BIN_NAME} ${TAG}")"
printf "  ${C_GREEN}✓${C_RESET} Installed: ${C_BOLD}%s${C_RESET}\n" "${INSTALLED_VER}"

# PATH check
case ":${PATH}:" in
  *":${INSTALL_DIR}:"*)
    printf "\n"
    printf "  ${C_GREEN}✓${C_RESET} Ready! Run ${C_CYAN}${C_BOLD}colab-llm${C_RESET} to start.\n"
    ;;
  *)
    printf "\n"
    warn "${INSTALL_DIR} is not in your PATH yet."
    SHELL_NAME="$(basename "${SHELL:-sh}")"
    case "$SHELL_NAME" in
      zsh)  RC_HINT="echo 'export PATH=\"${INSTALL_DIR}:\$PATH\"' >> ~/.zshrc && source ~/.zshrc" ;;
      fish) RC_HINT="fish_add_path ${INSTALL_DIR}" ;;
      *)    RC_HINT="echo 'export PATH=\"${INSTALL_DIR}:\$PATH\"' >> ~/.bashrc && source ~/.bashrc" ;;
    esac
    printf "     Add it with:\n"
    printf "       ${C_CYAN}%s${C_RESET}\n" "$RC_HINT"
    printf "     Or run directly:\n"
    printf "       ${C_CYAN}%s/%s${C_RESET}\n" "$INSTALL_DIR" "$BIN_NAME"
    ;;
esac

printf "  ${C_DIM}Update anytime with: ${BIN_NAME} update${C_RESET}\n\n"
