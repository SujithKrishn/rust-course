#!/usr/bin/env bash
# Prints a scoreboard of the exercise modules: how many tests pass in each one.
#
#   ./scripts/progress.sh            # your exercises (src/exercises.rs)
#   ./scripts/progress.sh solutions  # sanity check: the reference solutions
#
# Each module's tests run in parallel inside Cargo; modules are run one after another.

set -u
cd "$(dirname "$0")/.."

features=()
if [[ "${1:-}" == "solutions" ]]; then
  features=(--features solutions)
fi

modules=(
  "01 Basics                m01_basics"
  "02 Ownership             m02_ownership"
  "03 Structs & enums       m03_structs_enums"
  "04 Collections           m04_collections"
  "05 Error handling        m05_error_handling"
  "06 Generics & traits     m06_generics_traits"
  "07 Lifetimes             m07_lifetimes"
  "08 Closures & iterators  m08_closures_iterators"
  "09 Smart pointers        m09_smart_pointers"
  "10 Modules & testing     m10_modules_testing"
  "11 Concurrency           m11_concurrency"
  "12 Async                 m12_async"
  "13 Macros & unsafe       m13_macros_unsafe"
)

total_pass=0
total_fail=0
broken=0

printf "\n  %-28s %8s %8s\n" "Module" "passing" "failing"
printf "  %-28s %8s %8s\n" "----------------------------" "-------" "-------"

for entry in "${modules[@]}"; do
  crate="${entry##* }"
  title="${entry% *}"
  title="$(echo "$title" | sed 's/ *$//')"

  # `|| true`: a failing test run is normal here, we only want its summary lines.
  output="$(cargo test -p "$crate" ${features[@]+"${features[@]}"} --no-fail-fast 2>&1 || true)"

  # `error: could not compile ...` means a real compile failure. (A failing *test* also prints a line
  # starting with `error:` - "test failed, to rerun pass ..." - which is why we don't match on that.)
  if echo "$output" | grep -q "could not compile"; then
    printf "  %-28s %8s %8s   (does not compile - run cargo test -p %s)\n" "$title" "-" "-" "$crate"
    broken=$((broken + 1))
    continue
  fi

  pass=$(echo "$output" | awk '/^test result:/ { gsub(";", ""); p += $4 } END { print p + 0 }')
  fail=$(echo "$output" | awk '/^test result:/ { gsub(";", ""); f += $6 } END { print f + 0 }')
  total_pass=$((total_pass + pass))
  total_fail=$((total_fail + fail))

  if [[ "$fail" -eq 0 && "$pass" -gt 0 ]]; then mark="done"; else mark=""; fi
  printf "  %-28s %8s %8s   %s\n" "$title" "$pass" "$fail" "$mark"
done

printf "  %-28s %8s %8s\n" "----------------------------" "-------" "-------"
printf "  %-28s %8s %8s\n\n" "Total" "$total_pass" "$total_fail"

if [[ "$broken" -gt 0 ]]; then
  echo "  $broken module(s) do not compile. Run  cargo test -p <crate>  to read the compiler errors."
elif [[ "$total_fail" -eq 0 && "$total_pass" -gt 0 ]]; then
  echo "  All exercises pass. On to the capstone: modules/14-capstone-rgrep"
else
  echo "  Keep going! Run one module with:  cargo test -p <crate>"
fi
echo
