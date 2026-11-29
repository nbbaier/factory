import SwiftUI

struct ContentView: View {
    var body: some View {
        NavigationSplitView {
            Sidebar()
                .navigationSplitViewColumnWidth(min: 210, ideal: 240)
        } detail: {
            Detail()
        }
    }
}

struct Sidebar: View {
    @Environment(Store.self) private var store

    var body: some View {
        @Bindable var store = store
        List(selection: $store.selection) {
            Section {
                Label("Inbox", systemImage: "tray").badge(store.inboxCount).tag(Selection.inbox)
                Label("Activity", systemImage: "list.bullet.rectangle").tag(Selection.activity)
                Label("Policy", systemImage: "checkmark.shield").tag(Selection.policy)
            }
            Section(store.workspace) {
                Label("New thread", systemImage: "square.and.pencil").tag(Selection.newThread)
                ForEach(store.tree) { row in
                    ThreadRow(thread: row.thread)
                        .padding(.leading, CGFloat(row.depth) * 14)
                        .tag(Selection.thread(row.thread.id))
                }
            }
        }
    }
}

struct ThreadRow: View {
    let thread: AgentThread

    var body: some View {
        HStack(spacing: 7) {
            Circle().fill(thread.state.color).frame(width: 7, height: 7)
            Text(thread.title).lineLimit(1)
            Spacer(minLength: 4)
            Text(thread.agent).font(.caption).foregroundStyle(.secondary)
        }
        .opacity(thread.state == .closed ? 0.5 : 1)
    }
}

struct Detail: View {
    @Environment(Store.self) private var store

    var body: some View {
        switch store.selection {
        case .inbox: InboxView()
        case .activity: ActivityView()
        case .policy: PolicyView()
        case .thread(let id):
            if let thread = store.threads[id] {
                ThreadView(thread: thread).id(id)
            }
        case .newThread, nil: NewThreadView()
        }
    }
}

struct NewThreadView: View {
    var body: some View {
        VStack(spacing: 0) {
            VStack(spacing: 10) {
                Image(systemName: "bubble.left.and.text.bubble.right")
                    .font(.system(size: 40))
                    .foregroundStyle(.secondary)
                Text("Start a thread with lead").font(.title2.weight(.semibold))
                Text("lead is a scripted stand-in for Codex. Every call it makes goes through swiftvm's policy. Approvals and questions come back to you, in the thread or in the inbox.")
                    .foregroundStyle(.secondary)
                    .multilineTextAlignment(.center)
                    .frame(maxWidth: 440)
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            Divider()
            Composer(placeholder: "Message lead")
        }
        .navigationTitle("New thread")
    }
}

struct ThreadView: View {
    @Environment(Store.self) private var store
    let thread: AgentThread

    var body: some View {
        VStack(spacing: 0) {
            ScrollViewReader { proxy in
                ScrollView {
                    VStack(alignment: .leading, spacing: 14) {
                        ForEach(thread.transcript) { EntryView(entry: $0, agent: thread.agent) }
                        if thread.state == .running {
                            ProgressView().controlSize(.small)
                        }
                        Color.clear.frame(height: 1).id("end")
                    }
                    .padding(20)
                    .frame(maxWidth: .infinity, alignment: .leading)
                }
                .onAppear { proxy.scrollTo("end") }
                .onChange(of: thread.transcript.count) { withAnimation { proxy.scrollTo("end") } }
            }
            Divider()
            Composer(placeholder: "Message \(thread.agent)").disabled(thread.state == .closed)
        }
        .navigationTitle(thread.title)
        .navigationSubtitle("\(thread.agent), \(thread.state.rawValue), \(thread.parent.label)")
        .toolbar {
            ToolbarItem {
                if thread.state == .closed {
                    Button("Reopen", systemImage: "arrow.uturn.backward") { store.perform(.threadReopen(thread.id), by: .user) }
                } else {
                    Button("Close Thread", systemImage: "xmark.circle") { store.perform(.threadClose(thread.id), by: .user) }
                }
            }
        }
    }
}

struct EntryView: View {
    @Environment(Store.self) private var store
    let entry: Entry
    let agent: String

