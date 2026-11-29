use std::collections::VecDeque;
use std::time::{Duration, Instant};

use crate::agents::{self, Message, Step};
use crate::model::{Action, Agent, CallId, Caller, Facts, QuestionId, REPO, ThreadId, WORKSPACE};
use crate::policy::{self, Decision, Outcome, Policy};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Parent {
    User,
    Thread(ThreadId),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThreadState {
    Running,
    Waiting,
    Idle,
    Closed,
}

impl ThreadState {
    pub fn name(self) -> &'static str {
        match self {
            ThreadState::Running => "running",
            ThreadState::Waiting => "waiting",
            ThreadState::Idle => "idle",
            ThreadState::Closed => "closed",
        }
    }
}

pub enum Entry {
    Incoming { from: String, text: String },
    Said(String),
    Call(CallId),
    Note(String),
}

pub struct Thread {
    pub agent: Agent,
    pub title: String,
    pub parent: Parent,
    pub state: ThreadState,
    pub transcript: Vec<Entry>,
    commit: String,
    mailbox: VecDeque<Message>,
    steps: VecDeque<Step>,
    last_said: Option<String>,
}

pub enum CallStatus {
    Pending,
    Ran(String),
    Failed(String),
}

pub struct Call {
    pub thread: Option<ThreadId>,
    pub caller: Caller,
    pub action: Action,
    pub reason: String,
    pub facts: Facts,
    pub decision: Decision,
    pub status: CallStatus,
    pub at: Duration,
}

