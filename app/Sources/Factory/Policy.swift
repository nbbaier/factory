import Foundation

enum Outcome: String {
    case allow, notify, ask, deny
}

enum Preset: String, CaseIterable, Identifiable {
    case supervised, autonomous

    var id: String { rawValue }

    var rules: [Rule] {
        switch self {
        case .supervised: Policy.supervised
        case .autonomous: Policy.autonomous
        }
    }
}

struct Condition: Hashable {
    let fact: String
    let value: FactValue

    static func flag(_ fact: String, _ value: Bool = true) -> Condition {
        Condition(fact: fact, value: .flag(value))
    }

    var toml: String {
        switch value {
        case .flag(true): fact
        case .flag(false): "!\(fact)"
        case .text(let text): "\(fact) == '\(text)'"
        }
    }
}

struct Rule: Identifiable, Hashable {
    let id = UUID()
    let actions: [String]
    var caller: String?
    var when: [Condition] = []
    let outcome: Outcome

    func matches(_ call: Call) -> Bool {
        let name = call.action.name
        let actionMatches = actions.contains { pattern in
            pattern == "*" || pattern == name || (pattern.hasSuffix(".*") && name.hasPrefix(pattern.dropLast()))
        }
        return actionMatches
            && (caller == nil || caller == call.caller.name)
            && when.allSatisfy { call.facts[$0.fact] == $0.value }
    }

    var summary: String {
        var text = actions.joined(separator: ", ")
        if let caller { text += " by \(caller)" }
        if !when.isEmpty { text += " when \(when.map(\.toml).joined(separator: " && "))" }
        return "\(text): \(outcome.rawValue)"
    }

    var toml: String {
        let action = actions.count == 1
            ? "\"\(actions[0])\""
            : "[" + actions.map { "\"\($0)\"" }.joined(separator: ", ") + "]"
        var lines = ["[[rule]]", "action  = \(action)"]
        if let caller { lines.append("caller  = \"\(caller)\"") }
        if !when.isEmpty { lines.append("when    = \"\(when.map(\.toml).joined(separator: " && "))\"") }
        lines.append("outcome = \"\(outcome.rawValue)\"")
        return lines.joined(separator: "\n")
    }
}

struct Layer: Identifiable {
    let id: String
    let file: String
    var preset: Preset?
    var rules: [Rule] = []

    var effectiveRules: [Rule] { rules + (preset?.rules ?? []) }

    var toml: String {
        var parts: [String] = []
        if let preset { parts.append("preset = \"\(preset.rawValue)\"") }
        parts += rules.map(\.toml)
        return parts.isEmpty ? "# no rules" : parts.joined(separator: "\n\n")
    }
}

struct Decision {
    let outcome: Outcome
    let why: String
}

enum Policy {
    static let protectedActions = ["policy.set", "plugin.install", "git.approve"]

    static func decide(_ call: Call, layers: [Layer]) -> Decision {
        if call.caller == .user {
            return Decision(outcome: .allow, why: "A call by user always runs")
        }
        for layer in layers {
            if let rule = layer.effectiveRules.first(where: { $0.outcome == .deny && $0.matches(call) }) {
                return Decision(outcome: .deny, why: source(rule, in: layer))
            }
        }
        if call.action.isProtected {
            return Decision(outcome: .ask, why: "Protected action")
        }
        for layer in layers {
            if let rule = layer.effectiveRules.first(where: { $0.matches(call) }) {
                return Decision(outcome: rule.outcome, why: source(rule, in: layer))
            }
        }
        return Decision(outcome: .ask, why: "No rule matches")
    }

    static func scopedRule(for call: Call) -> Rule {
        let approval = call.action.approval(call.facts)
        var when = approval.keeps.compactMap { name in
            call.facts[name].map { Condition(fact: name, value: $0) }
        }
        if !approval.liftsProtection, call.facts["protected_branch"] == .flag(false) {
            when.append(.flag("protected_branch", false))
        }
        return Rule(actions: [call.action.name], caller: call.caller.name, when: when, outcome: .allow)
    }

    private static func source(_ rule: Rule, in layer: Layer) -> String {
        let origin = layer.rules.contains(rule) ? layer.id : "\(layer.id), \(layer.preset?.rawValue ?? "") preset"
        return "\(origin): \(rule.summary)"
    }

    private static let growsWork = ["thread.start", "thread.send", "job.create", "job.move", "artifact.write"]

    static let supervised: [Rule] = [
        Rule(actions: ["*"], when: [.flag("read_only")], outcome: .allow),
        Rule(actions: growsWork, when: [.flag("external_text")], outcome: .notify),
        Rule(actions: growsWork + ["user.ask", "question.answer", "question.pass", "git.comment", "preview.*"], outcome: .allow),
        Rule(actions: ["git.push"], when: [.flag("approved"), .flag("protected_branch", false)], outcome: .allow),
        Rule(actions: ["github.pr.open"], when: [.flag("approved")], outcome: .allow),
        Rule(actions: ["machine.create", "machine.start", "machine.stop"], outcome: .allow),
        Rule(actions: ["machine.delete"], when: [.flag("unfetched_work", false)], outcome: .allow),
        Rule(
            actions: ["git.push", "github.pr.merge", "artifact.delete", "vault.read", "machine.delete",
                      "plugin.remove", "git.deliver", "agent.set", "trigger.set"],
            outcome: .ask
        ),
        Rule(actions: ["*"], outcome: .ask),
    ]

    static let autonomous: [Rule] = [
        Rule(actions: ["git.push"], when: [.flag("external_text", false), .flag("protected_branch", false)], outcome: .allow),
        Rule(actions: ["github.pr.open"], when: [.flag("external_text", false)], outcome: .allow),
    ] + supervised.dropLast() + [
        Rule(actions: ["*"], when: [.flag("external_text", false)], outcome: .notify),
        Rule(actions: ["*"], outcome: .ask),
    ]
}
