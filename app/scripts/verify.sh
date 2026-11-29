#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
out="${1:-/tmp/factory-verify}"
rm -rf "$out"
mkdir -p "$out"

swift build
swiftc -O scripts/drive.swift -o .build/drive

front=$(osascript -e 'tell application "System Events" to get name of first process whose frontmost is true')
.build/debug/Factory &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT

drive() { .build/drive "$pid" "$@"; }
step() { echo "== $1"; }
shot() { screencapture -x -o -l "$(drive window-id)" "$out/$1.png" && echo "   $out/$1.png"; }
trap 'drive status; shot failure || true' ERR

step "The app launches on a new thread"
drive expect "Start a thread with lead"
osascript -e "tell application \"$front\" to activate" >/dev/null 2>&1 || true
shot 01-new-thread

step "A push to the protected main branch asks, inline in the open thread"
drive press "Push the fix to main"
drive expect "lead asks to push"
drive expect "protected_branch true"
shot 02-approval-inline
drive press "Approve and push"
drive expect "to main of website."
shot 03-approved

step "Under supervised, a push of an unapproved commit asks, and the rejection reaches lead"
drive menu "New Thread"
drive press "Push the fix"
drive expect "to fix-login"
drive press "Reject"
drive expect "git.push did not run"
shot 04-rejected

step "Allowing for this workspace writes a rule, so the same call no longer asks"
drive menu "New Thread"
drive press "Review every new pull request"
drive expect "lead asks to add a trigger"
drive press "This workspace"
drive expect "Wrote a trigger"
drive menu "New Thread"
drive press "Review every new pull request"
drive expect "Wrote a trigger"
drive absent "lead asks to add a trigger"
shot 05-rule-allows

step "worker's question goes to lead, lead passes it up, and it waits in the inbox"
drive menu "New Thread"
drive press "Spike the PDF export"
drive expect "Handing the spike to worker"
drive menu "Inbox"
drive expect "Which PDF library should the spike use?"
drive expect "Passed on by lead"
shot 06-inbox-question
drive press "WeasyPrint"
drive select "Spike the PDF export"
drive expect "reports: Built the spike with WeasyPrint"
shot 07-report

step "policy.set is protected, so it offers no wider scope"
drive menu "New Thread"
drive press "Switch to autonomous"
drive expect "Protected action"
drive absent "This workspace also writes"
shot 08-protected
drive press "Change policy"
drive expect "swiftvm now uses the autonomous preset"

step "Under autonomous, a push of an unapproved commit to fix-login runs without asking"
drive menu "New Thread"
drive press "Push the fix"
drive expect "to fix-login of website"
drive absent "lead asks to push"
shot 09-autonomous-push

step "Activity and Policy show what happened"
drive menu "Activity"
drive expect "policy.set"
shot 10-activity
drive menu "Policy"
drive expect 'preset = "autonomous"'
shot 11-policy

echo "PASS"