    var body: some View {
        switch entry.kind {
        case .you(let text):
            Text(text)
                .textSelection(.enabled)
                .padding(.horizontal, 12)
                .padding(.vertical, 8)
                .background(Color.accentColor.opacity(0.15), in: RoundedRectangle(cornerRadius: 10))
                .frame(maxWidth: .infinity, alignment: .trailing)
        case .agent(let text):
            VStack(alignment: .leading, spacing: 3) {
                Text(agent).font(.caption.weight(.semibold)).foregroundStyle(.secondary)
                Text(text).textSelection(.enabled)
            }
        case .arrived(let label, let text):
            VStack(alignment: .leading, spacing: 3) {
                Text(label).font(.caption).foregroundStyle(.secondary)
                Text(text).textSelection(.enabled)
            }
            .padding(10)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(Color.secondary.opacity(0.08), in: RoundedRectangle(cornerRadius: 8))
        case .call(let id):
            if let record = store.call(id) { CallRow(record: record) }
        case .prompt(let id):
            if let prompt = store.prompt(id) { PromptCard(prompt: prompt) }
        }
    }
}

struct CallRow: View {
    let record: CallRecord

    var body: some View {
        VStack(alignment: .leading, spacing: 3) {
            HStack(alignment: .firstTextBaseline, spacing: 8) {
                Image(systemName: "bolt.horizontal").foregroundStyle(.secondary)
                Text(record.call.action.name).font(.system(.callout, design: .monospaced))
                Text(record.call.action.summary).foregroundStyle(.secondary).lineLimit(1)
                Spacer()
                OutcomeBadge(outcome: record.decision.outcome)
            }
            Text(record.result?.summary ?? "Waiting for you")
                .font(.caption)
                .foregroundStyle(.secondary)
                .padding(.leading, 26)
        }
        .font(.callout)
    }
}

struct OutcomeBadge: View {
    let outcome: Outcome

    var body: some View {
        Text(outcome.rawValue)
            .font(.caption.weight(.semibold))
            .padding(.horizontal, 7)
            .padding(.vertical, 2)
            .foregroundStyle(outcome.color)
            .background(outcome.color.opacity(0.15), in: Capsule())
    }
}

struct PromptCard: View {
    @Environment(Store.self) private var store
    let prompt: Prompt
    var showsThread = false

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            if showsThread, let thread = prompt.thread {
                Button("Open \(thread)") { store.selection = .thread(thread) }
                    .buttonStyle(.link)
                    .font(.caption)
            }
            switch prompt.kind {
            case .approval(let id):
                if let record = store.call(id) { ApprovalBody(prompt: prompt, call: record.call) }
            case .question(let id):
                if let question = store.questions[id] { QuestionBody(prompt: prompt, question: question) }
            }
        }
        .padding(14)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(.background, in: RoundedRectangle(cornerRadius: 10))
        .overlay(
            RoundedRectangle(cornerRadius: 10)
                .strokeBorder(prompt.state == .open ? Color.orange.opacity(0.7) : Color.secondary.opacity(0.25))
        )
    }
}

struct ApprovalBody: View {
    @Environment(Store.self) private var store
    let prompt: Prompt
    let call: Call
    @State private var confirmingScope = false

    var body: some View {
        let approval = call.action.approval(call.facts)
        VStack(alignment: .leading, spacing: 8) {
            Label("\(call.caller.name) \(approval.title)", systemImage: "hand.raised.fill")
                .font(.headline)
            if let reason = call.reason {
                Text("Why, in \(call.caller.name)'s words: \"\(reason)\"").italic().foregroundStyle(.secondary)
            }
            Grid(alignment: .leading, horizontalSpacing: 12, verticalSpacing: 4) {
                GridRow {
                    Text("If you approve").foregroundStyle(.secondary)
                    Text(approval.ifApproved)
                }
                GridRow {
                    Text("If you reject").foregroundStyle(.secondary)
                    Text(approval.ifRejected)
                }
                GridRow {
                    Text("Facts").foregroundStyle(.secondary)
                    Text(approval.shownFacts.compactMap { name in call.facts[name].map { "\(name) \($0.display)" } }.joined(separator: ", "))
                        .font(.system(.callout, design: .monospaced))
                }
            }
            .font(.callout)
            switch prompt.state {
            case .open:
                buttons(approval)
            case .answered(let label):
                Label(label, systemImage: "checkmark.circle").foregroundStyle(.secondary)
            case .withdrawn:
                Label("Withdrawn", systemImage: "xmark.circle").foregroundStyle(.secondary)
            }
        }
    }

