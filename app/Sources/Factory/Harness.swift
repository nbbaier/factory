import Foundation

enum Step {
    case say(String)
    case call(Action, reason: String)
}

enum Harness {
    static let suggestions = [
        "Push the fix",
        "Push the fix to main",
        "Review every new pull request",
        "Spike the PDF export",
        "Switch to autonomous",
    ]

    static func turn(agent: String, thread: ThreadID, on incoming: Incoming) -> [Step] {
        agent == "worker" ? worker(incoming) : lead(thread: thread, incoming)
    }

    private static func lead(thread: ThreadID, _ incoming: Incoming) -> [Step] {
        switch incoming {
        case .message(_, let text):
            let text = text.lowercased()
            if text.contains("autonomous") || text.contains("supervised") {
                let preset: Preset = text.contains("autonomous") ? .autonomous : .supervised
                return [
                    .say("I'll switch swiftvm to the \(preset.rawValue) preset."),
                    .call(.policySet(preset: preset), reason: "You asked to change how much I do alone"),
                ]
            }
            if text.contains("push") {
                let branch = text.contains("main") ? "main" : "fix-login"
                let commit = commit(for: thread)
                return [
                    .say("Committed the fix as \(commit) on factory/\(thread)."),
                    .call(.gitPush(repo: "website", branch: branch, commit: commit), reason: "You asked me to push the fix"),
                ]
            }
            if text.contains("pull request") || text.contains("trigger") {
                return [
                    .say("I'll add a trigger that starts a review for each new pull request."),
                    .call(.triggerSet(on: "github.pr.opened", call: "job.create"), reason: "You asked for a review of every new pull request"),
                ]
            }
            if text.contains("spike") {
                return [
                    .say("Handing the spike to worker in a thread of its own."),
                    .call(
                        .threadStart(agent: "worker", title: "PDF export spike", prompt: "Spike the PDF export for invoices."),
                        reason: "A spike runs well in its own thread"
                    ),
                ]
            }
            return [.say("I'm a scripted stand-in for Codex. Ask me to push the fix, review every new pull request, spike the PDF export, or switch this workspace to autonomous.")]
        case .result(let action, let result):
            switch result {
            case .ran(let summary): return [.say("\(summary).")]
            case .rejected(let why): return [.say("\(action.name) did not run, \(why). I'll leave it there.")]
            case .denied: return [.say("Policy denied \(action.name).")]
            }
        case .report(let from, let text):
            return [.say("\(from) reports: \(text)")]
        case .question(let question):
            let pick = question.options.first ?? "the first option"
            return [.call(.questionPass(question.id, note: "This is a product choice, so it's yours. I'd pick \(pick)."), reason: "Only you can make this choice")]
        case .answer(let text):
            return [.say("Going with \(text).")]
        }
    }

    private static func commit(for thread: ThreadID) -> String {
        let hash = thread.utf8.reduce(UInt32(2_166_136_261)) { ($0 ^ UInt32($1)) &* 16_777_619 }
        return String(String(hash, radix: 16).prefix(7))
    }

    private static func worker(_ incoming: Incoming) -> [Step] {
        switch incoming {
        case .message:
            return [
                .say("Comparing PDF libraries for the invoice export."),
                .call(
                    .userAsk(question: "Which PDF library should the spike use?", options: ["WeasyPrint", "Headless Chrome", "PDFKit"]),
                    reason: "The library decides how the spike is built"
                ),
            ]
        case .answer(let text):
            return [.say("Built the spike with \(text). It renders a two-page invoice, and the preview runs on port 3000.")]
        case .result, .report, .question:
            return []
        }
    }
}
