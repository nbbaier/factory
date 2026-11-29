use std::time::Duration;

use gpui::{
    AnyElement, Context, Div, FocusHandle, FontWeight, KeyBinding, KeyDownEvent, Rgba, ScrollHandle, SharedString,
    Stateful, Window, actions, div, prelude::*, px, rgb,
};

use crate::agents::SUGGESTIONS;
use crate::model::{Action, CallId, Caller, Preset, QuestionId, ThreadId, WORKSPACE};
use crate::policy::{self, preset_rules};
use crate::store::{CallStatus, Entry, Parent, Prompt, PromptKind, Scope, Store, ThreadState};

actions!(factory, [NewThread, ShowInbox, ShowActivity, ShowPolicy, ApproveOnce, Quit]);

pub const STEP: Duration = Duration::from_millis(600);

pub fn keymap() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("cmd-n", NewThread, None),
        KeyBinding::new("cmd-1", ShowInbox, None),
        KeyBinding::new("cmd-2", ShowActivity, None),
        KeyBinding::new("cmd-3", ShowPolicy, None),
        KeyBinding::new("cmd-enter", ApproveOnce, None),
        KeyBinding::new("cmd-q", Quit, None),
    ]
}

const BG: u32 = 0xffffff;
const SIDEBAR: u32 = 0xf5f5f4;
const BORDER: u32 = 0xe7e5e4;
const HOVER: u32 = 0xeceae8;
const SELECTED: u32 = 0xe2e0dd;
const TEXT: u32 = 0x1c1917;
const MUTED: u32 = 0x78716c;
const BLUE: u32 = 0x2563eb;
const ORANGE: u32 = 0xea580c;
const GRAY: u32 = 0xa8a29e;
const RED: u32 = 0xdc2626;
const GREEN: u32 = 0x16a34a;
const MONO: &str = "Menlo";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    NewThread,
    Thread(ThreadId),
    Inbox,
    Activity,
    Policy,
}

pub struct FactoryView {
    pub store: Store,
    pub screen: Screen,
    draft: String,
    focus: FocusHandle,
    transcript_scroll: ScrollHandle,
    confirming: Option<CallId>,
}

