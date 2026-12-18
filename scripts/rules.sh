#!/usr/bin/env bash
set -uo pipefail

status=0
missed=0

amiss() {
  if [ -n "${GITHUB_ACTIONS:-}" ]; then
    printf '::error::%s\n' "$1"
  else
    printf 'x  %s\n' "$1"
  fi
  status=1
  missed=$((missed + 1))
}

went_well() {
  [ -n "${GITHUB_ACTIONS:-}" ] || printf 'ok %s\n' "$1"
}

looked_through() {
  case $2 in
    0) amiss "$1"; return 1 ;;
    1) return 0 ;;
    *) amiss "$3"; return 1 ;;
  esac
}

no_prose_blocks() {
  local found
  found=$(find crates/*/src app/src-tauri/src -name '*.rs' -print0 \
    | xargs -0 awk '
        FNR == 1 { run = 0 }
        /^[[:space:]]*\/\/\// { run = 0; next }
        /^[[:space:]]*\/\// && !/\/\/!|TODO|FIXME|SAFETY|noqa|https?:\/\// { run++; if (run == 4) print FILENAME ":" FNR; next }
        { run = 0 }')
  if [ -n "$found" ]; then
    printf '%s\n' "$found"
    amiss "four lines of comment is prose; that goes in planning/, not in the source"
  else
    went_well "no prose blocks in the code"
  fi
}

nothing_past_what_a_person_holds() {
  local measured kept skip test_modules now at was before
  measured=$(mktemp)
  skip='node_modules|/tests/|\.test\.|locales\.ts|glyphs\.ts|marks\.ts|model/mark\.rs'
  test_modules=$(grep -rhA1 '^#\[cfg(test)\]$' crates/*/src app/src-tauri/src --include='*.rs' \
    | grep -oE '#\[path = "[^"]+"\]' | grep -oE '"[^"]+"' | tr -d '"' | sort -u | paste -sd'|' -)
  if [ -n "$test_modules" ]; then
    skip="$skip|$test_modules"
  fi
  find crates/*/src app/src app/src-tauri/src packages/*/src \( -name '*.rs' -o -name '*.ts' -o -name '*.tsx' \) \
    | grep -vE "$skip" \
    | sort | tr '\n' '\0' | xargs -0r wc -l \
    | awk '$2 != "total" { print $1, $2 }' > "$measured"

  if [ ! -s "$measured" ]; then
    rm -f "$measured"
    amiss "no source file was found to measure, so the ceiling was never looked at"
    return
  fi

  kept=$(mktemp)
  tr -d '\015' < .github/oversized.txt > "$kept"

  before=$missed
  # One awk for every file: a process per file costs minutes on Windows. The list may be empty, so FILENAME tells the two apart.
  while IFS= read -r said; do
    amiss "$said"
  done < <(KEPT="$kept" awk '
    FILENAME == ENVIRON["KEPT"] { if (NF >= 2) was[$2] = $1; next }
    {
      now = $1 + 0
      at = $2
      if (!(at in was)) {
        if (now > 1500)
          print at " is " now " lines of code; 1500 is the ceiling. Split it along a seam, or say why it belongs in .github/oversized.txt"
      } else if (now > was[at] + 0) {
        print at " was already over the ceiling at " was[at] " lines and grew to " now ". What is above it only shrinks"
      } else if (now < was[at] + 0) {
        print at " is down to " now " lines from " was[at] ". Write that into .github/oversized.txt so it cannot grow back"
      }
    }' "$kept" "$measured")

  while read -r _ at; do
    if [ ! -f "$at" ]; then
      amiss "$at is in .github/oversized.txt and no longer exists; take the line out"
    fi
  done < "$kept"

  rm -f "$measured" "$kept"
  [ "$missed" != "$before" ] || went_well "no file grows past what a person can hold"
}

written_in_english() {
  local spanish='(tarea|fecha|limite|prioridad|filtro|titulo|etiqueta|nombre|usuario|archivo|carpeta|cuando|donde|hasta|desde|porque|aunque)'
  grep -rnE "\b(fn|let|const|struct|enum|type|mod|function|interface) +([A-Za-z_]*_)?$spanish(_|\b)" \
    crates/*/src app/src app/src-tauri/src packages/*/src --include='*.rs' --include='*.ts' --include='*.tsx'
  looked_through \
    "an identifier is in Spanish; what a person reads lives in locales/" $? \
    "the source could not be looked through for Spanish identifiers" \
    || return
  grep -rnE "\b$spanish *:" \
    crates/*/src app/src app/src-tauri/src packages/*/src --include='*.rs' --include='*.ts' --include='*.tsx' \
    | grep -v '"'
  looked_through \
    "a field is named in Spanish; what a person reads lives in locales/" $? \
    "the source could not be looked through for Spanish field names" \
    || return
  grep -rnE '^\s*//.*\b(que|porque|pero|aunque|cuando|donde|seg[uú]n|tambi[eé]n|aqu[ií]|ah[ií]|entonces)\b' \
    crates/*/src app/src app/src-tauri/src packages/*/src --include='*.rs' --include='*.ts' --include='*.tsx'
  looked_through \
    "a comment is in Spanish; code, comments and test names are English" $? \
    "the source could not be looked through for Spanish comments" \
    || return
  grep -rnE '(bail|anyhow|panic|expect|format)!?\(\s*"[^"]*\b(que|porque|pero|cuando|seg[uú]n|tambi[eé]n)\b' \
    crates/*/src app/src-tauri/src --include='*.rs' | grep -vE 'locales|_test'
  looked_through \
    "an error message is in Spanish; what a person reads lives in locales/" $? \
    "the source could not be looked through for Spanish error messages" \
    && went_well "code, comments and error messages in English"
}

nothing_the_window_cannot_translate() {
  grep -rnE 'println!\("[a-záéíóúñ]|bail!\("[a-záéíóúñ]' \
    crates/tisty-cli/src --include='*.rs'
  looked_through \
    "interface text belongs in locales/, not in the source" $? \
    "the command line could not be looked through for interface text" \
    && went_well "no interface strings hardcoded"
}

nothing_that_takes_the_window_down() {
  local test_modules looked found one
  local -a files
  test_modules=$(grep -rhA1 '^#\[cfg(test)\]$' crates/*/src --include='*.rs' \
    | grep -oE '#\[path = "[^"]+"\]' | grep -oE '"[^"]+"' | tr -d '"' | sort -u | paste -sd'|' -)
  looked=$(find crates/tisty-core/src crates/tisty-sync/src crates/tisty-carrier/src -name '*.rs' \
    | grep -vE "_tests?\.rs$|${test_modules:-^$}")
  if [ -z "$looked" ]; then
    amiss "the core and the round could not be looked through for what panics"
    return
  fi
  files=()
  while IFS= read -r one; do
    files+=("$one")
  done <<< "$looked"
  found=$(grep -nHE '\.unwrap\(\)|\.expect\(|panic!\(|unreachable!\(|todo!\(' "${files[@]}")
  case $? in
    0)
      printf '%s\n' "$found"
      amiss "the core and the round answer, they never stop: a panic reaches the window as a closed window"
      ;;
    1) went_well "nothing in the core or the round panics" ;;
    *) amiss "the core and the round could not be looked through for what panics" ;;
  esac
}

