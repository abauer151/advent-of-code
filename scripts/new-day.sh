#!/usr/bin/env bash
# Usage: ./scripts/new-day.sh <day> [year]
# Creates src/bin/dayNN.rs from the template (if missing) and downloads the
# puzzle input to inputs/dayNN.txt when AOC_SESSION is set (env or .env).
set -euo pipefail

cd "$(dirname "$0")/.."

day=${1:?usage: $0 <day> [year]}
year=${2:-2026}
nn=$(printf '%02d' "$((10#$day))")

bin="src/bin/day$nn.rs"
if [[ -e $bin ]]; then
  echo "$bin already exists, leaving it alone"
else
  sed "s/__DAY__/$((10#$day))/" templates/day.rs > "$bin"
  echo "created $bin"
fi

[[ -f .env ]] && source .env
input="inputs/day$nn.txt"
if [[ -s $input ]]; then
  echo "$input already downloaded"
elif [[ -n ${AOC_SESSION:-} ]]; then
  mkdir -p inputs
  curl -fsS "https://adventofcode.com/$year/day/$((10#$day))/input" \
    -H "Cookie: session=$AOC_SESSION" \
    -A "github.com/abauer151/advent-of-code via curl" \
    -o "$input"
  echo "downloaded $input"
else
  echo "AOC_SESSION not set; paste your input into $input"
fi
