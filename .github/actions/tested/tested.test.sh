#!/usr/bin/env bash
set -uo pipefail
# A hook exports GIT_DIR, and git init would then rewrite the repository that runs the hook.
unset $(git rev-parse --local-env-vars)

here=$(cd "$(dirname "$0")" && pwd)
ci="$here/../../workflows/ci.yml"
main_9002335a_macos_sliced="$here/fixtures/run-49839378784.json"
main_66922444_macos_whole="$here/fixtures/run-49807424820.json"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failed=0
pass() { echo "ok - $1"; }
fail() { echo "not ok - $1"; failed=1; }

source "$here/tested.sh"
set +e

as_lines() { jq -c '.jobs[]' "$1" > "$2"; }
green() { jq -c '.conclusion = "success" | .steps |= map(.conclusion = "success")' "$1" > "$2"; }
vouched() { head_vouches "$1" "$2" > /dev/null; }

as_lines "$main_9002335a_macos_sliced" "$work/sliced.jsonl"
green "$work/sliced.jsonl" "$work/green.jsonl"
jq -c 'select(.name | startswith("the page in WebKit and Chromium / ") | not)' "$work/green.jsonl" > "$work/bare.jsonl"
jq -nc '{name: "the page in WebKit and Chromium / ${{ matrix.part }}", conclusion: "skipped", steps: []}' >> "$work/bare.jsonl"

for job in "$CRATES_JOB" "$FRONTEND_JOB" "$SUMMED_JOB" "$INSTALLER_JOB" "$DESKTOP_JOB"; do
  if vouched "$work/green.jsonl" "$job"; then pass "a green run with every part vouches for '$job'"; else fail "a green run with every part vouches for '$job'"; fi
done

if vouched "$work/sliced.jsonl" "$SUMMED_JOB"; then fail "a red slice keeps the run from vouching"; else pass "a red slice keeps the run from vouching"; fi

if vouched "$work/bare.jsonl" "$SUMMED_JOB"; then fail "the sum passed with the engines skipped does not vouch"; else pass "the sum passed with the engines skipped does not vouch"; fi

for gone in "same 2/4" "paper" "macos native 4/4" "macos native fuzz" "paced" "windowed"; do
  jq -c --arg n "the page in WebKit and Chromium / $gone" 'select(.name != $n)' "$work/green.jsonl" > "$work/gone.jsonl"
  if vouched "$work/gone.jsonl" "$SUMMED_JOB"; then fail "without '$gone' the run does not vouch"; else pass "without '$gone' the run does not vouch"; fi
done

jq -c --arg n "the page in WebKit and Chromium / same 4/4" 'if .name == $n then .name = "the page in WebKit and Chromium / same 4/5" else . end' "$work/green.jsonl" > "$work/odd.jsonl"
if vouched "$work/odd.jsonl" "$SUMMED_JOB"; then fail "slices that do not add up do not vouch"; else pass "slices that do not add up do not vouch"; fi

jq -c --arg n "the page in WebKit and Chromium / paper" 'select(.name != $n)' "$work/green.jsonl" > "$work/paper.jsonl"
jq -c --arg n "the page in WebKit and Chromium / paper" 'select(.name == $n) | .name += " 1/2"' "$work/green.jsonl" >> "$work/paper.jsonl"
if vouched "$work/paper.jsonl" "$SUMMED_JOB"; then fail "one slice of two does not vouch"; else pass "one slice of two does not vouch"; fi

jq -c --arg n "$CRATES_JOB" --arg s "$CRATES_STEP" --arg b "$CRATES_STEP_BEFORE" 'if .name == $n then .steps |= map(if .name == $s or .name == $b then .conclusion = "skipped" else . end) else . end' "$work/green.jsonl" > "$work/news.jsonl"
if vouched "$work/news.jsonl" "$CRATES_JOB"; then fail "the crates job without the workspace's tests does not vouch"; else pass "the crates job without the workspace's tests does not vouch"; fi

