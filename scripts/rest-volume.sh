#!/usr/bin/env bash
set -eu

usage() {
  echo 'mise run rest:once POST|PUT sortie dB
mise run rest:loop POST sortie delta répétitions [pause_ms]
mise run rest:loop PUT sortie début fin [pause_ms]
Sorties : monitors12, headphones1, headphones2, line34, line56, line78, line910. PUT : -100 à 0 dB (0 = maximum).
POST : delta non nul de -100 à 100, 1 à 100 répétitions. Pause : 0 à 60000 ms.' >&2
  exit 2
}

case "$1:$#" in
  once:4|loop:5|loop:6) ;;
  *) usage ;;
esac
method=$2
output=$3
db=$4
pause=${6-0}
case "$output" in monitors12|headphones1|headphones2|line34|line56|line78|line910) ;; *) usage ;; esac
[[ $pause =~ ^(0|[1-9][0-9]{0,4})$ ]] && (( pause <= 60000 )) || usage
printf -v delay '%d.%03d' "$((pause / 1000))" "$((pause % 1000))"

step=0
case "$method" in
  POST)
    [[ $db =~ ^-?([1-9][0-9]?|100)$ ]] || usage
    count=${5-1}
    [[ $count =~ ^([1-9][0-9]?|100)$ ]] || usage
    ;;
  PUT)
    end=${5-$db}
    for value in "$db" "$end"; do
      [[ $value =~ ^(0|-([1-9][0-9]?|100))$ ]] || usage
    done
    step=$((end >= db ? 1 : -1))
    count=$((1 + (end - db) * step))
    ;;
  *) usage ;;
esac

for ((i=1; i<=count; i++)); do
  label=$db
  if [[ $method == PUT && $db == -100 ]]; then label='-∞'; fi
  printf '[%d/%d] %s %s db=%s → ' "$i" "$count" "$method" "$output" "$label"
  curl -q --noproxy '*' --fail-with-body -sS --max-time 5 -X "$method" \
    "http://127.0.0.1:8280/volume/$output" -H 'Content-Type: application/json' \
    -d "{\"db\":$db}" -w '\n'
  db=$((db + step))
  if (( i < count && pause > 0 )); then sleep "$delay"; fi
done
