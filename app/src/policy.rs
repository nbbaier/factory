use crate::model::{Action, Agent, Caller, Fact, Facts, Preset};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Allow,
    Ask,
}

impl Outcome {
    pub fn name(self) -> &'static str {
        match self {
            Outcome::Allow => "allow",
            Outcome::Ask => "ask",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub action: &'static str,
    pub caller: Option<Agent>,
    pub when: Vec<(Fact, bool)>,
    pub outcome: Outcome,
}

impl Rule {
    fn allow(action: &'static str) -> Self {
        Rule { action, caller: None, when: vec![], outcome: Outcome::Allow }
    }

    fn matches(&self, caller: Agent, action: &Action, facts: &Facts) -> bool {
        let name_matches = match self.action.strip_suffix('*') {
            Some(prefix) => action.name().starts_with(prefix),
            None => action.name() == self.action,
        };
        name_matches
            && self.caller.is_none_or(|c| c == caller)
            && self.when.iter().all(|&(fact, want)| facts.get(fact) == Some(want))
    }

    pub fn condition(&self) -> String {
        self.when
            .iter()
            .map(|&(fact, want)| format!("{}{}", if want { "" } else { "!" }, fact.name()))
            .collect::<Vec<_>>()
            .join(" && ")
    }

    pub fn summary(&self) -> String {
        let mut text = self.action.to_string();
        if let Some(caller) = self.caller {
            text += &format!(" by {}", caller.name());
        }
        if !self.when.is_empty() {
            text += &format!(" when {}", self.condition());
        }
        format!("{text} → {}", self.outcome.name())
    }

    pub fn toml(&self) -> String {
        let mut text = format!("[[rule]]\naction  = \"{}\"\n", self.action);
        if let Some(caller) = self.caller {
            text += &format!("caller  = \"{}\"\n", caller.name());
        }
        if !self.when.is_empty() {
            text += &format!("when    = \"{}\"\n", self.condition());
        }
        text + &format!("outcome = \"{}\"", self.outcome.name())
    }
}

pub fn preset_rules(preset: Preset) -> Vec<Rule> {
    let push_when = match preset {
        Preset::Supervised => vec![(Fact::Approved, true), (Fact::ProtectedBranch, false)],
        Preset::Autonomous => vec![(Fact::ProtectedBranch, false)],
    };
    vec![
        Rule::allow("thread.start"),
        Rule::allow("user.ask"),
        Rule::allow("question.*"),
        Rule { action: "git.push", caller: None, when: push_when, outcome: Outcome::Allow },
    ]
}

pub struct Layer {
    pub path: &'static str,
    pub preset: Option<Preset>,
    pub rules: Vec<Rule>,
}

impl Layer {
    fn decide(&self, caller: Agent, action: &Action, facts: &Facts) -> Option<Decision> {
        if let Some(rule) = self.rules.iter().find(|r| r.matches(caller, action, facts)) {
            return Some(Decision { outcome: rule.outcome, by: format!("{}: {}", self.path, rule.summary()) });
        }
        let preset = self.preset?;
        preset_rules(preset).into_iter().find(|r| r.matches(caller, action, facts)).map(|rule| Decision {
            outcome: rule.outcome,
            by: format!("{} ({}): {}", self.path, preset.name(), rule.summary()),
        })
    }

    pub fn toml(&self) -> String {
        let mut parts = vec![];
        if let Some(preset) = self.preset {
            parts.push(format!("preset = \"{}\"", preset.name()));
        }
        parts.extend(self.rules.iter().map(Rule::toml));
        if parts.is_empty() {
            "# no preset and no rules".into()
        } else {
            parts.join("\n\n")
        }
    }
}

#[derive(Clone, Debug)]
pub struct Decision {
    pub outcome: Outcome,
    pub by: String,
}

pub struct Policy {
    pub workspace: Layer,
    pub global: Layer,
}

impl Policy {
    pub fn new() -> Self {
        Policy {
            workspace: Layer { path: "workspaces/swiftvm/policy.toml", preset: None, rules: vec![] },
            global: Layer { path: "~/Factory/policy.toml", preset: Some(Preset::Supervised), rules: vec![] },
        }
    }

    pub fn decide(&self, caller: Caller, action: &Action, facts: &Facts) -> Decision {
        let Caller::Agent(agent) = caller else {
            return Decision { outcome: Outcome::Allow, by: "a call by user always runs".into() };
        };
        if action.is_protected() {
            return Decision { outcome: Outcome::Ask, by: "protected action".into() };
        }
        [&self.workspace, &self.global]
            .into_iter()
            .find_map(|layer| layer.decide(agent, action, facts))
            .unwrap_or(Decision { outcome: Outcome::Ask, by: "no rule matched".into() })
    }
}

pub fn workspace_rule(agent: Agent, action: &Action, facts: &Facts) -> Rule {
    let when = if facts.git.is_some() && !action.lifts_protection(facts) {
        vec![(Fact::ProtectedBranch, false)]
    } else {
        vec![]
    };
    Rule { action: action.name(), caller: Some(agent), when, outcome: Outcome::Allow }
}
