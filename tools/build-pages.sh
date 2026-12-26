#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

BASE_PATH="${1:-${BASE_PATH:-/anoir-tracker/}}"

if [[ "$BASE_PATH" != /* || "$BASE_PATH" != */ ]]; then
  echo "Ошибка: BASE_PATH должен начинаться и заканчиваться '/': $BASE_PATH" >&2
  exit 1
fi
if [[ "$BASE_PATH" =~ [[:space:]] ]]; then
  echo "Ошибка: BASE_PATH не должен содержать пробелы: $BASE_PATH" >&2
  exit 1
fi

echo "• Сборка под базовым путём $BASE_PATH: trunk build --release --public-url $BASE_PATH --dist dist-pages"
trunk build --release --public-url "$BASE_PATH" --dist dist-pages
rm -f dist-pages/.trunk-lock

INDEX="dist-pages/index.html"
if [[ ! -f "$INDEX" ]]; then
  echo "Ошибка: после сборки нет $INDEX" >&2
  exit 1
fi
if ! grep -q '<base href="/">' "$INDEX"; then
  echo "Ошибка: в $INDEX не найден шаблон <base href=\"/\">" >&2
  exit 1
fi

TMP_INDEX="$(mktemp)"
sed "s|<base href=\"/\">|<base href=\"${BASE_PATH}\">|" "$INDEX" > "$TMP_INDEX"
mv "$TMP_INDEX" "$INDEX"

cp "$INDEX" dist-pages/404.html
: > dist-pages/.nojekyll

for required in manifest.json sw.js icons/icon-192.png; do
  if [[ ! -s "dist-pages/$required" ]]; then
    echo "Ошибка: в dist-pages нет $required" >&2
    exit 1
  fi
done

echo "✓ Сборка для GitHub Pages готова: $ROOT/dist-pages (base $BASE_PATH, 404.html, .nojekyll)"