impl FactoryView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus);
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(STEP).await;
                let updated = this.update(cx, |view, cx| {
                    if view.store.tick() {
                        view.transcript_scroll.scroll_to_bottom();
                        cx.notify();
                    }
                });
                if updated.is_err() {
                    break;
                }
            }
        })
        .detach();
        FactoryView {
            store: Store::new(),
            screen: Screen::NewThread,
            draft: String::new(),
            focus,
            transcript_scroll: ScrollHandle::new(),
            confirming: None,
        }
    }

    fn open_thread(&self) -> Option<ThreadId> {
        match self.screen {
            Screen::Thread(id) => Some(id),
            Screen::NewThread | Screen::Inbox | Screen::Activity | Screen::Policy => None,
        }
    }

    pub fn composer_open(&self) -> bool {
        match self.screen {
            Screen::NewThread => true,
            Screen::Thread(id) => self.store.threads[id].state != ThreadState::Closed,
            Screen::Inbox | Screen::Activity | Screen::Policy => false,
        }
    }

    fn show(&mut self, screen: Screen, cx: &mut Context<Self>) {
        self.screen = screen;
        self.confirming = None;
        self.transcript_scroll.scroll_to_bottom();
        cx.notify();
    }

    fn send(&mut self, text: &str, cx: &mut Context<Self>) {
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        match self.screen {
            Screen::Thread(id) => self.store.send(id, text),
            Screen::NewThread | Screen::Inbox | Screen::Activity | Screen::Policy => {
                let id = self.store.start_thread(text);
                self.screen = Screen::Thread(id);
            }
        }
        self.transcript_scroll.scroll_to_bottom();
        cx.notify();
    }

    pub fn visible_prompts(&self) -> Vec<Prompt> {
        match self.screen {
            Screen::Thread(id) => self.store.prompts_in(id),
            Screen::Inbox => self.store.inbox(None),
            Screen::NewThread | Screen::Activity | Screen::Policy => vec![],
        }
    }

    fn approve(&mut self, prompt: Prompt, call: CallId, scope: Scope, cx: &mut Context<Self>) {
        let lifts = self.store.calls[call].action.lifts_protection(&self.store.calls[call].facts);
        if scope == Scope::Workspace && lifts && self.confirming != Some(call) {
            self.confirming = Some(call);
        } else {
            self.confirming = None;
            self.store.approve(prompt, call, scope);
        }
        cx.notify();
    }

    fn on_approve_once(&mut self, _: &ApproveOnce, _: &mut Window, cx: &mut Context<Self>) {
        let first = self.visible_prompts().into_iter().find_map(|p| match p.kind {
            PromptKind::Approval(call) => Some((p, call)),
            PromptKind::Question(_) => None,
        });
        if let Some((prompt, call)) = first {
            self.approve(prompt, call, Scope::Once, cx);
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        if !self.composer_open() || keystroke.modifiers.platform || keystroke.modifiers.control {
            return;
        }
        match (keystroke.key.as_str(), &keystroke.key_char) {
            ("enter", _) => {
                let draft = std::mem::take(&mut self.draft);
                self.send(&draft, cx);
            }
            ("backspace", _) => {
                self.draft.pop();
            }
            (_, Some(typed)) => self.draft.push_str(typed),
            (_, None) => return,
        }
        cx.notify();
    }

    fn sidebar(&self, cx: &Context<Self>) -> impl IntoElement {
        let inbox = self.store.inbox(self.open_thread()).len();
        div()
            .w(px(250.))
            .flex_shrink_0()
            .h_full()
            .flex()
            .flex_col()
            .gap_0p5()
            .p_3()
            .bg(rgb(SIDEBAR))
            .border_r_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .px_2()
                    .pt_6()
                    .pb_3()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(WORKSPACE))
                    .child(div().text_xs().text_color(rgb(MUTED)).child("workspace · default agent lead")),
            )
            .child(self.nav("nav-inbox", "Inbox", Screen::Inbox, (inbox > 0).then(|| inbox.to_string()), cx))
            .child(self.nav("nav-activity", "Activity", Screen::Activity, None, cx))
            .child(self.nav("nav-policy", "Policy", Screen::Policy, None, cx))
            .child(self.nav("nav-new-thread", "New thread", Screen::NewThread, None, cx))
            .child(div().px_2().pt_4().pb_1().text_xs().text_color(rgb(MUTED)).child("THREADS"))
            .children(self.store.tree().into_iter().map(|(id, depth)| self.thread_row(id, depth, cx)))
    }

    fn nav(
        &self,
        selector: &'static str,
        label: &'static str,
        screen: Screen,
        badge: Option<String>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        div()
            .id(selector)
            .debug_selector(|| selector.into())
            .px_2()
            .py_1()
            .rounded_md()
            .flex()
            .justify_between()
            .cursor_pointer()
            .hover(|s| s.bg(rgb(HOVER)))
            .when(self.screen == screen, |d| d.bg(rgb(SELECTED)))
            .child(label)
            .when_some(badge, |d, badge| {
                d.child(div().px_1p5().rounded_full().bg(rgb(ORANGE)).text_color(rgb(BG)).text_xs().child(badge))
            })
            .on_click(cx.listener(move |this, _, _, cx| this.show(screen, cx)))
    }

    fn thread_row(&self, id: ThreadId, depth: usize, cx: &Context<Self>) -> impl IntoElement {
        let thread = &self.store.threads[id];
        div()
            .id(("thread", id))
            .debug_selector(move || format!("thread-{id}"))
            .ml(px(depth as f32 * 16.))
            .px_2()
            .py_1()
            .rounded_md()
            .flex()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .hover(|s| s.bg(rgb(HOVER)))
            .when(self.screen == Screen::Thread(id), |d| d.bg(rgb(SELECTED)))
            .when(thread.state == ThreadState::Closed, |d| d.opacity(0.45))
            .child(div().size(px(8.)).flex_shrink_0().rounded_full().bg(rgb(state_color(thread.state))))
            .child(div().flex_1().min_w_0().truncate().child(format!("{} · {}", thread.agent.name(), thread.title)))
            .on_click(cx.listener(move |this, _, _, cx| this.show(Screen::Thread(id), cx)))
    }

    fn main(&self, cx: &Context<Self>) -> AnyElement {
        match self.screen {
            Screen::NewThread => div()
                .size_full()
                .flex()
                .flex_col()
                .child(header("New thread", format!("Start a thread with lead, the default agent of {WORKSPACE}.")))
                .child(
                    div()
                        .flex_1()
                        .px_6()
                        .py_4()
                        .text_color(rgb(MUTED))
                        .child("Type a message or pick a suggestion. The first message is the thread's prompt."),
                )
                .child(self.composer(cx))
                .into_any_element(),
            Screen::Thread(id) => self.thread_screen(id, cx).into_any_element(),
            Screen::Inbox => self.inbox_screen(cx).into_any_element(),
            Screen::Activity => self.activity_screen().into_any_element(),
            Screen::Policy => self.policy_screen(cx).into_any_element(),
        }
    }

    fn thread_screen(&self, id: ThreadId, cx: &Context<Self>) -> impl IntoElement {
        let thread = &self.store.threads[id];
        let closed = thread.state == ThreadState::Closed;
        let parent = match thread.parent {
            Parent::User => "you".to_string(),
            Parent::Thread(parent) => format!("{}'s thread", self.store.threads[parent].agent.name()),
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                header(thread.title.clone(), format!("{} · {} · started by {parent}", thread.agent.name(), thread.state.name()))
                    .child(if closed {
                        button("reopen", "Reopen", Kind::Plain)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.store.reopen(id);
                                cx.notify();
                            }))
                    } else {
                        button("close-thread", "Close thread", Kind::Plain).on_click(cx.listener(move |this, _, _, cx| {
                            this.store.close(id);
                            cx.notify();
                        }))
                    }),
            )
            .child(
                div()
                    .id("transcript")
                    .track_scroll(&self.transcript_scroll)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px_6()
                    .py_4()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .children(thread.transcript.iter().map(|entry| self.entry(thread.agent.name(), entry)))
                    .children(self.visible_prompts().into_iter().map(|p| self.prompt_card(p, cx))),
            )
            .when(!closed, |d| d.child(self.composer(cx)))
    }

    fn entry(&self, agent: &str, entry: &Entry) -> AnyElement {
        match entry {
            Entry::Incoming { from, text } => div()
                .flex()
                .flex_col()
                .items_end()
                .child(div().text_xs().text_color(rgb(MUTED)).child(from.clone()))
                .child(div().max_w(px(560.)).px_3().py_2().rounded_lg().bg(rgb(SIDEBAR)).child(text.clone()))
                .into_any_element(),
            Entry::Said(text) => div()
                .flex()
                .flex_col()
                .child(div().text_xs().text_color(rgb(MUTED)).child(agent.to_string()))
                .child(div().max_w(px(640.)).child(text.clone()))
                .into_any_element(),
            Entry::Call(id) => {
                let call = &self.store.calls[*id];
                let (status, color) = match &call.status {
                    CallStatus::Pending => ("waiting for you".to_string(), ORANGE),
                    CallStatus::Ran(text) => (text.clone(), GREEN),
                    CallStatus::Failed(text) => (format!("failed: {text}"), RED),
                };
                div()
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(BORDER))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .font_family(MONO)
                            .text_xs()
                            .child(div().flex_shrink_0().font_weight(FontWeight::BOLD).child(call.action.name()))
                            .child(div().min_w_0().text_color(rgb(MUTED)).child(call.action.parameters())),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(MUTED))
                            .child(format!("{} · {}", call.decision.outcome.name(), call.decision.by)),
                    )
                    .child(div().text_xs().text_color(rgb(color)).child(status))
                    .into_any_element()
            }
            Entry::Note(text) => div().text_xs().text_color(rgb(MUTED)).child(text.clone()).into_any_element(),
        }
    }

    fn prompt_card(&self, prompt: Prompt, cx: &Context<Self>) -> AnyElement {
        match prompt.kind {
            PromptKind::Approval(call) => self.approval_card(prompt, call, cx).into_any_element(),
            PromptKind::Question(question) => self.question_card(prompt, question, cx).into_any_element(),
        }
    }

    fn approval_card(&self, prompt: Prompt, id: CallId, cx: &Context<Self>) -> Div {
        let call = &self.store.calls[id];
        let approval = call.action.approval(call.caller);
        let protected = call.action.is_protected();
        let lifts = call.action.lifts_protection(&call.facts);
        let confirming = self.confirming == Some(id);
        let rule = match call.caller {
            Caller::Agent(agent) if !protected => Some(policy::workspace_rule(agent, &call.action, &call.facts)),
            Caller::Agent(_) | Caller::User => None,
        };
        card(ORANGE)
            .child(div().font_weight(FontWeight::SEMIBOLD).child(approval.title))
            .child(labelled(format!("Why, in {}'s words", call.caller.name()), call.reason.clone()))
            .child(labelled("If you approve", approval.if_approve))
            .child(labelled("If you reject", approval.if_reject))
            .child(div().font_family(MONO).text_xs().text_color(rgb(MUTED)).child(call.facts.lines().join("   ")))
            .when(lifts, |d| {
                d.child(
                    div()
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .bg(rgb(0xfef2f2))
                        .text_color(rgb(RED))
                        .text_xs()
                        .child("Stop: a wider scope lifts a protection. Its rule lets this push to a protected branch run without asking. Click This workspace twice to write it."),
                )
            })
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(button("approve", format!("{}  ⌘↩", approval.verb), Kind::Primary).on_click(cx.listener(
                        move |this, _, _, cx| this.approve(prompt, id, Scope::Once, cx),
                    )))
                    .when(rule.is_some(), |d| {
                        d.child(
                            button(
                                "scope-workspace",
                                if confirming { "Confirm This workspace" } else { "This workspace" },
                                if confirming { Kind::Danger } else { Kind::Plain },
                            )
                            .on_click(cx.listener(move |this, _, _, cx| this.approve(prompt, id, Scope::Workspace, cx))),
                        )
                    })
                    .child(button("reject", "Reject", Kind::Plain).on_click(cx.listener(move |this, _, _, cx| {
                        this.store.reject(prompt, id);
                        cx.notify();
                    }))),
            )
            .when(protected, |d| {
                d.child(
                    div()
                        .text_xs()
                        .text_color(rgb(MUTED))
                        .child("Protected action: it offers only Allow once and Reject."),
                )
            })
            .when_some(rule, |d, rule| {
                d.child(div().text_xs().text_color(rgb(MUTED)).child(format!("This workspace also writes to {}:", self.store.policy.workspace.path)))
                    .child(code(rule.toml()))
            })
    }

    fn question_card(&self, prompt: Prompt, id: QuestionId, cx: &Context<Self>) -> Div {
        let question = &self.store.questions[id];
        let asker = self.store.threads[question.asker].agent.name();
        card(BLUE)
            .child(div().font_weight(FontWeight::SEMIBOLD).child(format!("{asker} asks: {}", question.text)))
            .children(question.notes.iter().map(|(agent, note)| {
                div().text_xs().text_color(rgb(MUTED)).child(format!("Passed on by {}: {note}", agent.name()))
            }))
            .child(div().flex().gap_2().children(question.options.iter().map(|option| {
                let answer = option.clone();
                button(format!("option-{option}"), option.clone(), Kind::Plain).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.store.answer_question(prompt, id, &answer);
                        cx.notify();
                    },
                ))
            })))
    }

    fn composer(&self, cx: &Context<Self>) -> impl IntoElement {
        let placeholder = self.draft.is_empty();
        div()
            .border_t_1()
            .border_color(rgb(BORDER))
            .px_6()
            .py_3()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().flex().flex_wrap().gap_2().children(SUGGESTIONS.into_iter().map(|text| {
                button(format!("suggest-{text}"), text, Kind::Plain)
                    .on_click(cx.listener(move |this, _, _, cx| this.send(text, cx)))
            })))
            .child(
                div()
                    .debug_selector(|| "composer".into())
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(BLUE))
                    .when(placeholder, |d| d.text_color(rgb(MUTED)).child("Message lead, then press Return"))
                    .when(!placeholder, |d| d.child(format!("{}▏", self.draft))),
            )
    }

    fn inbox_screen(&self, cx: &Context<Self>) -> impl IntoElement {
        let prompts = self.visible_prompts();
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(header("Inbox", "Prompts whose thread is not open in the window".to_string()))
            .child(
                div()
                    .id("inbox")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px_6()
                    .py_4()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .when(prompts.is_empty(), |d| d.text_color(rgb(MUTED)).child("Nothing waits on you."))
                    .children(prompts.into_iter().map(|prompt| {
                        let thread = prompt.thread;
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .when_some(thread, |d, id| {
                                let t = &self.store.threads[id];
                                d.child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .text_xs()
                                        .text_color(rgb(MUTED))
                                        .child(format!("In {} · {}", t.agent.name(), t.title))
                                        .child(
                                            button(format!("open-{id}"), "Open", Kind::Plain)
                                                .on_click(cx.listener(move |this, _, _, cx| this.show(Screen::Thread(id), cx))),
                                        ),
                                )
                            })
                            .child(self.prompt_card(prompt, cx))
                    })),
            )
    }

    fn activity_screen(&self) -> impl IntoElement {
        let columns: [(&str, f32); 6] =
            [("Time", 40.), ("Caller", 48.), ("Action", 92.), ("Outcome", 52.), ("Decided by", 0.), ("Result", 0.)];
        let row = |cells: [String; 6], muted: bool| {
            div()
                .flex()
                .gap_3()
                .py_1()
                .border_b_1()
                .border_color(rgb(BORDER))
                .text_xs()
                .when(muted, |d| d.text_color(rgb(MUTED)))
                .children(cells.into_iter().zip(columns).map(|(text, (_, width))| {
                    let cell = div().child(text);
                    if width > 0. { cell.w(px(width)).flex_shrink_0() } else { cell.flex_1().min_w_0() }
                }))
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(header("Activity", "One record for every action call".to_string()))
            .child(
                div()
                    .id("activity")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px_6()
                    .py_4()
                    .child(row(columns.map(|(name, _)| name.to_string()), true))
                    .children(self.store.calls.iter().map(|call| {
                        let secs = call.at.as_secs();
                        let result = match &call.status {
                            CallStatus::Pending => "pending".to_string(),
                            CallStatus::Ran(text) => text.clone(),
                            CallStatus::Failed(text) => format!("failed: {text}"),
                        };
                        row(
                            [
                                format!("{:02}:{:02}", secs / 60, secs % 60),
                                call.caller.name().to_string(),
                                call.action.name().to_string(),
                                call.decision.outcome.name().to_string(),
                                call.decision.by.clone(),
                                result,
                            ],
                            false,
                        )
                    })),
            )
    }

    fn policy_screen(&self, cx: &Context<Self>) -> impl IntoElement {
        let policy = &self.store.policy;
        let preset_button = |preset: Preset| {
            let selected = policy.workspace.preset == Some(preset);
            button(
                format!("preset-{}", preset.name()),
                preset.name(),
                if selected { Kind::Primary } else { Kind::Plain },
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.store.user_call(Action::PolicySet { preset });
                cx.notify();
            }))
        };
        let preset_toml = |preset: Preset| {
            preset_rules(preset).iter().map(|rule| rule.toml()).collect::<Vec<_>>().join("\n\n")
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(header("Policy", "A protected action asks. Otherwise the nearest layer with a matching rule decides. No match asks.".to_string()))
            .child(
                div()
                    .id("policy")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px_6()
                    .py_4()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(section(format!("Workspace layer · {}", policy.workspace.path)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_xs()
                            .text_color(rgb(MUTED))
                            .child("Preset (a policy.set call by you, so it runs at once):")
                            .child(preset_button(Preset::Supervised))
                            .child(preset_button(Preset::Autonomous)),
                    )
                    .child(code(policy.workspace.toml()))
                    .child(section(format!("Global layer · {}", policy.global.path)))
                    .child(code(policy.global.toml()))
                    .child(section("Preset supervised".into()))
                    .child(code(preset_toml(Preset::Supervised)))
                    .child(section("Preset autonomous".into()))
                    .child(code(preset_toml(Preset::Autonomous)))
                    .child(section("Protected actions".into()))
                    .child(
                        div()
                            .text_color(rgb(MUTED))
                            .child("policy.set, plugin.install, git.approve, and a workspace.toml that changes an MCP server. They always ask an agent's call, and offer only Allow once and Reject."),
                    ),
            )
    }
}

