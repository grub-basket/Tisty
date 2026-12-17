#!/usr/bin/env bash
set -euo pipefail

CRATES_JOB="test / ubuntu-24.04 crates"
# crates-on-linux also runs for news.json or the locales alone, with the workspace's tests skipped.
CRATES_STEP="Run cargo nextest run --workspace --exclude tisty-gui --exclude tisty-mobile --exclude tisty-reminders --exclude tisty-keystore --no-tests=pass"
# The same step on runs from before the phone's reminders joined the workspace.
CRATES_STEP_MOBILE="Run cargo nextest run --workspace --exclude tisty-gui --exclude tisty-mobile --no-tests=pass"
# The same step on runs from before the phone's shell joined the workspace, which an older ancestor still vouches with.
CRATES_STEP_BEFORE="Run cargo nextest run --workspace --exclude tisty-gui --no-tests=pass"
INSTALLER_JOB="the installer installs, the program works and it uninstalls"
FRONTEND_JOB="frontend"
SUMMED_JOB="the page writes the same in WebKit and Chromium"
DESKTOP_JOB="the desktop window works when driven like a person"
ENGINE_PREFIX="the page in WebKit and Chromium / "
ENGINE_PARTS='["paced", "windowed", "same", "paper", "macos native", "macos native fuzz"]'

PAUSE=${TESTED_PAUSE:-30}

wait_for_run() {
  local sha=$1 label=$2 strict=$3 attempt said
  for attempt in $(seq 1 100); do
    if ! said=$(gh run list --workflow ci.yml --commit "$sha" --event push \
      --limit 1 --json databaseId,status,conclusion \
      --jq 'if length == 0 then "" else .[0] | "\(.databaseId) \(.status) \(.conclusion)" end' \
      2>"$RUNNER_TEMP/gh.err"); then
      echo "::error::the run history could not be read: $(cat "$RUNNER_TEMP/gh.err")" >&2
      exit 1
    fi
    case "$said" in
      *" completed success")
        echo "${said%% *}"
        return 0
        ;;
      *" completed "*)
        if [ "$strict" = "finished" ]; then
          echo "${said%% *}"
          return 0
        fi
        echo "::error::CI on $label (${sha:0:8}) ended ${said##*completed }, so this tag ships nothing" >&2
        exit 1
        ;;
      "")
        echo "no CI run for $label (${sha:0:8}) yet (${attempt}/100)" >&2
        sleep "$PAUSE"
        ;;
      *)
        echo "CI on $label (${sha:0:8}) is still running (${attempt}/100)" >&2
        sleep "$PAUSE"
        ;;
    esac
  done
  echo "::error::fifty minutes and CI on $label (${sha:0:8}) has not finished, or never ran" >&2
  exit 1
}

jobs_of_run() {
  local run_id=$1
  if ! gh api --paginate "repos/$GH_REPO/actions/runs/$run_id/jobs?per_page=100" \
    --jq '.jobs[] | {name, conclusion, steps: [(.steps // [])[] | {name, conclusion}]} | tojson' \
    2>"$RUNNER_TEMP/gh.err"; then
    echo "::error::could not read jobs for run $run_id: $(cat "$RUNNER_TEMP/gh.err")" >&2
    exit 1
  fi
}

ran_and_passed() {
  local jobs=$1 job_name=$2
  jq -e -s --arg n "$job_name" \
    '[.[] | select(.name == $n)] | length > 0 and all(.conclusion == "success")' \
    "$jobs" > /dev/null
}

step_ran_and_passed() {
  local jobs=$1 job_name=$2 step_name=$3
  jq -e -s --arg n "$job_name" --arg s "$step_name" \
    '[.[] | select(.name == $n) | .steps[] | select(.name == $s)] | length > 0 and all(.conclusion == "success")' \
    "$jobs" > /dev/null
}

# engines-summed passes with the engines skipped, so each part must have run whole: in one job or in every slice.
every_engine_part_ran_and_passed() {
  local jobs=$1
  jq -e -s --arg p "$ENGINE_PREFIX" --argjson parts "$ENGINE_PARTS" '
    [.[] | select(.name | startswith($p))] as $all
    | ($all | length > 0 and all(.conclusion == "success"))
      and all($parts[]; . as $part
        | [$all[] | .name | ltrimstr($p)
           | if . == $part then {i: null, m: null}
             elif startswith($part + " ") then ltrimstr($part + " ") | capture("^(?<i>[0-9]+)/(?<m>[0-9]+)$")?
             else empty end] as $s
        | ($s | length) > 0
          and (($s | length == 1 and .[0].i == null)
            or ($s | all(.i != null)
              and ([.[].m] | unique | length == 1)
              and ([.[].i | tonumber] | sort) == [range(1; ($s[0].m | tonumber) + 1)])))' \
    "$jobs" > /dev/null
}