impl Call {
    pub fn status_text(&self) -> String {
        match &self.status {
            CallStatus::Pending => "pending".into(),
            CallStatus::Ran(text) => format!("ran: {text}"),
            CallStatus::Failed(text) => format!("failed: {text}"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Holder {
    Thread(ThreadId),
    User,
    Done,
}

pub struct Question {
    pub asker: ThreadId,
    pub text: String,
    pub options: Vec<String>,
    pub notes: Vec<(Agent, String)>,
    pub with: Holder,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PromptKind {
    Approval(CallId),
    Question(QuestionId),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Prompt {
    pub kind: PromptKind,
    pub thread: Option<ThreadId>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scope {
    Once,
    Workspace,
}

pub struct Store {
    pub threads: Vec<Thread>,
    pub calls: Vec<Call>,
    pub questions: Vec<Question>,
    pub prompts: Vec<Prompt>,
    pub policy: Policy,
    started: Instant,
}

impl Store {
    pub fn new() -> Self {
        Store {
            threads: vec![],
            calls: vec![],
            questions: vec![],
            prompts: vec![],
            policy: Policy::new(),
            started: Instant::now(),
        }
    }

    pub fn start_thread(&mut self, text: &str) -> ThreadId {
        let id = self.add_thread(Agent::Lead, text.into(), Parent::User);
        self.send(id, text);
        id
    }

    pub fn send(&mut self, thread: ThreadId, text: &str) {
        self.threads[thread].mailbox.push_back(Message::Prompt(text.into()));
        self.start_turns();
    }

    pub fn user_call(&mut self, action: Action) {
        self.call(None, Caller::User, action, String::new());
    }

    pub fn tick(&mut self) -> bool {
        let running: Vec<ThreadId> =
            (0..self.threads.len()).filter(|&id| self.threads[id].state == ThreadState::Running).collect();
        for &id in &running {
            self.step(id);
        }
        self.start_turns() || !running.is_empty()
    }

    pub fn approve(&mut self, prompt: Prompt, call: CallId, scope: Scope) {
        self.prompts.retain(|p| *p != prompt);
        if let (Scope::Workspace, Caller::Agent(agent)) = (scope, self.calls[call].caller) {
            let rule = policy::workspace_rule(agent, &self.calls[call].action, &self.calls[call].facts);
            self.policy.workspace.rules.push(rule);
        }
        let text = self.run(call);
        self.finish(call, true, text);
        self.start_turns();
    }

    pub fn reject(&mut self, prompt: Prompt, call: CallId) {
        self.prompts.retain(|p| *p != prompt);
        self.finish(call, false, "you rejected it".into());
        self.start_turns();
    }

    pub fn answer_question(&mut self, prompt: Prompt, question: QuestionId, answer: &str) {
        self.prompts.retain(|p| *p != prompt);
        self.questions[question].with = Holder::Done;
        let asker = self.questions[question].asker;
        self.threads[asker].mailbox.push_back(Message::Answer { answer: answer.into() });
        self.start_turns();
    }

    pub fn close(&mut self, id: ThreadId) {
        let thread = &mut self.threads[id];
        thread.state = ThreadState::Closed;
        thread.steps.clear();
        thread.last_said = None;
        thread.mailbox.retain(|m| !matches!(m, Message::Question { .. }));
        thread.transcript.push(Entry::Note("You closed the thread. Its prompts are withdrawn.".into()));

        let held: Vec<QuestionId> =
            (0..self.questions.len()).filter(|&q| self.questions[q].with == Holder::Thread(id)).collect();
        for question in held {
            self.route(question, id);
        }

        let withdrawn: Vec<Prompt> = self.prompts.iter().copied().filter(|p| self.prompt_owner(*p) == Some(id)).collect();
        for prompt in withdrawn {
            self.prompts.retain(|p| *p != prompt);
            match prompt.kind {
                PromptKind::Approval(call) => {
                    self.calls[call].status = CallStatus::Failed("withdrawn: the thread closed".into());
                    self.log(call);
                }
                PromptKind::Question(question) => self.questions[question].with = Holder::Done,
            }
        }
    }

    pub fn reopen(&mut self, id: ThreadId) {
        self.threads[id].state = ThreadState::Idle;
        self.threads[id].transcript.push(Entry::Note("You reopened the thread.".into()));
        self.start_turns();
    }

    pub fn prompts_in(&self, thread: ThreadId) -> Vec<Prompt> {
        self.prompts.iter().copied().filter(|p| p.thread == Some(thread)).collect()
    }

    pub fn inbox(&self, open: Option<ThreadId>) -> Vec<Prompt> {
        self.prompts.iter().copied().filter(|p| open.is_none() || p.thread != open).collect()
    }

    pub fn tree(&self) -> Vec<(ThreadId, usize)> {
        let mut rows = vec![];
        let mut stack: Vec<(ThreadId, usize)> =
            (0..self.threads.len()).rev().filter(|&id| self.threads[id].parent == Parent::User).map(|id| (id, 0)).collect();
        while let Some((id, depth)) = stack.pop() {
            rows.push((id, depth));
            stack.extend(
                (0..self.threads.len())
                    .rev()
                    .filter(|&child| self.threads[child].parent == Parent::Thread(id))
                    .map(|child| (child, depth + 1)),
            );
        }
        rows
    }

    fn add_thread(&mut self, agent: Agent, title: String, parent: Parent) -> ThreadId {
        let id = self.threads.len();
        self.threads.push(Thread {
            agent,
            title,
            parent,
            state: ThreadState::Idle,
            transcript: vec![],
            commit: format!("{:07x}", 0x3f9a1c2 + id * 0x10f1),
            mailbox: VecDeque::new(),
            steps: VecDeque::new(),
            last_said: None,
        });
        id
    }

    fn start_turns(&mut self) -> bool {
        let mut started = false;
        for id in 0..self.threads.len() {
            let from = match self.threads[id].parent {
                Parent::User => "you",
                Parent::Thread(parent) => self.threads[parent].agent.name(),
            };
            let thread = &mut self.threads[id];
            if matches!(thread.state, ThreadState::Running | ThreadState::Closed) {
                continue;
            }
            let Some(message) = thread.mailbox.pop_front() else { continue };
            thread.transcript.push(incoming(&message, from));
            thread.steps = agents::respond(thread.agent, &message, &thread.commit).into();
            thread.state = ThreadState::Running;
            thread.last_said = None;
            started = true;
        }
        started
    }

    fn step(&mut self, id: ThreadId) {
        let agent = self.threads[id].agent;
        match self.threads[id].steps.pop_front() {
            Some(Step::Say(text)) => {
                self.threads[id].transcript.push(Entry::Said(text.clone()));
                self.threads[id].last_said = Some(text);
            }
            Some(Step::Call { action, reason }) => self.call(Some(id), Caller::Agent(agent), action, reason),
            None => {}
        }
        if self.threads[id].steps.is_empty() {
            self.end_turn(id);
        }
    }

    fn end_turn(&mut self, id: ThreadId) {
        let waiting = self.calls.iter().any(|c| c.thread == Some(id) && matches!(c.status, CallStatus::Pending))
            || self.questions.iter().any(|q| q.asker == id && q.with != Holder::Done);
        let thread = &mut self.threads[id];
        thread.state = if waiting { ThreadState::Waiting } else { ThreadState::Idle };
        if let (Some(text), Parent::Thread(parent)) = (thread.last_said.take(), thread.parent) {
            let from = thread.agent;
            self.threads[parent].mailbox.push_back(Message::Report { from, text });
        }
    }

    fn call(&mut self, thread: Option<ThreadId>, caller: Caller, action: Action, reason: String) {
        let facts = action.facts();
        let decision = self.policy.decide(caller, &action, &facts);
        let outcome = decision.outcome;
        let id = self.calls.len();
        let at = self.started.elapsed();
        self.calls.push(Call { thread, caller, action, reason, facts, decision, status: CallStatus::Pending, at });
        if let Some(thread) = thread {
            self.threads[thread].transcript.push(Entry::Call(id));
        }
        match outcome {
            Outcome::Allow => self.calls[id].status = CallStatus::Ran(self.run(id)),
            Outcome::Ask => self.prompts.push(Prompt { kind: PromptKind::Approval(id), thread }),
        }
        self.log(id);
    }

    fn log(&self, id: CallId) {
        let call = &self.calls[id];
        println!(
            "activity {id} {} {} {} [{}] {}",
            call.caller.name(),
            call.action.name(),
            call.decision.outcome.name(),
            call.decision.by,
            call.status_text()
        );
    }

    fn run(&mut self, id: CallId) -> String {
        let thread = self.calls[id].thread;
        match self.calls[id].action.clone() {
            Action::ThreadStart { agent, prompt } => {
                let child = self.add_thread(agent, prompt.clone(), thread.map_or(Parent::User, Parent::Thread));
                self.threads[child].mailbox.push_back(Message::Prompt(prompt));
                format!("Started a thread with {}.", agent.name())
            }
            Action::UserAsk { question, options } => {
                let asker = thread.expect("agents call from a thread");
                self.questions.push(Question { asker, text: question, options, notes: vec![], with: Holder::User });
                self.route(self.questions.len() - 1, asker)
            }
            Action::QuestionPass { question, note } => {
                let from = thread.expect("agents call from a thread");
                self.questions[question].notes.push((self.threads[from].agent, note));
                self.route(question, from)
            }
            Action::GitPush { branch, commit } => format!("Pushed {commit} to {branch} of {REPO}."),
            Action::PolicySet { preset } => {
                self.policy.workspace.preset = Some(preset);
                format!("{WORKSPACE} now uses the {} preset.", preset.name())
            }
        }
    }

    fn finish(&mut self, id: CallId, ran: bool, text: String) {
        let call = &mut self.calls[id];
        call.status = if ran { CallStatus::Ran(text.clone()) } else { CallStatus::Failed(text.clone()) };
        if let Some(thread) = call.thread {
            let action = call.action.name();
            self.threads[thread].mailbox.push_back(Message::Result { action, ran, text });
        }
        self.log(id);
    }

    fn route(&mut self, question: QuestionId, from: ThreadId) -> String {
        let mut below = from;
        loop {
            match self.threads[below].parent {
                Parent::Thread(parent) if self.threads[parent].state == ThreadState::Closed => below = parent,
                Parent::Thread(parent) => {
                    let q = &mut self.questions[question];
                    q.with = Holder::Thread(parent);
                    let message =
                        Message::Question { id: question, from: self.threads[q.asker].agent, text: q.text.clone() };
                    self.threads[parent].mailbox.push_back(message);
                    return format!("The question went to {}.", self.threads[parent].agent.name());
                }
                Parent::User => {
                    self.questions[question].with = Holder::User;
                    self.prompts.push(Prompt { kind: PromptKind::Question(question), thread: Some(below) });
                    return "The question went to you.".into();
                }
            }
        }
    }

    fn prompt_owner(&self, prompt: Prompt) -> Option<ThreadId> {
        match prompt.kind {
            PromptKind::Approval(call) => self.calls[call].thread,
            PromptKind::Question(question) => Some(self.questions[question].asker),
        }
    }
}

fn incoming(message: &Message, from: &str) -> Entry {
    let (from, text) = match message {
        Message::Prompt(text) => (from.to_string(), text.clone()),
        Message::Result { action, ran: true, text } => (format!("{action} approved"), text.clone()),
        Message::Result { action, ran: false, text } => (format!("{action} failed"), text.clone()),
        Message::Question { from, text, .. } => (format!("question from {}", from.name()), text.clone()),
        Message::Answer { answer } => ("your answer".into(), answer.clone()),
        Message::Report { from, text } => (format!("report from {}", from.name()), text.clone()),
    };
    Entry::Incoming { from, text }
}