nothing_the_core_prints() {
  grep -rn 'println!\|eprintln!\|print!\|dbg!\|io::stdin\|io::stdout\|io::stderr' \
    crates/tisty-core/src --include='*.rs'
  looked_through \
    "tisty-core must not print: the GUI inherits it as garbage" $? \
    "tisty-core could not be looked through for what it prints" \
    && went_well "the core produces no terminal output"
}

every_spawn_pins_its_language() {
  local one said bad=0
  local -a files
  if [ ! -d crates/tisty-cli/tests ]; then
    amiss "crates/tisty-cli/tests is not here, so no spawned binary was looked at"
    return
  fi
  files=()
  while IFS= read -r one; do
    files+=("$one")
  done < <(grep -ral 'CARGO_BIN_EXE_tisty' crates/tisty-cli/tests)
  # A pin counts within the nine lines after any spawn, as grep -A9 would show them.
  if [ "${#files[@]}" -gt 0 ]; then
    while IFS= read -r said; do
      amiss "$said"
      bad=1
    done < <(awk '
      function settle() {
        if (file != "" && spawns != pinned)
          print file " spawns the binary " spawns " time(s) and pins the language " pinned
      }
      FNR == 1 { settle(); file = FILENAME; spawns = 0; pinned = 0; reach = 0 }
      index($0, "Command::new(env!(\"CARGO_BIN_EXE_tisty\"))") { spawns++; reach = FNR + 9 }
      FNR <= reach && /env_clear\(\)|env_remove\("LC_ALL"\)/ { pinned++ }
      END { settle() }' "${files[@]}")
  fi
  [ "$bad" = 1 ] || went_well "every spawned binary has its language pinned"
}

spanish_a_person_reads_is_neutral() {
  local words=.github/not-this-spanish.txt emoji_search_synonyms=marks.ts
  local docs=() one
  if [ ! -r "$words" ]; then
    amiss "$words is not here, so nobody looked at the Spanish a person reads"
    return
  fi
  while IFS= read -r -d '' one; do docs+=("$one"); done < <(
    find . \( \( -path './.*' ! -path ./.github ! -path './.github/*' \) \
      -o -name target -o -name node_modules -o -name mutants.out -o -name tests -o -name fixtures \) -prune \
      -o -name '*.md' -print0
  )
  grep -rnIiEf "$words" app/src app/src-tauri/src crates packages "${docs[@]}" \
    --include='*.ts' --include='*.tsx' --include='*.json' --include='*.rs' --include='*.toml' --include='*.md' \
    --exclude="$emoji_search_synonyms" --exclude='*_test.rs' --exclude-dir=tests --exclude-dir=fixtures \
    --exclude-dir=target --exclude-dir=node_modules --exclude-dir=dist
  looked_through "the Spanish a person reads says vos or speaks as in Spain; it is neutral, with tú" $? \
    "the Spanish a person reads could not be looked through" \
    && went_well "the Spanish a person reads is neutral"
}

both_languages_carry_the_same_documents() {
  local pair one mark a b bad=0
  for pair in "app/src-tauri/resources/guide/en/guide.md app/src-tauri/resources/guide/es/guia.md"; do
    set -- $pair
    for one in "$1" "$2"; do
      if [ ! -f "$one" ]; then
        amiss "$one is not here, so its other language was not compared"
        bad=1
        continue 2
      fi
    done
    for mark in '^#' '```' '^|'; do
      a=$(grep -c -- "$mark" "$1")
      b=$(grep -c -- "$mark" "$2")
      [ "$a" = "$b" ] || { amiss "$1 and $2 differ in '$mark': $a vs $b"; bad=1; }
    done
  done
  [ "$bad" = 1 ] || went_well "both languages carry the same documents"
}

# Only the type and the factory may name a way of syncing, so no match on it can grow back.
modes_named_outside() {
  local test_modules found naming
  naming='(^|[^[:alnum:]_])Sync[[:space:]]*::[[:space:]]*[A-Z{*]|(^|[^[:alnum:]_])Sync[[:space:]]+as[[:space:]]'
  naming="$naming|impl[[:space:]]*(<[^>]*>[[:space:]]*)?([A-Za-z_]+::)*Sync[[:space:]]*[{<]|for[[:space:]]+([A-Za-z_]+::)*Sync[[:space:]]*[{<]"
  naming="$naming|=[[:space:]]*([A-Za-z_]+::)*Sync[[:space:]]*;"
  test_modules=$(grep -rA1 '^#\[cfg(test)\]$' "$@" --include='*.rs' \
    | sed -nE 's/^(.*)\/[^/]*\.rs-#\[path = "([^"]+)"\]$/\1\/\2/p' | sort -u)
  found=$(grep -rnE "$naming" "$@" --include='*.rs')
  case $? in 0 | 1) ;; *) return 2 ;; esac
  [ -n "$found" ] || return 0
  NAMES="$test_modules" awk '
    BEGIN { count = split(ENVIRON["NAMES"], list, "\n"); for (i = 1; i <= count; i++) skip[list[i]] = 1 }
    {
      file = $0
      sub(/:[0-9]+:.*/, "", file)
      parts = split(file, at, "/")
      base = at[parts]
      if (file ~ /(^|\/)tests\// || base ~ /_tests?\.rs$/ || (file in skip)) next
      if (file == "crates/tisty-core/src/config.rs" || file == "crates/tisty-carrier/src/lib.rs") next
      print
    }' <<< "$found"
}

