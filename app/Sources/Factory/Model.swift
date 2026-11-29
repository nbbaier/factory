import Foundation

typealias ThreadID = String
typealias CallID = String
typealias PromptID = String
typealias QuestionID = String

enum Caller: Hashable {
    case user
    case agent(String)
    case trigger

    var name: String {
        switch self {
        case .user: "user"
        case .agent(let name): name
        case .trigger: "trigger"
        }
    }
}

enum FactValue: Hashable {
    case flag(Bool)
    case text(String)

    var display: String {
        switch self {
        case .flag(let value): String(value)
        case .text(let value): value
        }
    }
}

typealias Facts = [String: FactValue]

enum Action {
    case threadStart(agent: String, title: String, prompt: String)
    case threadSend(ThreadID, text: String)
    case threadClose(ThreadID)
    case threadReopen(ThreadID)
    case userAsk(question: String, options: [String])
    case questionPass(QuestionID, note: String)
    case gitPush(repo: String, branch: String, commit: String)
    case triggerSet(on: String, call: String)
    case policySet(preset: Preset?)

    var name: String {
        switch self {
        case .threadStart: "thread.start"
        case .threadSend: "thread.send"
        case .threadClose: "thread.close"
        case .threadReopen: "thread.reopen"
        case .userAsk: "user.ask"
        case .questionPass: "question.pass"
        case .gitPush: "git.push"
        case .triggerSet: "trigger.set"
        case .policySet: "policy.set"
        }
    }

    var summary: String {
        switch self {
        case .threadStart(let agent, let title, _): "\(agent): \(title)"
        case .threadSend(let thread, _), .threadClose(let thread), .threadReopen(let thread): thread
        case .userAsk(let question, _): question
        case .questionPass(_, let note): note
        case .gitPush(let repo, let branch, let commit): "\(commit) to \(branch) of \(repo)"
        case .triggerSet(let on, let call): "on \(on), call \(call)"
        case .policySet(let preset): "preset = \(preset?.rawValue ?? "none")"
        }
    }

    var isProtected: Bool { Policy.protectedActions.contains(name) }

    func approval(_ facts: Facts) -> Approval {
        switch self {
        case .gitPush(let repo, let branch, let commit):
            Approval(
                title: "asks to push \(commit) to \(branch)",
                ifApproved: "Pushes commit \(commit) to \(branch) of \(repo), and approves the commit",
                ifRejected: "Nothing is pushed. The commit stays on its branch",
                verb: "Approve and push",
                shownFacts: ["repo", "branch", "protected_branch", "approved"],
                keeps: ["repo"],
                liftsProtection: facts["protected_branch"] == .flag(true)
            )
        case .triggerSet(let on, let call):
            Approval(
                title: "asks to add a trigger",
                ifApproved: "triggers.toml gets a trigger: on \(on), call \(call)",
                ifRejected: "No trigger is written",
                verb: "Write trigger",
                shownFacts: ["workspace"]
            )
        case .policySet(let preset):
            Approval(
                title: "asks to change the policy",
                ifApproved: "workspaces/swiftvm/policy.toml uses preset = \"\(preset?.rawValue ?? "none")\"",
                ifRejected: "The policy stays as it is",
                verb: "Change policy",
                shownFacts: ["workspace"]
            )
        case .threadStart, .threadSend, .threadClose, .threadReopen, .userAsk, .questionPass:
            Approval(
                title: "asks to call \(name)",
                ifApproved: "\(name) runs: \(summary)",
                ifRejected: "\(name) fails",
                verb: "Allow once",
                shownFacts: ["workspace"]
            )
        }
    }
}

struct Approval {
    let title: String
    let ifApproved: String
    let ifRejected: String
    let verb: String
    let shownFacts: [String]
    var keeps: [String] = []
    var liftsProtection = false
}

struct Call: Identifiable {
    let id: CallID
    let action: Action
    let caller: Caller
    let thread: ThreadID?
    let reason: String?
    let facts: Facts
    let time: Date
}

enum CallResult: Equatable {
    case ran(String)
    case rejected(String)
    case denied

    var summary: String {
        switch self {
        case .ran(let result): result
        case .rejected(let why): "Rejected: \(why)"
        case .denied: "Denied by policy"
        }
    }
}

struct CallRecord: Identifiable {
    let call: Call
    let decision: Decision
    var result: CallResult?

    var id: CallID { call.id }
}

enum ThreadState: String {
    case running, waiting, idle, closed
}

enum Parent: Hashable {
    case user
    case thread(ThreadID)
    case trigger
}

struct Entry: Identifiable {
    enum Kind {
        case you(String)
        case agent(String)
        case arrived(label: String, text: String)
        case call(CallID)
        case prompt(PromptID)
    }

    let id = UUID()
    let kind: Kind
}

struct AgentThread: Identifiable {
    let id: ThreadID
    let title: String
    let agent: String
    let parent: Parent
    var state: ThreadState = .idle
    var transcript: [Entry] = []
    var queue: [Incoming] = []

    var lastAgentMessage: String? {
        for entry in transcript.reversed() {
            if case .agent(let text) = entry.kind { return text }
        }
        return nil
    }
}

enum Incoming {
    case message(from: String, text: String)
    case result(Action, CallResult)
    case report(from: ThreadID, text: String)
    case question(Question)
    case answer(String)
}

struct Note: Identifiable {
    let id = UUID()
    let agent: String
    let text: String
}

enum Holder: Equatable {
    case thread(ThreadID)
    case user
}

struct Question: Identifiable {
    let id: QuestionID
    let askedBy: ThreadID
    let text: String
    let options: [String]
    var notes: [Note] = []
    var holder: Holder = .user
    var answer: String?
}

enum PromptState: Equatable {
    case open
    case answered(String)
    case withdrawn
}

struct Prompt: Identifiable {
    enum Kind {
        case approval(CallID)
        case question(QuestionID)
    }

    let id: PromptID
    let thread: ThreadID?
    let kind: Kind
    var state: PromptState = .open
}
