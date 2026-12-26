#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

BASE_PATH="${BASE_PATH:-/anoir-tracker/}"
"$ROOT/tools/build-pages.sh" "$BASE_PATH"

FILES="$(find dist-pages -type f | wc -l | tr -d ' ')"
SIZE="$(du -sh dist-pages | cut -f1)"

if [[ "${PAGES_DRY_RUN:-0}" == "1" ]]; then
  echo "Dry run: публикация не выполняется."
  echo "Будут отправлены файлы из dist-pages/ ($FILES файлов, $SIZE) в ветку gh-pages репозитория origin."
  find dist-pages -maxdepth 2 -type f | sort | sed 's/^/  /'
  exit 0
fi

ORIGIN_URL="$(git -C "$ROOT" remote get-url origin 2>/dev/null || true)"
if [[ -z "$ORIGIN_URL" ]]; then
  echo "Ошибка: не настроен remote origin для публикации в gh-pages." >&2
  exit 1
fi

TMP_DIR="$(mktemp -d)"
cleanup() {
  rm -rf "$TMP_DIR"
}
trap cleanup EXIT

cp -a dist-pages/. "$TMP_DIR/"
cd "$TMP_DIR"
git init -q
git checkout -q -b gh-pages
git config user.name "${GIT_AUTHOR_NAME:-ANOIR Pages}"
git config user.email "${GIT_AUTHOR_EMAIL:-anoir-pages@example.invalid}"
git add -A
git commit -q -m "Publish ANOIR demo to GitHub Pages"

GIT_TERMINAL_PROMPT=0 git push --force "$ORIGIN_URL" HEAD:gh-pages

echo "✓ Опубликовано в origin gh-pages: $FILES файлов, $SIZE (base $BASE_PATH)"
echo "  Включите GitHub Pages из ветки gh-pages (корень) в настройках репозитория."
