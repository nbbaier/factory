use gpui::{Entity, KeyDownEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext};

use crate::model::Preset;
use crate::policy::Outcome;
use crate::store::{CallStatus, Entry, Holder, ThreadState};
use crate::ui::{FactoryView, STEP, Screen, keymap};

fn open(cx: &mut TestAppContext) -> (Entity<FactoryView>, &mut VisualTestContext) {
    cx.update(|cx| cx.bind_keys(keymap()));
    cx.add_window_view(FactoryView::new)
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).unwrap_or_else(|| panic!("{selector} is not on screen"));
    cx.simulate_click(bounds.center(), Modifiers::none());
}

fn shown(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

fn prompts_on_screen(view: &Entity<FactoryView>, cx: &mut VisualTestContext) -> usize {
    view.read_with(cx, |v, _| v.visible_prompts().len())
}

fn type_text(cx: &mut VisualTestContext, text: &str) {
    for ch in text.chars() {
        let key = if ch == ' ' { "space".to_string() } else { ch.to_string() };
        let keystroke = Keystroke { modifiers: Modifiers::none(), key, key_char: Some(ch.to_string()) };
        cx.simulate_event(KeyDownEvent { keystroke, is_held: false });
    }
    cx.simulate_keystrokes("enter");
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..10 {
        cx.executor().advance_clock(STEP);
        cx.run_until_parked();
    }
}

fn last_said(view: &Entity<FactoryView>, cx: &mut VisualTestContext, thread: usize) -> String {
    view.read_with(cx, |v, _| {
        v.store.threads[thread]
            .transcript
            .iter()
            .rev()
            .find_map(|entry| if let Entry::Said(text) = entry { Some(text.clone()) } else { None })
            .unwrap_or_default()
    })
}

fn state(view: &Entity<FactoryView>, cx: &mut VisualTestContext, thread: usize) -> ThreadState {
    view.read_with(cx, |v, _| v.store.threads[thread].state)
}

fn result(view: &Entity<FactoryView>, cx: &mut VisualTestContext, call: usize) -> String {
    view.read_with(cx, |v, _| match &v.store.calls[call].status {
        CallStatus::Pending => "pending".to_string(),
        CallStatus::Ran(text) => format!("ran: {text}"),
        CallStatus::Failed(text) => format!("failed: {text}"),
    })
}

#[gpui::test]
fn typed_push_to_main_asks_inline_and_the_approved_result_reaches_lead(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    type_text(cx, "push the fix to main");
    settle(cx);

    assert_eq!(view.read_with(cx, |v, _| v.screen), Screen::Thread(0));
    assert!(shown(cx, "approve"), "the approval shows in the open thread");
    assert_eq!(state(&view, cx, 0), ThreadState::Waiting);
    let facts = view.read_with(cx, |v, _| v.store.calls[0].facts.lines());
    assert!(facts.contains(&"protected_branch true".to_string()), "{facts:?}");

    click(cx, "approve");
    settle(cx);

    assert_eq!(prompts_on_screen(&view, cx), 0);
    assert_eq!(last_said(&view, cx, 0), "Pushed 3f9a1c2 to main of website.");
    assert_eq!(state(&view, cx, 0), ThreadState::Idle);
}

#[gpui::test]
fn a_rejected_push_fails_and_lead_hears_why(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    click(cx, "suggest-Push the fix");
    settle(cx);
    click(cx, "reject");
    settle(cx);

    assert_eq!(result(&view, cx, 0), "failed: you rejected it");
    assert_eq!(last_said(&view, cx, 0), "git.push did not run: you rejected it.");
}

#[gpui::test]
fn this_workspace_writes_a_rule_so_the_next_push_runs_without_asking(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    click(cx, "suggest-Push the fix");
    settle(cx);
    click(cx, "scope-workspace");
    settle(cx);

    let toml = view.read_with(cx, |v, _| v.store.policy.workspace.toml());
    assert_eq!(
        toml,
        "[[rule]]\naction  = \"git.push\"\ncaller  = \"lead\"\nwhen    = \"!protected_branch\"\noutcome = \"allow\""
    );

    cx.simulate_keystrokes("cmd-n");
    assert_eq!(view.read_with(cx, |v, _| v.screen), Screen::NewThread);
    click(cx, "suggest-Push the fix");
    settle(cx);

    assert_eq!(prompts_on_screen(&view, cx), 0);
    let (outcome, by) =
        view.read_with(cx, |v, _| (v.store.calls[1].decision.outcome, v.store.calls[1].decision.by.clone()));
    assert_eq!(outcome, Outcome::Allow);
    assert!(by.starts_with("workspaces/swiftvm/policy.toml: git.push by lead"), "{by}");
    assert_eq!(result(&view, cx, 1), "ran: Pushed 3f9b2b3 to fix-login of website.");
}

#[gpui::test]
fn a_scope_that_lifts_a_protection_needs_a_second_click(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    click(cx, "suggest-Push the fix to main");
    settle(cx);

    click(cx, "scope-workspace");
    settle(cx);
    assert_eq!(result(&view, cx, 0), "pending");
    assert!(view.read_with(cx, |v, _| v.store.policy.workspace.rules.is_empty()));

    click(cx, "scope-workspace");
    settle(cx);
    assert_eq!(result(&view, cx, 0), "ran: Pushed 3f9a1c2 to main of website.");
    let rule = view.read_with(cx, |v, _| v.store.policy.workspace.toml());
    assert!(!rule.contains("when"), "a rule that lifts a protection keeps no protected_branch condition: {rule}");
}

#[gpui::test]
fn a_question_from_worker_climbs_to_lead_who_passes_it_to_you(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    click(cx, "suggest-Spike the PDF export");
    settle(cx);

    let lead_row = cx.debug_bounds("thread-0").expect("lead's thread in the sidebar");
    let worker_row = cx.debug_bounds("thread-1").expect("worker's thread in the sidebar");
    assert!(worker_row.top() > lead_row.top());
    assert!(worker_row.left() > lead_row.left(), "worker's thread is indented under lead's");

    assert!(shown(cx, "option-WeasyPrint"), "the passed question shows in lead's open thread");
    let notes = view.read_with(cx, |v, _| v.store.questions[0].notes.len());
    assert_eq!(notes, 1, "lead passed the question on with a note");
    assert_eq!(state(&view, cx, 1), ThreadState::Waiting);

    click(cx, "option-WeasyPrint");
    settle(cx);

    assert_eq!(last_said(&view, cx, 1), "Built the spike with WeasyPrint. The invoice renders to PDF.");
    assert_eq!(last_said(&view, cx, 0), "worker reports: Built the spike with WeasyPrint. The invoice renders to PDF.");
    assert_eq!(state(&view, cx, 1), ThreadState::Idle);
}

#[gpui::test]
fn a_question_skips_a_closed_thread_on_its_way_up(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    click(cx, "suggest-Spike the PDF export");
    for _ in 0..2 {
        cx.executor().advance_clock(STEP);
        cx.run_until_parked();
    }
    assert_eq!(view.read_with(cx, |v, _| v.store.threads.len()), 2, "lead has started worker");
    click(cx, "close-thread");
    settle(cx);

    let (with, notes) = view.read_with(cx, |v, _| (v.store.questions[0].with, v.store.questions[0].notes.len()));
    assert_eq!(with, Holder::User, "the question skipped lead's closed thread");
    assert_eq!(notes, 0, "no thread passed it on");
    assert_eq!(state(&view, cx, 0), ThreadState::Closed);
    assert_eq!(state(&view, cx, 1), ThreadState::Waiting);
}

#[gpui::test]
fn an_approval_whose_thread_is_not_open_waits_in_the_inbox(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    click(cx, "suggest-Push the fix to main");
    settle(cx);
    click(cx, "nav-new-thread");
    assert_eq!(prompts_on_screen(&view, cx), 0);

    cx.simulate_keystrokes("cmd-1");
    assert_eq!(view.read_with(cx, |v, _| v.screen), Screen::Inbox);
    assert!(shown(cx, "approve"));
    assert!(shown(cx, "open-0"));

    cx.simulate_keystrokes("cmd-enter");
    settle(cx);
    assert_eq!(prompts_on_screen(&view, cx), 0);
    assert_eq!(result(&view, cx, 0), "ran: Pushed 3f9a1c2 to main of website.");
}

#[gpui::test]
fn policy_set_is_protected_and_autonomous_lets_an_unapproved_push_run(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    click(cx, "suggest-Switch to autonomous");
    settle(cx);

    assert!(shown(cx, "approve"));
    assert!(!shown(cx, "scope-workspace"), "this window has never drawn a wider scope button");
    assert_eq!(view.read_with(cx, |v, _| v.store.calls[0].decision.by.clone()), "protected action");
    click(cx, "approve");
    settle(cx);
    assert_eq!(view.read_with(cx, |v, _| v.store.policy.workspace.preset), Some(Preset::Autonomous));

    cx.simulate_keystrokes("cmd-n");
    click(cx, "suggest-Push the fix");
    settle(cx);
    assert_eq!(prompts_on_screen(&view, cx), 0);
    assert_eq!(result(&view, cx, 1), "ran: Pushed 3f9b2b3 to fix-login of website.");

    cx.simulate_keystrokes("cmd-n");
    click(cx, "suggest-Push the fix to main");
    settle(cx);
    assert!(shown(cx, "approve"), "a push to a protected branch still asks under autonomous");
}

#[gpui::test]
fn closing_a_thread_withdraws_its_prompts(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    click(cx, "suggest-Push the fix to main");
    settle(cx);
    click(cx, "close-thread");

    assert_eq!(prompts_on_screen(&view, cx), 0);
    assert!(!view.read_with(cx, |v, _| v.composer_open()));
    assert_eq!(state(&view, cx, 0), ThreadState::Closed);
    assert_eq!(result(&view, cx, 0), "failed: withdrawn: the thread closed");

    click(cx, "reopen");
    assert_eq!(state(&view, cx, 0), ThreadState::Idle);
    assert!(shown(cx, "composer"));
}

#[gpui::test]
fn a_user_call_from_the_policy_screen_always_runs(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    cx.simulate_keystrokes("cmd-3");
    click(cx, "preset-autonomous");

    let (outcome, by) =
        view.read_with(cx, |v, _| (v.store.calls[0].decision.outcome, v.store.calls[0].decision.by.clone()));
    assert_eq!(outcome, Outcome::Allow);
    assert_eq!(by, "a call by user always runs");
    assert_eq!(view.read_with(cx, |v, _| v.store.policy.workspace.preset), Some(Preset::Autonomous));
}