jq -c --arg n "$CRATES_JOB" --arg s "$CRATES_STEP" --arg b "$CRATES_STEP_BEFORE" 'if .name == $n then .steps |= map(if .name == $b then .name = $s else . end) else . end' "$work/green.jsonl" > "$work/renamed.jsonl"
if vouched "$work/renamed.jsonl" "$CRATES_JOB"; then pass "the crates step named as it runs now vouches"; else fail "the crates step named as it runs now vouches"; fi

jq -c --arg n "$CRATES_JOB" --arg m "$CRATES_STEP_MOBILE" --arg b "$CRATES_STEP_BEFORE" 'if .name == $n then .steps |= map(if .name == $b then .name = $m else . end) else . end' "$work/green.jsonl" > "$work/mobile.jsonl"
if vouched "$work/mobile.jsonl" "$CRATES_JOB"; then pass "the crates step named as before the reminders vouches"; else fail "the crates step named as before the reminders vouches"; fi

jq -c --arg n "$INSTALLER_JOB" 'if .name == $n then .conclusion = "skipped" else . end' "$work/green.jsonl" > "$work/skipped.jsonl"
if vouched "$work/skipped.jsonl" "$INSTALLER_JOB"; then fail "a skipped job does not vouch"; else pass "a skipped job does not vouch"; fi