impl Render for FactoryView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .track_focus(&self.focus)
            .key_context("Factory")
            .on_action(cx.listener(|this, _: &NewThread, _, cx| this.show(Screen::NewThread, cx)))
            .on_action(cx.listener(|this, _: &ShowInbox, _, cx| this.show(Screen::Inbox, cx)))
            .on_action(cx.listener(|this, _: &ShowActivity, _, cx| this.show(Screen::Activity, cx)))
            .on_action(cx.listener(|this, _: &ShowPolicy, _, cx| this.show(Screen::Policy, cx)))
            .on_action(cx.listener(Self::on_approve_once))
            .on_key_down(cx.listener(Self::on_key_down))
            .size_full()
            .flex()
            .bg(rgb(BG))
            .text_color(rgb(TEXT))
            .text_sm()
            .font_family(".SystemUIFont")
            .child(self.sidebar(cx))
            .child(div().flex_1().min_w_0().h_full().child(self.main(cx)))
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Primary,
    Plain,
    Danger,
}

fn button(selector: impl Into<SharedString>, label: impl Into<SharedString>, kind: Kind) -> Stateful<Div> {
    let selector = selector.into();
    let (bg, fg, border): (Rgba, Rgba, Rgba) = match kind {
        Kind::Primary => (rgb(BLUE), rgb(BG), rgb(BLUE)),
        Kind::Plain => (rgb(BG), rgb(TEXT), rgb(BORDER)),
        Kind::Danger => (rgb(RED), rgb(BG), rgb(RED)),
    };
    div()
        .id(selector.clone())
        .debug_selector(move || selector.to_string())
        .px_3()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_color(fg)
        .cursor_pointer()
        .hover(|s| s.opacity(0.85))
        .child(label.into())
}

