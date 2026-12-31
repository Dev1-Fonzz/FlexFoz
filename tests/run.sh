#!/usr/bin/env bash
set -u
BIN=${1:?laluan binari}; D=$(cd "$(dirname "$0")/.." && pwd); T=$(mktemp); fail=0
while IFS= read -r f; do
  out=$("$BIN" run "$f" 2>&1); rc=$?
  [[ $rc == 0 && "$out" == "$(cat "${f%.flx}.out")" ]] || { echo "GAGAL: $f => $out"; fail=1; }
done < <(find "$D/tests/pass" -name '*.flx')
while IFS= read -r f; do
  out=$("$BIN" run "$f" 2>&1); rc=$?
  [[ $rc == 1 && "$out" == *"$(cat "${f%.flx}.err")"* ]] || { echo "GAGAL: $f => $out"; fail=1; }
done < <(find "$D/tests/fail" -name '*.flx')
for f in "$D"/examples/*.flx "$D"/examples/ai/*.flx "$D"/lib/*.flx "$D"/site/index.flx; do "$BIN" run "$f" >/dev/null || { echo "GAGAL: $f"; fail=1; }; done
for d in "$D"/tests/projects/*/; do
  want_rc=$(head -1 "$d/expected"); want=$(tail -n +2 "$d/expected")
  out=$("$BIN" run "$d/main.flx" 2>&1); rc=$?
  if [[ $rc != "$want_rc" ]]; then echo "GAGAL: $d (rc $rc)"; fail=1
  elif [[ $rc == 0 && "$out" != "$want" ]] || [[ $rc != 0 && "$out" != *"$want"* ]]; then echo "GAGAL: $d => $out"; fail=1; fi
done
printf 'print(%s1)\n' "$(printf '(%.0s' {1..5000})" > "$T"
"$BIN" check "$T" >/dev/null 2>&1; [[ $? == 1 ]] || { echo "GAGAL: had sarang"; fail=1; }
for n in $(seq 1 3 250); do head -c "$n" "$D/examples/functions.flx" > "$T"; "$BIN" check "$T" >/dev/null 2>&1; [[ $? -le 1 ]] || { echo "CRASH: $n"; fail=1; }; done
cp "$D/tests/fmt/messy.flx" "$T"; "$BIN" fmt "$T" > /dev/null; cmp -s "$T" "$D/tests/fmt/clean.flx" || { echo "GAGAL: fmt"; fail=1; }
"$BIN" fmt --check "$D/tests/fmt/clean.flx" > /dev/null || { echo "GAGAL: fmt --check clean"; fail=1; }
"$BIN" fmt --check "$D/tests/fmt/messy.flx" > /dev/null 2>&1 && { echo "GAGAL: fmt --check messy"; fail=1; }
awk 'BEGIN{for(i=0;i<70000;i++)print "x = 1"}' > "$T"; out=$("$BIN" check "$T" 2>&1); [[ $? == 1 && "$out" == *"too many tokens"* ]] || { echo "GAGAL: had token"; fail=1; }
"$BIN" build "$D/tests/pass/layout/page.flx" "$T.html" > /dev/null && [[ "$(cat "$T.html")" == "$(cat "$D/tests/pass/layout/page.out")" ]] || { echo "GAGAL: build"; fail=1; }
printf '\xef\xbb\xbfprint(1)\n' > "$T"; out=$("$BIN" run "$T" 2>&1); [[ "$out" == "1" ]] || { echo "GAGAL: BOM"; fail=1; }
rm -f "$T" "$T.html"; [[ $fail == 0 ]] && echo "SEMUA UJIAN LULUS"; exit $fail