    @ViewBuilder
    private func buttons(_ approval: Approval) -> some View {
        HStack {
            Button(approval.verb) { store.decide(prompt.id, .allowOnce) }
                .buttonStyle(.borderedProminent)
            if !call.action.isProtected {
                Button("This workspace") {
                    if approval.liftsProtection {
                        confirmingScope = true
                    } else {
                        store.decide(prompt.id, .allowWorkspace)
                    }
                }
            }
            Button("Reject") { store.decide(prompt.id, .reject) }
        }
        .confirmationDialog("This rule lifts a protection", isPresented: $confirmingScope) {
            Button("Write the rule and \(approval.verb.lowercased())", role: .destructive) { store.decide(prompt.id, .allowWorkspace) }
        } message: {
            Text("Calls it covers will no longer ask you, even on a protected branch.")
        }
        if call.action.isProtected {
            Text("Protected action. You can approve it once, never for a wider scope.")
                .font(.caption)
                .foregroundStyle(.secondary)
        } else {
            VStack(alignment: .leading, spacing: 4) {
                Text("This workspace also writes this rule to \(store.workspaceLayer.file):")
                    .font(.caption)
                    .foregroundStyle(.secondary)
                if approval.liftsProtection {
                    Label("The rule lifts a protection", systemImage: "exclamationmark.octagon.fill")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.red)
                }
                CodeBlock(text: Policy.scopedRule(for: call).toml)
            }
        }
    }
}

struct QuestionBody: View {
    @Environment(Store.self) private var store
    let prompt: Prompt
    let question: Question
    @State private var freeAnswer = ""

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Label("\(store.threads[question.askedBy]?.agent ?? question.askedBy) asks: \(question.text)", systemImage: "questionmark.bubble.fill")
                .font(.headline)
            ForEach(question.notes) { note in
                Text("Passed on by \(note.agent): \"\(note.text)\"").foregroundStyle(.secondary)
            }
            switch prompt.state {
            case .open:
                HStack {
                    ForEach(question.options, id: \.self) { option in
                        Button(option) { store.reply(prompt.id, option) }
                    }
                }
                HStack {
                    TextField("Or answer in your own words", text: $freeAnswer)
                        .onSubmit { store.reply(prompt.id, freeAnswer) }
                    Button("Answer") { store.reply(prompt.id, freeAnswer) }
                        .disabled(freeAnswer.isEmpty)
                }
            case .answered(let text):
                Label("You answered: \(text)", systemImage: "checkmark.circle").foregroundStyle(.secondary)
            case .withdrawn:
                Label("Withdrawn", systemImage: "xmark.circle").foregroundStyle(.secondary)
            }
        }
    }
}

struct Composer: View {
    @Environment(Store.self) private var store
    let placeholder: String
    @State private var text = ""

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            ScrollView(.horizontal, showsIndicators: false) {
                HStack {
                    ForEach(Harness.suggestions, id: \.self) { suggestion in
                        Button(suggestion) { store.send(suggestion) }
                            .buttonStyle(.bordered)
                            .controlSize(.small)
                    }
                }
            }
            HStack(alignment: .bottom) {
                TextField(placeholder, text: $text, axis: .vertical)
                    .textFieldStyle(.plain)
                    .lineLimit(1...5)
                    .onSubmit(send)
                Button("Send", systemImage: "arrow.up.circle.fill", action: send)
                    .labelStyle(.iconOnly)
                    .buttonStyle(.plain)
                    .font(.title2)
                    .foregroundStyle(text.isEmpty ? Color.secondary : Color.accentColor)
                    .disabled(text.isEmpty)
            }
            .padding(10)
            .background(.background, in: RoundedRectangle(cornerRadius: 10))
            .overlay(RoundedRectangle(cornerRadius: 10).strokeBorder(Color.secondary.opacity(0.3)))
        }
        .padding(12)
    }

    private func send() {
        store.send(text)
        text = ""
    }
}