fn header(title: impl Into<SharedString>, subtitle: String) -> Div {
    div()
        .flex()
        .items_center()
        .gap_3()
        .px_6()
        .pt_8()
        .pb_3()
        .border_b_1()
        .border_color(rgb(BORDER))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child(title.into()))
                .child(div().text_xs().text_color(rgb(MUTED)).child(subtitle)),
        )
}

fn card(accent: u32) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_4()
        .rounded_lg()
        .border_1()
        .border_l_4()
        .border_color(rgb(accent))
        .bg(rgb(BG))
}

fn labelled(label: impl Into<SharedString>, text: String) -> Div {
    div()
        .flex()
        .gap_2()
        .child(div().w(px(150.)).flex_shrink_0().text_color(rgb(MUTED)).child(label.into()))
        .child(div().flex_1().min_w_0().child(text))
}

fn section(title: String) -> Div {
    div().font_weight(FontWeight::SEMIBOLD).child(title)
}

fn code(text: String) -> Div {
    div()
        .px_3()
        .py_2()
        .rounded_md()
        .bg(rgb(SIDEBAR))
        .font_family(MONO)
        .text_xs()
        .flex()
        .flex_col()
        .children(text.lines().map(|line| div().min_h(px(14.)).child(line.to_string())).collect::<Vec<_>>())
}

fn state_color(state: ThreadState) -> u32 {
    match state {
        ThreadState::Running => BLUE,
        ThreadState::Waiting => ORANGE,
        ThreadState::Idle | ThreadState::Closed => GRAY,
    }
}
