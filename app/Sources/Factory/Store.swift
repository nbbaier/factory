import Foundation
import Observation

enum Selection: Hashable {
    case inbox, activity, policy, newThread
    case thread(ThreadID)
}

enum Verdict {
    case allowOnce, allowWorkspace, reject
}

struct TreeRow: Identifiable {
    let thread: AgentThread
    let depth: Int

    var id: ThreadID { thread.id }
}

@MainActor
@Observable
final class Store {
    let workspace = "swiftvm"
    let protectedBranches = ["main", "release/*"]
    var selection: Selection? = .newThread
    private(set) var threads: [ThreadID: AgentThread] = [:]
    private(set) var threadOrder: [ThreadID] = []
    private(set) var calls: [CallRecord] = []
    private(set) var prompts: [Prompt] = []
    private(set) var questions: [QuestionID: Question] = [:]
    private(set) var flagged: [CallID] = []
    private(set) var layers = [
        Layer(id: "swiftvm", file: "workspaces/swiftvm/policy.toml"),
        Layer(id: "global", file: "~/Factory/policy.toml", preset: .supervised),
    ]
    private var approvedCommits: Set<String> = []
    private var lastID = 0

    var workspaceLayer: Layer { layers[0] }

    var openThread: ThreadID? {
        guard case .thread(let id) = selection else { return nil }
        return id
    }

    var inboxPrompts: [Prompt] {
        prompts.filter { $0.state == .open && $0.thread != openThread }
    }

    var inboxCount: Int { inboxPrompts.count + flagged.count }

    var tree: [TreeRow] {
        func rows(under parent: Parent, depth: Int) -> [TreeRow] {
            threadOrder.compactMap { threads[$0] }
                .filter { $0.parent == parent }
                .flatMap { [TreeRow(thread: $0, depth: depth)] + rows(under: .thread($0.id), depth: depth + 1) }
        }
        return rows(under: .user, depth: 0) + rows(under: .trigger, depth: 0)
    }

    func call(_ id: CallID) -> CallRecord? { calls.first { $0.id == id } }
    func prompt(_ id: PromptID) -> Prompt? { prompts.first { $0.id == id } }

    func send(_ text: String) {
        let text = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !text.isEmpty else { return }
        if let thread = openThread {
            perform(.threadSend(thread, text: text), by: .user)
        } else {
            perform(.threadStart(agent: "lead", title: text, prompt: text), by: .user)
            selection = threadOrder.last.map(Selection.thread)
        }
    }

    func decide(_ promptID: PromptID, _ verdict: Verdict) {
        guard let index = prompts.firstIndex(where: { $0.id == promptID }), prompts[index].state == .open,
              case .approval(let callID) = prompts[index].kind,
              let callIndex = calls.firstIndex(where: { $0.id == callID }) else { return }
        let call = calls[callIndex].call
        let result: CallResult
        switch verdict {
        case .reject:
            prompts[index].state = .answered("Rejected")
            result = .rejected("you rejected it")
        case .allowOnce, .allowWorkspace:
            if case .allowWorkspace = verdict {
                layers[0].rules.append(Policy.scopedRule(for: call))
                prompts[index].state = .answered("Allowed in \(workspace)")
            } else {
                prompts[index].state = .answered("Allowed once")
            }
            if case .gitPush(_, _, let commit) = call.action { approvedCommits.insert(commit) }
            result = .ran(execute(call))
        }
        calls[callIndex].result = result
        if let thread = call.thread { deliver(.result(call.action, result), to: thread) }
    }

    func reply(_ promptID: PromptID, _ text: String) {
        let text = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !text.isEmpty, let index = prompts.firstIndex(where: { $0.id == promptID }), prompts[index].state == .open,
              case .question(let questionID) = prompts[index].kind, let question = questions[questionID] else { return }
        prompts[index].state = .answered(text)
        questions[questionID]?.answer = text
        deliver(.answer(text), to: question.askedBy)
    }

    func markSeen(_ id: CallID) {
        flagged.removeAll { $0 == id }
    }

    func perform(_ action: Action, by caller: Caller, in thread: ThreadID? = nil, reason: String? = nil) {
        let call = Call(id: nextID("c"), action: action, caller: caller, thread: thread, reason: reason, facts: facts(for: action), time: .now)
        let decision = Policy.decide(call, layers: layers)
        calls.append(CallRecord(call: call, decision: decision))
        if let thread { threads[thread]?.transcript.append(Entry(kind: .call(call.id))) }
        switch decision.outcome {
        case .allow:
            finish(call.id, .ran(execute(call)))
        case .notify:
            finish(call.id, .ran(execute(call)))
            flagged.append(call.id)
        case .deny:
            finish(call.id, .denied)
            if let thread { deliver(.result(action, .denied), to: thread) }
        case .ask:
            raise(.approval(call.id), in: thread)
        }
    }

    private func finish(_ id: CallID, _ result: CallResult) {
        guard let index = calls.firstIndex(where: { $0.id == id }) else { return }
        calls[index].result = result
    }

    private func facts(for action: Action) -> Facts {
        var facts: Facts = ["workspace": .text(workspace), "external_text": .flag(false), "read_only": .flag(false)]
        if case .gitPush(let repo, let branch, let commit) = action {
            facts["repo"] = .text(repo)
            facts["branch"] = .text(branch)
            facts["commit"] = .text(commit)
            facts["protected_branch"] = .flag(protectedBranches.contains { pattern in
                pattern == branch || (pattern.hasSuffix("/*") && branch.hasPrefix(pattern.dropLast()))
            })
            facts["approved"] = .flag(approvedCommits.contains(commit))
        }
        return facts
    }

