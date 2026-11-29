#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
out="${1:-/tmp/factory-gpui-verify}"
rm -rf "$out"
mkdir -p "$out"

cargo build
swiftc -O scripts/drive.swift -o target/drive

log="$out/activity.log"
./target/debug/factory >"$log" 2>"$out/stderr.log" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT

drive() { ./target/drive "$pid" "$@"; }
step() { echo "== $1"; }
shot() { screencapture -x -o -l "$(drive window-id)" "$out/$1.png" && echo "   $out/$1.png"; }
say() {
    drive type "$1"
    drive key return
}
expect() {
    for _ in $(seq 50); do
        grep -qE "$1" "$log" && return 0
        sleep 0.2
    done
    echo "FAIL: no activity line matches: $1" >&2
    shot failure || true
    exit 1
}

drive window-id >/dev/null
sleep 1

step "The app opens on New thread"
shot 01-new-thread

step "A typed push to main asks, inline in the open thread"
say "push the fix to main"
expect '^activity 0 lead git.push ask \[no rule matched\] pending$'
sleep 0.5
shot 02-approval-inline

step "Cmd-Return allows it once, and the result reaches lead"
drive key return cmd
expect '^activity 0 lead git.push ask \[no rule matched\] ran: Pushed 3f9a1c2 to main of website\.$'
sleep 1.5
shot 03-approved

step "An approval whose thread is not open waits in the inbox"
drive key n cmd
say "push the fix"
expect '^activity 1 lead git.push ask \[no rule matched\] pending$'
drive key n cmd
drive key 1 cmd
sleep 0.5
shot 04-inbox
drive key return cmd
expect '^activity 1 lead git.push ask \[no rule matched\] ran: Pushed 3f9b2b3 to fix-login of website\.$'

step "policy.set is protected, so it asks and offers only Allow once and Reject"
drive key n cmd
say "switch to autonomous"
expect '^activity 2 lead policy.set ask \[protected action\] pending$'
sleep 0.5
shot 05-protected
drive key return cmd
expect '^activity 2 lead policy.set ask \[protected action\] ran: swiftvm now uses the autonomous preset\.$'

step "Under autonomous, an unapproved push to fix-login runs without asking"
drive key n cmd
say "push the fix"
expect '^activity 3 lead git.push allow \[workspaces/swiftvm/policy.toml \(autonomous\): git.push when !protected_branch → allow\] ran: '
sleep 1
shot 06-autonomous-push

step "worker's question goes to lead, and lead passes it to you"
drive key n cmd
say "spike the pdf export"
expect '^activity 5 worker user.ask allow .* ran: The question went to lead\.$'
expect '^activity 6 lead question.pass allow .* ran: The question went to you\.$'
sleep 1
shot 07-question

step "Activity and Policy show what happened"
drive key 2 cmd
sleep 0.5
shot 08-activity
drive key 3 cmd
sleep 0.5
shot 09-policy

step "Cmd-Q quits"
drive key q cmd
for _ in $(seq 25); do
    kill -0 "$pid" 2>/dev/null || break
    sleep 0.2
done
if kill -0 "$pid" 2>/dev/null; then
    echo "FAIL: the app did not quit" >&2
    exit 1
fi

echo "PASS"