head_vouches() {
  local jobs=$1 job_name=$2
  if ! ran_and_passed "$jobs" "$job_name"; then
    echo "it did not run there, or did not pass"
    return 1
  fi
  case "$job_name" in
    "$CRATES_JOB")
      if ! step_ran_and_passed "$jobs" "$job_name" "$CRATES_STEP" \
        && ! step_ran_and_passed "$jobs" "$job_name" "$CRATES_STEP_MOBILE" \
        && ! step_ran_and_passed "$jobs" "$job_name" "$CRATES_STEP_BEFORE"; then
        echo "it ran there without the workspace's tests"
        return 1
      fi
      ;;
    "$SUMMED_JOB")
      if ! every_engine_part_ran_and_passed "$jobs"; then
        echo "not every part of the engine bank ran and passed there"
        return 1
      fi
      ;;
  esac
}

require_job_success() {
  local jobs=$1 run_id=$2 job_name=$3 label=$4 head_said=$5 conclusion
  conclusion=$(jq -r -s --arg n "$job_name" '[.[] | select(.name == $n) | .conclusion // ""] | last // ""' "$jobs")
  if [ "$conclusion" != "success" ]; then
    echo "::error::$label requires '$job_name' in success on run $run_id, got '${conclusion:-missing}'; HEAD's run $head_run cannot stand in, as $head_said"
    exit 1
  fi
  echo "verified '$job_name' = success on run $run_id ($label)"
}

ancestor_tested() {
  local label=$1 sha=$2 job_name why run jobs i
  shift 2
  local -a pending=() whys=()
  for job_name in "$@"; do
    if why=$(head_vouches "$head_jobs" "$job_name"); then
      echo "::notice::$label (${sha:0:8}): accepted '$job_name' from run $head_run, where HEAD (${GITHUB_SHA:0:8}), which holds ${sha:0:8}, ran it and it passed"
    else
      pending+=("$job_name")
      whys+=("$why")
    fi
  done
  [ ${#pending[@]} -gt 0 ] || return 0
  run=$(wait_for_run "$sha" "latest $label ancestor" finished)
  jobs="$RUNNER_TEMP/jobs-$run.jsonl"
  jobs_of_run "$run" > "$jobs"
  for i in "${!pending[@]}"; do
    require_job_success "$jobs" "$run" "${pending[$i]}" "$label" "${whys[$i]}"
  done
}

main() {
  git fetch --quiet origin main
  if ! git merge-base --is-ancestor "$GITHUB_SHA" origin/main; then
    echo "::error::${GITHUB_SHA:0:8} is not on origin/main, so this tag ships nothing"
    exit 1
  fi

  head_run=$(wait_for_run "$GITHUB_SHA" "HEAD" strict)
  echo "the commit this tag names passed CI on main (run $head_run)"
  head_jobs="$RUNNER_TEMP/jobs-head.jsonl"
  jobs_of_run "$head_run" > "$head_jobs"

  local rust_sha front_sha
  rust_sha=$(git log --first-parent -n 1 --format=%H "$GITHUB_SHA" -- \
    crates app/src-tauri docs/help locales Cargo.toml Cargo.lock rust-toolchain.toml features.toml contracts \
    ':(exclude)app/src-tauri/resources/guide' ':(exclude)contracts/*.md' ':(exclude)locales/*.md')
  if [ -n "$rust_sha" ]; then
    ancestor_tested "Rust/Tauri" "$rust_sha" "$CRATES_JOB" "$INSTALLER_JOB"
  fi

  front_sha=$(git log --first-parent -n 1 --format=%H "$GITHUB_SHA" -- \
    app/src packages locales app/package.json app/index.html package.json package-lock.json contracts \
    ':(exclude)app/src/news.json' ':(exclude)*.md')
  if [ -n "$front_sha" ]; then
    ancestor_tested "frontend" "$front_sha" "$FRONTEND_JOB" "$SUMMED_JOB" "$INSTALLER_JOB" "$DESKTOP_JOB"
  fi
}

if [ "${BASH_SOURCE[0]}" = "$0" ]; then
  : "${GITHUB_SHA:?}" "${GH_REPO:?}" "${RUNNER_TEMP:?}"
  main "$@"
fi