the_way_of_syncing_is_named_once() {
  local found
  found=$(modes_named_outside crates app/src-tauri/src)
  case $? in
    0) ;;
    *) amiss "the sources could not be looked through for a way of syncing named outside its place"; return ;;
  esac
  if [ -n "$found" ]; then
    printf '%s\n' "$found"
    amiss "a way of syncing is named only in config.rs and in chosen(): ask the carrier, or add a method to Sync"
  else
    went_well "the way of syncing is named only where it is chosen"
  fi
}

the_rule_on_the_way_of_syncing_can_fail() {
  local room out broke allowed
  room=$(mktemp -d)
  mkdir -p "$room/crates/other/src" "$room/crates/tisty-carrier/src"
  printf '%s\n' 'fn f(s: Sync) { match s { Sync::Folder(_) => {}, _ => {} } }' \
    '#[cfg(test)]' '#[path = "checks.rs"]' 'mod checks;' > "$room/crates/other/src/lib.rs"
  printf '%s\n' 'fn g(s: Sync) { match s { Sync::Folder(_) => {}, _ => {} } }' > "$room/crates/other/src/checks.rs"
  printf '%s\n' 'impl<T> Sync { }' 'impl crate::config::Sync { }' 'impl Trait for tisty_core::config::Sync { }' \
    'use tisty_core::config::Sync as Way;' 'use tisty_core::config::Sync::*;' 'type Way = tisty_core::config::Sync;' \
    'use tisty_core::config::Sync::{Folder, Local};' > "$room/crates/other/src/forms.rs"
  printf '%s\n' 'unsafe impl Sync for Cell {}' 'unsafe impl<T: Send> Sync for Holder<T> {}' \
    'fn f<T: Send + Sync>() {}' 'type Shared = Arc<dyn Carrier + Send + Sync>;' 'impl<T: Sync> Wrapper<T> {}' \
    'trait Carrier: Send + std::marker::Sync {}' > "$room/crates/other/src/standard.rs"
  printf '%s\n' 'fn f(s: Sync) { match s { Sync::Folder(_) => {}, _ => {} } }' > "$room/crates/tisty-carrier/src/lib.rs"
  out=$(cd "$room" && modes_named_outside crates)
  rm -rf "$room"
  broke=$(grep -cE 'crates/other/src/(lib|forms)\.rs' <<< "$out")
  allowed=$(grep -cE 'crates/(other/src/(checks|standard)|tisty-carrier/src/lib)\.rs' <<< "$out")
  if [ "$broke" != 8 ] || [ "$allowed" != 0 ]; then
    amiss "the rule on the way of syncing no longer tells what breaks it from a test, the standard Sync or the factory"
  else
    went_well "the rule on the way of syncing fails on a match outside the factory"
  fi
}