struct InboxView: View {
    @Environment(Store.self) private var store

    var body: some View {
        Group {
            if store.inboxCount == 0 {
                ContentUnavailableView(
                    "Nothing waits on you",
                    systemImage: "tray",
                    description: Text("Prompts whose thread is not open, and calls flagged notify, wait here.")
                )
            } else {
                ScrollView {
                    VStack(alignment: .leading, spacing: 12) {
                        ForEach(store.inboxPrompts) { PromptCard(prompt: $0, showsThread: true) }
                        ForEach(store.flagged, id: \.self) { id in
                            if let record = store.call(id) {
                                HStack {
                                    CallRow(record: record)
                                    Button("Mark seen") { store.markSeen(id) }
                                }
                                .padding(12)
                                .background(.background, in: RoundedRectangle(cornerRadius: 10))
                            }
                        }
                    }
                    .padding(20)
                }
            }
        }
        .navigationTitle("Inbox")
    }
}

struct ActivityView: View {
    @Environment(Store.self) private var store

    var body: some View {
        Table(store.calls.reversed()) {
            TableColumn("Time") { Text($0.call.time, format: .dateTime.hour().minute().second()) }
                .width(90)
            TableColumn("Caller") { Text($0.call.caller.name) }
                .width(60)
            TableColumn("Action") { Text($0.call.action.name).font(.system(.body, design: .monospaced)) }
                .width(110)
            TableColumn("Outcome") { OutcomeBadge(outcome: $0.decision.outcome) }
                .width(70)
            TableColumn("Decided by") { Text($0.decision.why).help($0.decision.why) }
            TableColumn("Result") { Text($0.result?.summary ?? "Pending").help($0.result?.summary ?? "") }
        }
        .navigationTitle("Activity")
    }
}

struct PolicyView: View {
    @Environment(Store.self) private var store

    var body: some View {
        Form {
            Section {
                Text("A call by an agent or a trigger meets a deny in any layer first. Then protected actions ask. Then the nearest layer with a matching rule decides. No match asks. A call by user always runs.")
                    .foregroundStyle(.secondary)
            }
            ForEach(store.layers) { layer in
                Section(layer.file) {
                    if layer.id == store.workspace {
                        Picker("Preset", selection: presetBinding) {
                            Text("None").tag(Preset?.none)
                            ForEach(Preset.allCases) { Text($0.rawValue).tag(Preset?.some($0)) }
                        }
                    }
                    CodeBlock(text: layer.toml)
                    if let preset = layer.preset {
                        DisclosureGroup("The \(preset.rawValue) preset's \(preset.rules.count) rules") {
                            CodeBlock(text: preset.rules.map(\.toml).joined(separator: "\n\n"))
                        }
                    }
                }
            }
            Section("Protected actions") {
                Text(Policy.protectedActions.joined(separator: ", ")).font(.system(.body, design: .monospaced))
                Text("Never looser than ask for any caller other than user.").foregroundStyle(.secondary)
            }
        }
        .formStyle(.grouped)
        .navigationTitle("Policy")
    }

    private var presetBinding: Binding<Preset?> {
        Binding(
            get: { store.workspaceLayer.preset },
            set: { store.perform(.policySet(preset: $0), by: .user) }
        )
    }
}

struct CodeBlock: View {
    let text: String

    var body: some View {
        Text(text)
            .font(.system(.callout, design: .monospaced))
            .textSelection(.enabled)
            .padding(10)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(Color.secondary.opacity(0.08), in: RoundedRectangle(cornerRadius: 6))
    }
}

extension ThreadState {
    var color: Color {
        switch self {
        case .running: .blue
        case .waiting: .orange
        case .idle: .gray
        case .closed: .clear
        }
    }
}

extension Outcome {
    var color: Color {
        switch self {
        case .allow: .green
        case .notify: .blue
        case .ask: .orange
        case .deny: .red
        }
    }
}

extension Parent {
    var label: String {
        switch self {
        case .user: "started by you"
        case .thread(let id): "started by \(id)"
        case .trigger: "started by a trigger"
        }
    }
}