repo="$work/repo"
mkdir -p "$repo/fake" "$repo/runs" "$repo/jobs" "$repo/temp"
cat > "$repo/fake/gh" << 'EOF'
#!/usr/bin/env bash
filter=
args=("$@")
for ((i = 0; i < ${#args[@]}; i++)); do
  case ${args[$i]} in
    --jq) filter=${args[$((i + 1))]} ;;
    --commit) sha=${args[$((i + 1))]} ;;
    repos/*) path=${args[$i]} ;;
  esac
done
case $1 in
  run)
    echo "runs $sha" >> "$FAKE/asked"
    file="$FAKE/runs/$sha.json"
    [ -f "$file" ] || file="$FAKE/runs/none.json"
    jq -r "$filter" "$file"
    ;;
  api)
    id=${path#*/runs/}
    id=${id%%/*}
    echo "jobs $id" >> "$FAKE/asked"
    jq -r "$filter" "$FAKE/jobs/$id.json"
    ;;
esac
EOF
chmod +x "$repo/fake/gh"
echo '[]' > "$repo/runs/none.json"

git_q() { git -C "$repo/tree" -c user.name=t -c user.email=t@t "$@" > /dev/null 2>&1; }
mkdir -p "$repo/tree/app/src" "$repo/tree/.github"
git -C "$repo/tree" init -q -b main
echo a > "$repo/tree/app/src/a.ts"
git_q add -A && git_q commit -qm front
front=$(git -C "$repo/tree" rev-parse HEAD)
echo b > "$repo/tree/.github/b.yml"
git_q add -A && git_q commit -qm head
head=$(git -C "$repo/tree" rev-parse HEAD)
git_q remote add origin "$(cd "$repo/tree" && { pwd -W 2> /dev/null || pwd; })"

run_case() {
  local head_conclusion=$1 head_jobs=$2 front_jobs=$3
  rm -f "$repo/asked"
  echo "[{\"databaseId\": 100, \"status\": \"completed\", \"conclusion\": \"$head_conclusion\"}]" > "$repo/runs/$head.json"
  echo '[{"databaseId": 200, "status": "completed", "conclusion": "failure"}]' > "$repo/runs/$front.json"
  jq -s '{jobs: .}' "$head_jobs" > "$repo/jobs/100.json"
  jq -s '{jobs: .}' "$front_jobs" > "$repo/jobs/200.json"
  (cd "$repo/tree" && PATH="$repo/fake:$PATH" FAKE="$repo" GITHUB_SHA="$head" GH_REPO=o/r \
    RUNNER_TEMP="$repo/temp" TESTED_PAUSE=0 bash "$here/tested.sh") > "$repo/said" 2>&1
}

as_lines "$main_66922444_macos_whole" "$work/whole.jsonl"

run_case success "$work/green.jsonl" "$work/whole.jsonl"
if [ $? -eq 0 ] && [ "$(grep -c '::notice::frontend .*accepted' "$repo/said")" -eq 4 ] && ! grep -q "runs $front" "$repo/asked"; then
  pass "HEAD's green run vouches for the frontend ancestor without reading its red run"
else
  fail "HEAD's green run vouches for the frontend ancestor without reading its red run"; cat "$repo/said"
fi

run_case success "$work/bare.jsonl" "$work/whole.jsonl"
if [ $? -ne 0 ] && grep -q "::error::frontend requires 'the page writes the same in WebKit and Chromium' in success on run 200, got 'failure'; HEAD's run 100 cannot stand in, as not every part" "$repo/said"; then
  pass "with the engines skipped on HEAD, 66922444's red sum still stops the tag"
else
  fail "with the engines skipped on HEAD, 66922444's red sum still stops the tag"; cat "$repo/said"
fi

run_case success "$work/skipped.jsonl" "$work/whole.jsonl"
if [ $? -eq 0 ] && grep -q "verified 'the installer installs, the program works and it uninstalls' = success on run 200" "$repo/said"; then
  pass "a job HEAD skipped is read on the ancestor's run, where it passed"
else
  fail "a job HEAD skipped is read on the ancestor's run, where it passed"; cat "$repo/said"
fi

run_case failure "$work/sliced.jsonl" "$work/whole.jsonl"
if [ $? -ne 0 ] && grep -q "::error::CI on HEAD (${head:0:8}) ended failure" "$repo/said"; then
  pass "a red HEAD stops the tag before any ancestor is read"
else
  fail "a red HEAD stops the tag before any ancestor is read"; cat "$repo/said"
fi

for job in "$CRATES_JOB" "$FRONTEND_JOB" "$SUMMED_JOB" "$INSTALLER_JOB" "$DESKTOP_JOB"; do
  if grep -qxF "    name: $job" "$ci"; then pass "ci.yml names '$job'"; else fail "ci.yml names '$job'"; fi
done
if grep -qF "run: ${CRATES_STEP#Run }" "$ci"; then
  pass "ci.yml runs '${CRATES_STEP#Run }'"
else
  fail "ci.yml runs '${CRATES_STEP#Run }'"
fi
for block in window installer desktop; do
  # Read whole before grep -q: its early exit would SIGPIPE the writer and fail the pipeline under pipefail.
  job_steps=$(sed -n "/^  $block:\$/,/^  [a-z-]*:\$/p" "$ci" | sed 1d)
  if grep -qE '^      +(- )?if: .*needs\.' <<< "$job_steps"; then
    fail "ci.yml's $block job runs every step whenever it runs, so its success is its tests'"
  else
    pass "ci.yml's $block job runs every step whenever it runs, so its success is its tests'"
  fi
done
in_ci=$(sed -n '/^  engines:$/,/^  engines-summed:$/p' "$ci" | sed -n 's/^ *- part: //p' | sort -u | jq -R . | jq -sc 'sort')
if [ "$in_ci" = "$(jq -c 'sort' <<< "$ENGINE_PARTS")" ]; then
  pass "the engine parts are ci.yml's"
else
  fail "the engine parts are ci.yml's: $in_ci"
fi
engine_jobs=$(sed -n '/^  engines:$/,/^  engines-summed:$/p' "$ci")
if grep -qF "name: ${ENGINE_PREFIX}\${{ matrix.part }}" <<< "$engine_jobs"; then
  pass "the engine jobs carry ci.yml's prefix"
else
  fail "the engine jobs carry ci.yml's prefix"
fi

exit $failed