# Each line of a Rust file that asks which system it runs on, as: file line.
# A cfg_attr is judged by its condition alone, so windows_subsystem in main.rs asks nothing.
system_asked_in() {
  find "$@" \( -name target -o -name node_modules \) -prune -o -name '*.rs' -print0 \
    | xargs -0r awk '
        function names(expr) {
          gsub(/"[^"]*"/, "", expr)
          return expr ~ /(^|[^A-Za-z0-9_])(windows|unix|target_os|target_family|target_vendor)([^A-Za-z0-9_]|$)/
        }
        function asks(expr, attr,   i, c, d, cut, body) {
          if (attr) {
            d = 0; cut = length(expr)
            for (i = 1; i <= length(expr); i++) {
              c = substr(expr, i, 1)
              if (c == "(") d++
              else if (c == ")") d--
              else if (c == "," && d == 0) { cut = i - 1; break }
            }
            body = substr(expr, cut + 2)
            if (body ~ /(^|[^A-Za-z0-9_])cfg[[:space:]]*\(/ && names(body)) return 1
            expr = substr(expr, 1, cut)
          }
          return names(expr)
        }
        function walk(text,   i, c) {
          for (i = 1; i <= length(text); i++) {
            c = substr(text, i, 1)
            if (quoted) { if (c == "\\") i++; else if (c == "\"") quoted = 0; buf = buf c; continue }
            if (c == "\"") quoted = 1
            else if (c == "(") depth++
            else if (c == ")" && --depth == 0) {
              if (asks(buf, attr) && !(began in counted)) { counted[began] = 1; print FILENAME, began }
              collecting = 0
              return substr(text, i + 1)
            }
            buf = buf c
          }
          buf = buf " "
          return ""
        }
        FNR == 1 { collecting = 0; split("", counted) }
        {
          rest = $0
          if (collecting) rest = walk(rest)
          else if (rest ~ /^[[:space:]]*\/\//) next
          while (!collecting && match(rest, /(^|[^A-Za-z0-9_])cfg(_attr|!)?[[:space:]]*\(/)) {
            attr = index(substr(rest, RSTART, RLENGTH), "cfg_attr") > 0
            rest = substr(rest, RSTART + RLENGTH)
            collecting = 1; depth = 1; quoted = 0; buf = ""; began = FNR
            rest = walk(rest)
          }
        }'
}

# Each module or include! a Rust file reads from another file, as: file read tested, where tested says it sits under `#[cfg(test)]`.
modules_read_in() {
  find "$@" \( -name target -o -name node_modules \) -prune -o -name '*.rs' -print0     | xargs -0r awk '
        function plain(at,   n, i, part, kept, out) {
          n = split(at, part, "/"); kept = 0
          for (i = 1; i <= n; i++) {
            if (part[i] == "." || part[i] == "") continue
            if (part[i] == ".." && kept > 0 && stack[kept] != "..") kept--
            else stack[++kept] = part[i]
          }
          out = stack[1]
          for (i = 2; i <= kept; i++) out = out "/" stack[i]
          return out
        }
        FNR == 1 {
          tested = 0; pathed = ""
          dir = FILENAME; sub(/[^\/]*$/, "", dir)
          own = dir
          if (FILENAME !~ /(^|\/)(mod|lib|main)\.rs$/) { stem = FILENAME; sub(/^.*\//, "", stem); sub(/\.rs$/, "", stem); own = dir stem "/" }
        }
        /^[[:space:]]*#\[cfg\((all\([[:space:]]*)?test[[:space:]]*[,)]/ { tested = 1; next }
        match($0, /^[[:space:]]*include!\([[:space:]]*"[^"]+"/) {
          at = substr($0, RSTART, RLENGTH); sub(/^[^"]*"/, "", at); sub(/"$/, "", at)
          print FILENAME, plain(dir at), 0
          next
        }
        match($0, /^[[:space:]]*#\[path[[:space:]]*=[[:space:]]*"[^"]+"\]/) {
          pathed = substr($0, RSTART, RLENGTH); sub(/^[^"]*"/, "", pathed); sub(/".*$/, "", pathed)
          next
        }
        /^[[:space:]]*(#\[|\/\/)/ { next }
        match($0, /^[[:space:]]*(pub(\([a-z]+\))?[[:space:]]+)?mod[[:space:]]+[A-Za-z_][A-Za-z0-9_]*;/) {
          name = substr($0, RSTART, RLENGTH); sub(/;$/, "", name); sub(/^.*[[:space:]]/, "", name)
          print FILENAME, plain(pathed != "" ? dir pathed : own name ".rs"), tested
        }
        { tested = 0; pathed = "" }'
}

# Each file that is a test: read under `#[cfg(test)]` or `#[cfg(all(test, ..))]`, or from a file that is one.
test_files_in() {
  modules_read_in "$@" | awk '
    { from[NR] = $1; to[NR] = $2; if ($3) test[$2] = 1 }
    END {
      do {
        grew = 0
        for (i = 1; i <= NR; i++) if ((from[i] in test) && !(to[i] in test)) { test[to[i]] = 1; grew = 1 }
      } while (grew)
      for (at in test) print at
    }'
}

# What each line that asks is, as: kind file line. A test keeps a cap, a dispatch declares the folders, the rest is code.
system_asked_where() {
  awk '
    FILENAME == ARGV[1] { tested[$0] = 1; next }
    {
      kind = "code"
      if (($1 in tested) || $1 ~ /(^|\/)tests\//) kind = "test"
      else if ($1 ~ /(^|\/)platform\/mod\.rs$/ || $1 == "crates/tisty-platform/src/lib.rs") kind = "dispatch"
      print kind, $1, $2
    }' "$1" "$2"
}

# A dispatch asks only to declare a folder: a `#[cfg(..)]` over a `mod` that stays inside platform/, or over a `compile_error!`.
undeclared_in() {
  awk -v asks=" $2 " '
    function wrong(at) { print FILENAME ":" at }
    function declares(text) {
      if (text ~ /#\[path[^]]*\.\./) return 0
      sub(/^[[:space:]]*(#\[[^]]*\][[:space:]]*)*/, "", text)
      return text ~ /^(pub(\([a-z]+\))?[[:space:]]+)?mod[[:space:]]+[A-Za-z_][A-Za-z0-9_]*;/ || text ~ /^compile_error!/
    }
    index(asks, " " FNR " ") {
      if (pending) wrong(pending)
      pending = 0
      if (match($0, /^[[:space:]]*#\[cfg\([^]]*\)\][[:space:]]*/)) {
        if (substr($0, RLENGTH + 1) == "") pending = FNR
        else if (!declares(substr($0, RLENGTH + 1))) wrong(FNR)
      } else wrong(FNR)
      next
    }
    pending && /^[[:space:]]*#\[/ && !/^[[:space:]]*#\[path[^]]*\.\./ { next }
    pending {
      if (!declares($0)) wrong(pending)
      pending = 0
    }
    END { if (pending) wrong(pending) }' "$1"
}

system_asked_against() {
  awk '
    function lines(n) { return n (n == 1 ? " line" : " lines") }
    FILENAME == ARGV[1] { if ($0 !~ /^#/ && NF >= 2) was[$2] = $1; next }
    {
      seen[$2] = 1
      if (!($2 in was))
        print $2 " is a test that asks which system it runs on in " lines($1) "; write its count into .github/system-cfg.txt, or ask through platform::Current"
      else if ($1 + 0 > was[$2] + 0)
        print $2 " asked which system it runs on in " lines(was[$2]) " and now in " $1 ". That count only comes down"
      else if ($1 + 0 < was[$2] + 0)
        print $2 " is down to " lines($1) " that ask which system it runs on, from " was[$2] ". Write that into .github/system-cfg.txt so it cannot grow back"
    }
    END {
      for (at in was) {
        if (at in seen) continue
        if ((getline line < at) < 0) print at " is in .github/system-cfg.txt and no longer exists; take the line out"
        else print at " no longer asks which system it runs on; take its line out of .github/system-cfg.txt"
        close(at)
      }
    }' "$1" "$2"
}

# Everything wrong with where the system is asked under the given folders, one line each, read from where it runs.
system_asked_wrongly() {
  local room tested asked kept measured file
  room=$(mktemp -d)
  tested=$room/tested asked=$room/asked kept=$room/kept measured=$room/measured
  if [ ! -r .github/system-cfg.txt ]; then
    rm -rf "$room"
    echo ".github/system-cfg.txt is not here, so no test was held to its cap on asking which system it runs on"
    return
  fi
  test_files_in "$@" | sort -u > "$tested"
  system_asked_in "$@" > "$room/lines"
  if [ ! -s "$room/lines" ]; then
    rm -rf "$room"
    echo "no Rust file was found asking which system it runs on, so not even the dispatch was looked at"
    return
  fi
  system_asked_where "$tested" "$room/lines" > "$asked"
  awk '$1 == "code" { print $2 " asks which system it runs on at line " $3 "; only the dispatch in platform/ asks that, and the rest reaches it through platform::Current" }' "$asked"
  awk '$1 == "dispatch" { at[$2] = at[$2] " " $3 } END { for (f in at) print f, at[f] }' "$asked" \
    | while read -r file lines; do
        undeclared_in "$file" "$lines" | sed 's|$| asks which system it runs on without declaring a folder; a dispatch asks only over a `mod` inside platform/ or a `compile_error!`|'
      done
  tr -d '\015' < .github/system-cfg.txt > "$kept"
  awk '$0 !~ /^#/ && NF >= 2 { print $2 }' "$kept" | while read -r file; do
    if [ -f "$file" ] && ! grep -qxF "$file" "$tested" && [[ $file != tests/* && $file != */tests/* ]]; then
      echo "$file"
    fi
  done > "$room/strays"
  sed 's/$/ is in .github\/system-cfg.txt and is not a test; a cap is kept only for tests/' "$room/strays"
  awk 'FILENAME == ARGV[1] { stray[$0] = 1; next } !($2 in stray)' "$room/strays" "$kept" > "$room/capped"
  awk '$1 == "test" { n[$2]++ } END { for (f in n) print n[f], f }' "$asked" > "$measured"
  system_asked_against "$room/capped" "$measured"
  rm -rf "$room"
}

the_system_is_asked_only_where_kept() {
  local before
  before=$missed
  while IFS= read -r said; do
    amiss "$said"
  done < <(system_asked_wrongly crates app/src-tauri fuzz | sort)
  [ "$missed" != "$before" ] || went_well "only the dispatch in platform/ asks which system it runs on, and no test asks it more than it did"
}

the_rule_on_asking_the_system_can_fail() {
  local room out want said
  room=$(mktemp -d)
  mkdir -p "$room/crates/x/src" "$room/crates/y/src/platform" "$room/crates/y/tests" "$room/.github"
  printf '%s\n' '#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]' '#[cfg(test)]' \
    '#[cfg(feature = "testing")]' '#[cfg(debug_assertions)]' '#[cfg(windows)]' 'let x = cfg!(target_os = "macos");' \
    '#[cfg(any(windows, test))]' '#[cfg_attr(' '    windows,' '    ignore = "a link (or two)"' ')]' '// #[cfg(unix)]' \
    '#[cfg_attr(test, doc = "unix")]' '#[cfg_attr(feature = "x", cfg(unix))]' '#[cfg(all(unix, not(target_os = "macos")))] #[cfg(windows)]' \
    'let windows = my_cfg(unix);' > "$room/crates/x/src/lib.rs"
  printf '%s\n' '#[cfg(unix)]' > "$room/crates/x/src/lib_test.rs"
  printf '%s\n' '#[cfg(unix)]' > "$room/crates/x/src/other.rs"
  printf '%s\n' '#[cfg(test)]' > "$room/crates/x/src/quiet.rs"
  out=$(cd "$room" && system_asked_in crates | awk '{ n[$1]++ } END { for (f in n) print n[f], f }' | sort)
  want=$(printf '%s\n' '1 crates/x/src/lib_test.rs' '1 crates/x/src/other.rs' '6 crates/x/src/lib.rs' | sort)
  if [ "$out" != "$want" ]; then
    rm -rf "$room"
    amiss "the rule on asking the system no longer counts what asks it, and only that"
    return
  fi
  printf '%s\n' '# a note' '5 crates/x/src/lib.rs' '2 crates/x/src/other.rs' '1 crates/x/src/quiet.rs' \
    '1 crates/x/src/gone.rs' > "$room/kept"
  printf '%s\n' "$out" > "$room/measured"
  said=$(cd "$room" && system_asked_against kept measured)
  if [ "$(grep -c . <<< "$said")" != 5 ] \
    || ! grep -q 'lib_test.rs is a test' <<< "$said" || ! grep -q 'lib.rs asked .* in 5 lines and now in 6' <<< "$said" \
    || ! grep -q 'other.rs is down to 1' <<< "$said" || ! grep -q 'quiet.rs no longer asks' <<< "$said" \
    || ! grep -q 'gone.rs is in .* no longer exists' <<< "$said"; then
    rm -rf "$room"
    amiss "the rule on asking the system no longer fails on a new, grown, shrunk, quiet or gone test"
    return
  fi
  rm -f "$room"/crates/x/src/*
  printf '%s\n' '#[cfg(test)]' '#[path = "finding.rs"]' 'mod tests;' '#[cfg(test)]' '/// what it sees' 'mod seen;' \
    '#[cfg(all(test, feature = "y"))]' '#[path = "./deep/../deep.rs"]' 'mod deep;' > "$room/crates/x/src/lib.rs"
  printf '%s\n' '#[cfg(unix)]' 'include!("cases.rs");' > "$room/crates/x/src/finding.rs"
  printf '%s\n' '#[cfg(unix)]' > "$room/crates/x/src/cases.rs"
  printf '%s\n' '#[cfg(unix)]' > "$room/crates/x/src/deep.rs"
  printf '%s\n' '#[cfg(windows)]' > "$room/crates/x/src/seen.rs"
  printf '%s\n' 'let a = cfg!(windows);' > "$room/crates/x/src/code.rs"
  printf '%s\n' '#[cfg(unix)]' > "$room/crates/y/tests/flow.rs"
  printf '%s\n' '#[cfg(target_os = "windows")]' '#[path = "windows/mod.rs"]' 'mod system;' '#[cfg(unix)]' 'pub(crate) mod unix;' \
    '#[cfg(not(any(windows, unix)))]' 'compile_error!("no system");' '#[cfg(windows)]' 'pub use system::One;' \
    'const B: bool = cfg!(unix);' '#[cfg(windows)] mod one;' '#[cfg(unix)]' '#[path = "../out.rs"]' 'mod out;' > "$room/crates/y/src/platform/mod.rs"
  printf '%s\n' '1 crates/x/src/finding.rs' '1 crates/x/src/seen.rs' '1 crates/y/tests/flow.rs' '1 crates/x/src/code.rs' \
    '1 crates/x/src/cases.rs' '1 crates/x/src/deep.rs' > "$room/.github/system-cfg.txt"
  said=$(cd "$room" && system_asked_wrongly crates)
  rm -rf "$room"
  if [ "$(grep -c . <<< "$said")" != 5 ] \
    || ! grep -q '^crates/x/src/code.rs asks .* at line 1;' <<< "$said" \
    || ! grep -q '^crates/x/src/code.rs is in .* not a test' <<< "$said" \
    || ! grep -q '^crates/y/src/platform/mod.rs:8 asks .* without declaring' <<< "$said" \
    || ! grep -q '^crates/y/src/platform/mod.rs:10 asks .* without declaring' <<< "$said" \
    || ! grep -q '^crates/y/src/platform/mod.rs:12 asks .* without declaring' <<< "$said"; then
    amiss "the rule on asking the system no longer fails on code that asks, a dispatch that asks past its folders, or a cap kept for code"
  else
    went_well "the rule on asking the system fails on code that asks, a dispatch past its folders, a cap kept for code, and a test that grew"
  fi
}

# Each module a file names, after `from`, a bare `import` or `import(`, as: file line module.
named_modules() {
  grep -rnoE "(from|import)[[:space:]]*\(?[[:space:]]*['\"][^'\"]+['\"]" "$@" \
    --include='*.ts' --include='*.tsx' \
    | sed -E "s/^([^:]+):([0-9]+):.*['\"]([^'\"]+)['\"]$/\1 \2 \3/"
}

# A package is meant for other apps too, so it reaches nothing of Tisty's and is entered only by its doors.
keeps_to_itself() {
  local name=$1 said=$2 doors=$3 host=${4:-} root=packages/$1/src named out declared one front
  IFS= read -r -d '' front
  declared=$(awk -v self="$name" '{
      while (match($0, /"tisty-[a-z-]+"/)) {
        one = substr($0, RSTART + 1, RLENGTH - 2)
        if (one != self) printf "%s ", one
        $0 = substr($0, RSTART + RLENGTH)
      }
    }' "packages/$name/package.json")
  named=$(awk -v root="$root/" 'index($1, root) == 1' <<< "$front")
  [ -n "$named" ] || { amiss "$said could not be looked through for what it reaches"; return; }
  # A relative path may climb only as far as the folders the file sits in below src/.
  out=$(awk -v root="$root/" -v host="$host" '
    $3 ~ /^@tauri-apps\// { if ($1 != host) print; next }
    $3 ~ /^\.\.\// {
      folders = substr($1, length(root) + 1)
      depth = gsub("/", "/", folders)
      spec = $3
      ups = 0
      while (substr(spec, 1, 3) == "../") { ups++; spec = substr(spec, 4) }
      if (ups > depth) print
    }' <<< "$named")
  if [ -n "$out" ]; then
    printf '%s\n' "$out"
    amiss "$said reaches into the app; it takes what it needs from whoever holds it"
    return
  fi
  # What a package does not declare may be what is built on it, and a viewer would end up installing the editor.
  out=$(awk -v mine=" $name $declared" '
    $3 ~ /^tisty-/ { split($3, at, "/"); if (index(mine, " " at[1] " ") == 0) print }' <<< "$named")
  if [ -n "$out" ]; then
    printf '%s\n' "$out"
    amiss "$said takes a package it does not declare"
    return
  fi
  for one in $declared; do
    if grep -q "\"$name\"" "packages/$one/package.json"; then
      amiss "$said and $one take each other"
      return
    fi
  done
  out=$(awk -v name="$name" -v doors=" $doors " -v root="$root/" '
    index($1, root) != 1 && ($3 == name || index($3, name "/") == 1) && index(doors, " " $3 " ") == 0' <<< "$front")
  if [ -n "$out" ]; then
    printf '%s\n' "$out"
    amiss "$said is entered other than by $doors"
    return
  fi
  went_well "$said and whoever uses it meet only at its doors"
}

the_packages_keep_to_themselves() {
  local front
  front=$(named_modules app/src packages/*/src)
  if [ $? -ge 2 ]; then
    amiss "the app and its packages could not be looked through for what they reach"
    return
  fi
  keeps_to_itself tisty-diagrams "the diagram studio" "tisty-diagrams/macKeys tisty-diagrams/read tisty-diagrams/studio" <<< "$front"
  keeps_to_itself tisty-editor "the sheet" "tisty-editor/read tisty-editor/edit tisty-editor/tokens.css tisty-editor/side.css" <<< "$front"
  keeps_to_itself tisty-sheet "the drawing of the sheet" "tisty-sheet tisty-sheet/glyphs tisty-sheet/lively tisty-sheet/tokens.css tisty-sheet/page.css tisty-sheet/callouts.css tisty-sheet/code.css tisty-sheet/diagrams.css tisty-sheet/tables.css" <<< "$front"
  keeps_to_itself tisty-light-viewer "the light viewer" "" "packages/tisty-light-viewer/src/host.ts" <<< "$front"
  keeps_to_itself tisty-platform "what each system does its own way" "tisty-platform" <<< "$front"
  keeps_to_itself tisty-api "the public types of the plugin API" "tisty-api" <<< "$front"
}

# Two frameworks in one bundle would cost the viewer the speed it exists for, and the app a second runtime.
the_light_viewer_stays_apart() {
  local named out
  named=$(named_modules packages/tisty-light-viewer/src)
  out=$(awk '$3 ~ /^(react|react-dom)(\/|$)/' <<< "$named")
  if [ -n "$out" ]; then
    printf '%s\n' "$out"
    amiss "the light viewer takes React"
    return
  fi
  named=$(named_modules app/src packages/tisty-diagrams/src packages/tisty-editor/src packages/tisty-sheet/src)
  out=$(awk '$3 ~ /^(solid-js|@solidjs\/)/' <<< "$named")
  if [ -n "$out" ]; then
    printf '%s\n' "$out"
    amiss "Solid reached past the light viewer"
    return
  fi
  went_well "the light viewer has no React, and only it has Solid"
}

# Each of these lists passes over a package it does not name, with nothing to say so.
every_package_is_looked_at() {
  local at name file wanted typed typed_src typed_tests sought="" out
  for at in packages/*/package.json; do
    name=${at%/package.json}
    name=${name##*/}
    typed=app/tsconfig.json typed_src="\.\./packages/$name/src" typed_tests="\.\./packages/$name/tests"
    if [ -f "packages/$name/tsconfig.json" ]; then
      typed=packages/$name/tsconfig.json typed_src='"src"' typed_tests='"tests"'
    fi
    while IFS='|' read -r file wanted; do
      sought+="$file|$wanted|$name"$'\n'
    done <<LISTS
app/package.json|"lint":.*\.\./(packages/)?$name
app/package.json|"format":.*\.\./(packages/)?$name
$typed|$typed_src
$typed|$typed_tests
.github/workflows/ci.yml|sonar\.sources=.*packages/$name/src
.github/workflows/ci.yml|sonar\.tests=.*packages/$name/tests
.github/workflows/mutants-sweep.yml|package: \[.*$name
scripts/rules.sh|^  keeps_to_itself $name
LISTS
  done
  out=$(awk -F'|' '
    NF { n++; file[n] = $1; wanted[n] = $2; name[n] = $3 }
    END {
      for (i = 1; i <= n; i++) {
        f = file[i]
        if (!(f in lines)) {
          lines[f] = 0
          while ((getline line < f) > 0) text[f, ++lines[f]] = line
          close(f)
        }
        found = 0
        for (j = 1; j <= lines[f] && !found; j++) found = text[f, j] ~ wanted[i]
        if (!found) print f " does not name " name[i]
      }
    }' <<< "$sought")
  if [ -n "$out" ]; then
    printf '%s\n' "$out"
    amiss "a package is missing from a list that would pass over it"
  else
    went_well "every package is linted, typed, measured and kept to itself"
  fi
}

the_app_holds_the_versions() {
  if ! command -v node > /dev/null; then
    went_well "node is not here, so the versions the packages take from the app were not looked at"
    return
  fi
  if node scripts/app-versions.mjs; then
    went_well "what the packages take from the app, the app declares"
  else
    amiss "a version the packages take from the app is missing or has drifted"
  fi
}

# The contracts: what is kept is what their YAML says, and their cases hold.
few_earlier_releases_are_met() {
  if ! command -v node > /dev/null; then
    went_well "node is not here, so the earlier releases were not looked at"
    return
  fi
  if node scripts/earlier-releases.mjs check && node --test scripts/earlier-releases.test.mjs > /dev/null; then
    went_well "the earlier releases that are met stay within their maximums"
  else
    amiss "the list in .github/earlier-releases.json goes past what it may hold"
  fi
}

the_posts_can_go_out() {
  if ! command -v node > /dev/null; then
    went_well "node is not here, so the posts were not looked at"
    return
  fi
  if node --test scripts/posts.test.mjs > /dev/null; then
    went_well "every post in docs/posts.json can go out to X and Bluesky"
  else
    amiss "a post in docs/posts.json would not go out, or its check does not do what its tests say"
  fi
}

the_winget_listing_holds() {
  if ! command -v node > /dev/null; then
    went_well "node is not here, so the winget listing was not looked at"
    return
  fi
  if node --test scripts/winget.test.mjs > /dev/null; then
    went_well "the winget listing in .github/winget stamps into manifests winget-pkgs takes"
  else
    amiss "the winget listing in .github/winget would not stamp, or breaks a limit of winget-pkgs"
  fi
}

the_commit_check_holds() {
  if ! command -v node > /dev/null; then
    went_well "node is not here, so the commit check was not looked at"
    return
  fi
  if node --test scripts/commits.test.mjs > /dev/null; then
    went_well "the commit check does what its tests say"
  else
    amiss "scripts/commits.sh does not do what scripts/commits.test.mjs says"
  fi
}

the_leftover_check_holds() {
  if ! command -v node > /dev/null; then
    went_well "node is not here, so the leftover-stores check was not looked at"
    return
  fi
  if node --test scripts/leftover-stores.test.mjs > /dev/null; then
    went_well "the leftover-stores check does what its tests say"
  else
    amiss "scripts/leftover-stores.mjs does not do what scripts/leftover-stores.test.mjs says"
  fi
}

every_package_says_its_licence() {
  if ! command -v node > /dev/null; then
    went_well "node is not here, so the licences were not looked at"
    return
  fi
  local missing
  if ! node --test scripts/licences-declared.test.mjs > /dev/null; then
    amiss "the check on licences does not do what its tests say"
  elif missing=$(node scripts/licences-declared.mjs 2>&1); then
    went_well "every package and crate says its licence"
  else
    amiss "these do not say their licence, or could not be read: $missing"
  fi
}

the_contracts_hold() {
  if ! command -v node > /dev/null; then
    went_well "node is not here, so the contracts were not looked at"
    return
  fi
  if [ ! -d node_modules/js-yaml ]; then
    went_well "node_modules is not here, so the contracts were not looked at"
    return
  fi
  if node contracts/generate.mjs --check && node --test contracts/dist/typescript/cases.test.js contracts/dist/typescript/vectors.test.js scripts/contract-release.test.mjs > /dev/null; then
    went_well "the contracts hold"
  else
    amiss "the contracts do not hold; run node contracts/generate.mjs and node --test contracts/dist/typescript/cases.test.js"
  fi
}

the_floating_promises_check_holds() {
  if ! command -v node > /dev/null; then
    went_well "node is not here, so the check on floating promises was not looked at"
    return
  fi
  if [ ! -d node_modules/typescript-api ]; then
    went_well "node_modules is not here, so the check on floating promises was not looked at"
    return
  fi
  if node --test scripts/promises.test.mjs > /dev/null; then
    went_well "the check on floating promises does what its tests say"
  else
    amiss "the check on floating promises does not do what its tests say"
  fi
}

the_check_runs_what_ci_runs() {
  if ! command -v node > /dev/null; then
    went_well "node is not here, so the local check was not held against CI"
    return
  fi
  if [ ! -d node_modules/js-yaml ]; then
    went_well "node_modules is not here, so the local check was not held against CI"
    return
  fi
  local missing
  if ! node --test scripts/check-runs-ci.test.mjs > /dev/null; then
    amiss "the check on what CI runs does not do what its tests say"
  elif missing=$(node scripts/check-runs-ci.mjs 2>&1); then
    went_well "npm run check runs every step of CI's frontend job"
  else
    printf '%s\n' "$missing"
    amiss "npm run check skips these steps of CI's frontend job; add them to scripts/check-steps.mjs"
  fi
}

no_token_kept_in_the_tree() {
  local token='ya29\.[A-Za-z0-9_-]{20,}|1//0[A-Za-z0-9_-]{20,}|GOCSPX-[A-Za-z0-9_-]{20,}|sl\.[A-Za-z0-9_-]{40,}|eyJ[A-Za-z0-9_-]{10,}\.eyJ[A-Za-z0-9_-]{10,}'
  grep -rnIE "$token" crates app/src app/src-tauri/src packages scripts .github docs     --exclude='*.lock' --exclude='telling.rs' --exclude-dir=target --exclude-dir=node_modules
  looked_through     "a provider's token or secret is in the tree; fakes make their own, and real ones live in the keychain" $?     "the tree could not be looked through for tokens"     && went_well "no provider token or secret is kept in the tree"
}

the_mentions_check_holds() {
  if ! command -v node > /dev/null; then
    went_well "node is not here, so the mentions check was not looked at"
    return
  fi
  if node --test scripts/mentions.test.mjs > /dev/null; then
    went_well "the mentions check does what its tests say"
  else
    amiss "scripts/mentions.mjs does not do what scripts/mentions.test.mjs says"
  fi
}

the_cache_sweep_holds() {
  local py
  py=$(command -v python3 || command -v python || true)
  if [ -z "$py" ]; then
    went_well "python is not here, so the cache sweep was not looked at"
    return
  fi
  if "$py" -m unittest scripts/generations_test.py > /dev/null 2>&1; then
    went_well "the cache sweep does what its tests say"
  else
    amiss "scripts/generations.py does not do what scripts/generations_test.py says"
  fi
}

the_ci_scope_holds() {
  local py
  py=$(command -v python3 || command -v python || true)
  if [ -z "$py" ]; then
    went_well "python is not here, so the CI scope classifier was not looked at"
    return
  fi
  if "$py" -m unittest scripts/ci_scope_test.py > /dev/null 2>&1; then
    went_well "the CI scope classifier does what its tests say"
  else
    amiss "scripts/ci_scope.py does not do what scripts/ci_scope_test.py says"
  fi
}

the_tested_gate_holds() {
  if ! command -v jq > /dev/null; then
    went_well "jq is not here, so the release's tested gate was not looked at"
    return
  fi
  if bash .github/actions/tested/tested.test.sh > /dev/null 2>&1; then
    went_well "the release's tested gate does what its tests say"
  else
    amiss ".github/actions/tested/tested.sh does not do what tested.test.sh says"
  fi
}

# With --touched, only the rules that read a kind of path the commit touches run; a path of no kind runs them all, as CI does.
touched=" other "
everything=yes
case ${1:-} in
  "") ;;
  --touched)
    everything=
    [ -r "${2:-}" ] || { echo "usage: rules.sh [--touched <file listing one path per line>]"; exit 2; }
    touched=" "
    while IFS= read -r path || [ -n "$path" ]; do
      case $path in
        scripts/commits.sh | scripts/commits.test.mjs | hooks/*) touched+="commits other " ;;
        scripts/mentions.mjs | scripts/mentions.test.mjs) touched+="mentions other " ;;
        scripts/generations.py | scripts/generations_test.py) touched+="caches other " ;;
        scripts/ci_scope.py | scripts/ci_scope_test.py) touched+="scope other " ;;
        .github/actions/tested/* | .github/workflows/ci.yml) touched+="tested other " ;;
        crates/*/Cargo.toml) touched+="other " ;;
        crates/* | app/src-tauri/src/*) touched+="rust " ;;
        app/src/* | packages/*/src/* | packages/*/tests/*) touched+="front " ;;
        *) touched+="other " ;;
      esac
    done < "$2"
    ;;
  *) echo "usage: rules.sh [--touched <file listing one path per line>]"; exit 2 ;;
esac

when() {
  local kind
  for kind in $1 other; do
    case $touched in *" $kind "*) "$2"; return ;; esac
  done
}

only_when() {
  case $everything$touched in yes* | *" $1 "*) "$2" ;; esac
}

cd "$(dirname "$0")/.." || exit 2
when rust no_prose_blocks
when front the_packages_keep_to_themselves
when front the_light_viewer_stays_apart
when other every_package_is_looked_at
when other the_app_holds_the_versions
when "rust front" nothing_past_what_a_person_holds
when "rust front" written_in_english
when rust nothing_the_window_cannot_translate
when rust nothing_the_core_prints
when rust nothing_that_takes_the_window_down
when rust every_spawn_pins_its_language
when rust the_way_of_syncing_is_named_once
when other the_rule_on_the_way_of_syncing_can_fail
when rust the_system_is_asked_only_where_kept
when other the_rule_on_asking_the_system_can_fail
when other both_languages_carry_the_same_documents
when "rust front" spanish_a_person_reads_is_neutral
when other few_earlier_releases_are_met
when other the_posts_can_go_out
when front the_winget_listing_holds
only_when commits the_commit_check_holds
only_when mentions the_mentions_check_holds
only_when caches the_cache_sweep_holds
only_when scope the_ci_scope_holds
only_when tested the_tested_gate_holds
when rust the_leftover_check_holds
when other every_package_says_its_licence
when other the_contracts_hold
when other the_floating_promises_check_holds
when other the_check_runs_what_ci_runs
when "rust front" no_token_kept_in_the_tree
exit $status
