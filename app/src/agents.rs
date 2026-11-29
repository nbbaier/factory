use crate::model::{Action, Agent, Preset, QuestionId};

#[derive(Clone, Debug)]
pub enum Message {
    Prompt(String),
    Result { action: &'static str, ran: bool, text: String },
    Question { id: QuestionId, from: Agent, text: String },
    Answer { answer: String },
    Report { from: Agent, text: String },
}

#[derive(Clone, Debug)]
pub enum Step {
    Say(String),
    Call { action: Action, reason: String },
}

pub const SUGGESTIONS: [&str; 4] =
    ["Push the fix to main", "Push the fix", "Spike the PDF export", "Switch to autonomous"];

const PDF_LIBRARIES: [&str; 3] = ["WeasyPrint", "Typst", "wkhtmltopdf"];

fn say(text: impl Into<String>) -> Step {
    Step::Say(text.into())
}

fn call(action: Action, reason: &str) -> Step {
    Step::Call { action, reason: reason.into() }
}

pub fn respond(agent: Agent, message: &Message, commit: &str) -> Vec<Step> {
    match agent {
        Agent::Lead => lead(message, commit),
        Agent::Worker => worker(message),
    }
}

fn lead(message: &Message, commit: &str) -> Vec<Step> {
    match message {
        Message::Prompt(text) => {
            let text = text.to_lowercase();
            if let Some(preset) = [Preset::Autonomous, Preset::Supervised].into_iter().find(|p| text.contains(p.name())) {
                vec![
                    say(format!("I'll switch swiftvm to the {} preset.", preset.name())),
                    call(Action::PolicySet { preset }, "You asked me to change the workspace's preset."),
                ]
            } else if text.contains("push") {
                let branch = if text.contains("main") { "main" } else { "fix-login" };
                vec![
                    say(format!("I'll push the login fix to {branch}.")),
                    call(
                        Action::GitPush { branch: branch.into(), commit: commit.into() },
                        "The login fix is committed and its tests pass.",
                    ),
                ]
            } else if text.contains("spike") {
                vec![
                    say("Handing the spike to worker."),
                    call(
                        Action::ThreadStart { agent: Agent::Worker, prompt: "Spike the PDF export".into() },
                        "The spike is separate work.",
                    ),
                ]
            } else {
                vec![say(
                    "I can push the fix (to fix-login, or to main), spike the PDF export, or switch to the autonomous or supervised preset.",
                )]
            }
        }
        Message::Result { ran: true, text, .. } => vec![say(text.clone())],
        Message::Result { action, ran: false, text } => vec![say(format!("{action} did not run: {text}."))],
        Message::Answer { .. } => vec![],
        Message::Question { id, from, .. } => vec![call(
            Action::QuestionPass { question: *id, note: format!("I don't know which library you prefer, so {} needs you.", from.name()) },
            "Only you know the answer.",
        )],
        Message::Report { from, text } => vec![say(format!("{} reports: {text}", from.name()))],
    }
}

fn worker(message: &Message) -> Vec<Step> {
    match message {
        Message::Prompt(_) => vec![call(
            Action::UserAsk {
                question: "Which PDF library should the spike use?".into(),
                options: PDF_LIBRARIES.map(String::from).to_vec(),
            },
            "The library decides the rest of the spike.",
        )],
        Message::Answer { answer } => vec![say(format!("Built the spike with {answer}. The invoice renders to PDF."))],
        Message::Result { .. } | Message::Question { .. } | Message::Report { .. } => vec![],
    }
}
