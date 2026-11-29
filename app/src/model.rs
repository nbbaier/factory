pub const WORKSPACE: &str = "swiftvm";
pub const REPO: &str = "website";

pub type ThreadId = usize;
pub type CallId = usize;
pub type QuestionId = usize;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Agent {
    Lead,
    Worker,
}

impl Agent {
    pub fn name(self) -> &'static str {
        match self {
            Agent::Lead => "lead",
            Agent::Worker => "worker",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Caller {
    User,
    Agent(Agent),
}

impl Caller {
    pub fn name(self) -> &'static str {
        match self {
            Caller::User => "user",
            Caller::Agent(agent) => agent.name(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Preset {
    Supervised,
    Autonomous,
}

impl Preset {
    pub fn name(self) -> &'static str {
        match self {
            Preset::Supervised => "supervised",
            Preset::Autonomous => "autonomous",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fact {
    ProtectedBranch,
    Approved,
}

impl Fact {
    pub fn name(self) -> &'static str {
        match self {
            Fact::ProtectedBranch => "protected_branch",
            Fact::Approved => "approved",
        }
    }
}

#[derive(Clone, Debug)]
pub struct GitFacts {
    pub branch: String,
    pub commit: String,
    pub protected_branch: bool,
    pub approved: bool,
}

#[derive(Clone, Debug)]
pub struct Facts {
    pub git: Option<GitFacts>,
}

impl Facts {
    pub fn get(&self, fact: Fact) -> Option<bool> {
        let git = self.git.as_ref()?;
        Some(match fact {
            Fact::ProtectedBranch => git.protected_branch,
            Fact::Approved => git.approved,
        })
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![format!("workspace {WORKSPACE}")];
        if let Some(git) = &self.git {
            lines.push(format!("branch {}", git.branch));
            lines.push(format!("commit {}", git.commit));
            lines.push(format!("protected_branch {}", git.protected_branch));
            lines.push(format!("approved {}", git.approved));
        }
        lines
    }
}

#[derive(Clone, Debug)]
pub enum Action {
    ThreadStart { agent: Agent, prompt: String },
    UserAsk { question: String, options: Vec<String> },
    QuestionPass { question: QuestionId, note: String },
    GitPush { branch: String, commit: String },
    PolicySet { preset: Preset },
}

pub struct Approval {
    pub title: String,
    pub if_approve: String,
    pub if_reject: String,
    pub verb: &'static str,
}

impl Action {
    pub fn name(&self) -> &'static str {
        match self {
            Action::ThreadStart { .. } => "thread.start",
            Action::UserAsk { .. } => "user.ask",
            Action::QuestionPass { .. } => "question.pass",
            Action::GitPush { .. } => "git.push",
            Action::PolicySet { .. } => "policy.set",
        }
    }

    pub fn is_protected(&self) -> bool {
        matches!(self, Action::PolicySet { .. })
    }

    pub fn lifts_protection(&self, facts: &Facts) -> bool {
        matches!(self, Action::GitPush { .. }) && facts.get(Fact::ProtectedBranch) == Some(true)
    }

    pub fn facts(&self) -> Facts {
        match self {
            Action::GitPush { branch, commit } => Facts {
                git: Some(GitFacts {
                    branch: branch.clone(),
                    commit: commit.clone(),
                    protected_branch: branch == "main",
                    approved: false,
                }),
            },
            Action::ThreadStart { .. }
            | Action::UserAsk { .. }
            | Action::QuestionPass { .. }
            | Action::PolicySet { .. } => Facts { git: None },
        }
    }

    pub fn parameters(&self) -> String {
        match self {
            Action::ThreadStart { agent, prompt } => format!("agent {}, \"{prompt}\"", agent.name()),
            Action::UserAsk { question, .. } => format!("\"{question}\""),
            Action::QuestionPass { question, note } => format!("question {question}, \"{note}\""),
            Action::GitPush { branch, commit } => format!("{commit} to {branch} of {REPO}"),
            Action::PolicySet { preset } => format!("{WORKSPACE} preset {}", preset.name()),
        }
    }

    pub fn approval(&self, caller: Caller) -> Approval {
        let who = caller.name();
        match self {
            Action::ThreadStart { .. } | Action::UserAsk { .. } | Action::QuestionPass { .. } => Approval {
                title: format!("{who} asks to call {}", self.name()),
                if_approve: format!("{} runs with {}", self.name(), self.parameters()),
                if_reject: format!("{} fails", self.name()),
                verb: "Approve",
            },
            Action::GitPush { branch, commit } => Approval {
                title: format!("{who} asks to push {commit} to {branch}"),
                if_approve: format!("Pushes {commit} to {branch} of {REPO}"),
                if_reject: "The push fails. Nothing leaves the machine.".into(),
                verb: "Approve and push",
            },
            Action::PolicySet { preset } => Approval {
                title: format!("{who} asks to switch {WORKSPACE} to the {} preset", preset.name()),
                if_approve: format!(
                    "Writes preset = \"{}\" to workspaces/{WORKSPACE}/policy.toml",
                    preset.name()
                ),
                if_reject: format!("{WORKSPACE} keeps its policy"),
                verb: "Approve and change policy",
            },
        }
    }
}