    private func execute(_ call: Call) -> String {
        switch call.action {
        case .threadStart(let agent, let title, let prompt):
            let id = uniqueThreadID(for: title)
            let parent: Parent = call.thread.map(Parent.thread) ?? (call.caller == .trigger ? .trigger : .user)
            threads[id] = AgentThread(id: id, title: title, agent: agent, parent: parent)
            threadOrder.append(id)
            deliver(.message(from: call.caller == .user ? "you" : call.caller.name, text: prompt), to: id)
            return "Started thread \(id) with \(agent)"
        case .threadSend(let id, let text):
            deliver(.message(from: call.caller == .user ? "you" : call.caller.name, text: text), to: id)
            return "Sent to \(id)"
        case .threadClose(let id):
            close(id)
            return "Closed \(id)"
        case .threadReopen(let id):
            threads[id]?.state = .idle
            return "Reopened \(id)"
        case .userAsk(let text, let options):
            guard let asker = call.thread else { return "No thread to ask from" }
            let question = Question(id: nextID("q"), askedBy: asker, text: text, options: options)
            questions[question.id] = question
            route(question.id, above: asker)
            return "Asked \"\(text)\""
        case .questionPass(let id, let note):
            guard let holder = call.thread else { return "No thread to pass from" }
            questions[id]?.notes.append(Note(agent: call.caller.name, text: note))
            route(id, above: holder)
            return "Passed the question on"
        case .gitPush(let repo, let branch, let commit):
            return "Pushed \(commit) to \(branch) of \(repo)"
        case .triggerSet(let on, let action):
            return "Wrote a trigger: on \(on), call \(action)"
        case .policySet(let preset):
            layers[0].preset = preset
            return "\(workspace) now uses the \(preset?.rawValue ?? "global") preset"
        }
    }

    private func deliver(_ incoming: Incoming, to id: ThreadID) {
        guard let thread = threads[id], thread.state != .closed else { return }
        threads[id]?.transcript.append(Entry(kind: entry(for: incoming)))
        threads[id]?.queue.append(incoming)
        if thread.state != .running {
            threads[id]?.state = .running
            Task { await runTurns(id) }
        }
    }

    private func runTurns(_ id: ThreadID) async {
        while let thread = threads[id], thread.state == .running, let incoming = thread.queue.first {
            threads[id]?.queue.removeFirst()
            for step in Harness.turn(agent: thread.agent, thread: id, on: incoming) {
                try? await Task.sleep(for: .milliseconds(600))
                guard threads[id]?.state == .running else { return }
                switch step {
                case .say(let text):
                    threads[id]?.transcript.append(Entry(kind: .agent(text)))
                case .call(let action, let reason):
                    perform(action, by: .agent(thread.agent), in: id, reason: reason)
                }
            }
        }
        guard let thread = threads[id], thread.state == .running else { return }
        let waits = prompts.contains { $0.thread == id && $0.state == .open }
            || questions.values.contains { $0.askedBy == id && $0.answer == nil }
        threads[id]?.state = waits ? .waiting : .idle
        if !waits, case .thread(let parent) = thread.parent, let report = thread.lastAgentMessage {
            deliver(.report(from: id, text: report), to: parent)
        }
    }

    private func route(_ id: QuestionID, above thread: ThreadID) {
        var parent = threads[thread]?.parent ?? .user
        while case .thread(let above) = parent, threads[above]?.state == .closed {
            parent = threads[above]?.parent ?? .user
        }
        switch parent {
        case .thread(let holder):
            questions[id]?.holder = .thread(holder)
            if let question = questions[id] { deliver(.question(question), to: holder) }
        case .user, .trigger:
            questions[id]?.holder = .user
            raise(.question(id), in: questions[id]?.askedBy)
        }
    }

    private func raise(_ kind: Prompt.Kind, in thread: ThreadID?) {
        let prompt = Prompt(id: nextID("p"), thread: thread, kind: kind)
        prompts.append(prompt)
        if let thread { threads[thread]?.transcript.append(Entry(kind: .prompt(prompt.id))) }
    }

    private func close(_ id: ThreadID) {
        threads[id]?.state = .closed
        threads[id]?.queue = []
        for index in prompts.indices where prompts[index].thread == id && prompts[index].state == .open {
            prompts[index].state = .withdrawn
            if case .approval(let callID) = prompts[index].kind {
                finish(callID, .rejected("withdrawn when its thread closed"))
            }
        }
        for question in questions.values where question.holder == .thread(id) && question.answer == nil {
            route(question.id, above: id)
        }
    }

    private func entry(for incoming: Incoming) -> Entry.Kind {
        switch incoming {
        case .message(let from, let text): from == "you" ? .you(text) : .arrived(label: "From \(from)", text: text)
        case .result(let action, let result): .arrived(label: "Result of \(action.name)", text: result.summary)
        case .report(let from, let text): .arrived(label: "Report from \(from)", text: text)
        case .question(let question): .arrived(label: "Question from \(question.askedBy)", text: question.text)
        case .answer(let text): .arrived(label: "Answer", text: text)
        }
    }

    private func uniqueThreadID(for title: String) -> ThreadID {
        let words = title.lowercased().split { !$0.isLetter && !$0.isNumber }.prefix(4)
        let base = words.isEmpty ? "thread" : words.joined(separator: "-")
        var id = base
        var suffix = 2
        while threads[id] != nil {
            id = "\(base)-\(suffix)"
            suffix += 1
        }
        return id
    }

    private func nextID(_ prefix: String) -> String {
        lastID += 1
        return "\(prefix)\(lastID)"
    }
}
