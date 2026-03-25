import SwiftUI
import AppKit

struct ContentView: View {
    @State private var currentPath: String = "/"
    @State private var layoutModel: LayoutModel?
    @State private var errorMessage: String?
    @State private var watcher = DirectoryWatcher()
    @State private var reloadWorkItem: DispatchWorkItem?
    @AppStorage("layout_min_child_radius") private var minChildRadius: Double =
        Double(LayoutConfig.default.min_child_radius)
    @AppStorage("layout_base_ring_padding") private var baseRingPadding: Double =
        Double(LayoutConfig.default.base_ring_padding)
    @AppStorage("layout_ring_step") private var ringStep: Double =
        Double(LayoutConfig.default.ring_step)
    @AppStorage("layout_min_node_gap") private var minNodeGap: Double =
        Double(LayoutConfig.default.min_node_gap)

    private let adapter = FileSystemAdapter()
    private let engine = LayoutEngine()
    private let centerRadius: Float = 80
    private var layoutConfig: LayoutConfig {
        let minRadius = Float(minChildRadius)
        return LayoutConfig(
            min_child_radius: minRadius,
            max_child_radius: minRadius * 2,
            base_ring_padding: Float(baseRingPadding),
            ring_step: Float(ringStep),
            min_node_gap: Float(minNodeGap)
        )
    }

    var body: some View {
        GeometryReader { geo in
            ZStack {
                Color.white
                    .ignoresSafeArea()

                if let model = layoutModel {
                    NodeEdgesView(model: model, canvasSize: geo.size)
                    NodeNodesView(
                        model: model,
                        canvasSize: geo.size,
                        onOpen: handleOpen,
                        onNavigate: handleNavigate,
                        onNavigateUp: handleNavigateUp
                    )
                } else {
                    Text("Loading...")
                        .foregroundColor(.black)
                }

                if let errorMessage {
                    Text(errorMessage)
                        .foregroundColor(.red)
                        .padding(8)
                        .background(Color.white)
                        .cornerRadius(6)
                        .padding()
                        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
                }

                LayoutControlsView(
                    minChildRadius: $minChildRadius,
                    baseRingPadding: $baseRingPadding,
                    ringStep: $ringStep,
                    minNodeGap: $minNodeGap
                )
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topTrailing)
            }
            .onAppear {
                watcher.setHandler {
                    scheduleReload()
                }
                load(path: currentPath)
            }
            .onChange(of: minChildRadius) { _ in scheduleReload() }
            .onChange(of: baseRingPadding) { _ in scheduleReload() }
            .onChange(of: ringStep) { _ in scheduleReload() }
            .onChange(of: minNodeGap) { _ in scheduleReload() }
        }
    }

    private func load(path: String) {
        do {
            let snapshot = try adapter.snapshot(at: path)
            let model = try engine.layout(
                snapshot: snapshot,
                centerRadius: centerRadius,
                config: layoutConfig
            )
            currentPath = path
            layoutModel = model
            errorMessage = nil
            watcher.watch(path: path)
        } catch {
            errorMessage = "Failed to load: \(error.localizedDescription)"
        }
    }

    private func scheduleReload() {
        reloadWorkItem?.cancel()
        let workItem = DispatchWorkItem {
            load(path: currentPath)
        }
        reloadWorkItem = workItem
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.25, execute: workItem)
    }

    private func handleNavigate(node: LayoutNode) {
        guard node.entry_type == .Directory else {
            return
        }
        load(path: node.path)
    }

    private func handleOpen(node: LayoutNode) {
        guard node.entry_type == .File else {
            return
        }
        NSWorkspace.shared.openFile(node.path)
    }

    private func handleNavigateUp() {
        let url = URL(fileURLWithPath: currentPath)
        let parent = url.deletingLastPathComponent().path
        guard parent != currentPath else {
            return
        }
        load(path: parent)
    }
}

struct LayoutControlsView: View {
    @Binding var minChildRadius: Double
    @Binding var baseRingPadding: Double
    @Binding var ringStep: Double
    @Binding var minNodeGap: Double

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text("Layout")
                .font(.caption)
                .bold()

            ControlRow(
                title: "Min radius",
                value: minChildRadius,
                range: 12...64,
                step: 1
            ) { minChildRadius = $0 }

            ControlRow(
                title: "Ring padding",
                value: baseRingPadding,
                range: 4...40,
                step: 1
            ) { baseRingPadding = $0 }

            ControlRow(
                title: "Ring step",
                value: ringStep,
                range: 2...30,
                step: 1
            ) { ringStep = $0 }

            ControlRow(
                title: "Min gap",
                value: minNodeGap,
                range: 0...24,
                step: 1
            ) { minNodeGap = $0 }

            Text("Max radius = min * 2")
                .font(.caption2)
                .foregroundColor(.gray)
        }
        .padding(12)
        .background(Color.white.opacity(0.95))
        .overlay(
            RoundedRectangle(cornerRadius: 8)
                .stroke(Color.black.opacity(0.2), lineWidth: 1)
        )
        .padding()
    }
}

struct ControlRow: View {
    let title: String
    let value: Double
    let range: ClosedRange<Double>
    let step: Double
    let onChange: (Double) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            HStack {
                Text(title)
                    .font(.caption)
                Spacer()
                Text(String(format: "%.0f", value))
                    .font(.caption2)
                    .foregroundColor(.gray)
            }

            Slider(
                value: Binding(
                    get: { value },
                    set: { onChange($0) }
                ),
                in: range,
                step: step
            )
        }
    }
}

struct NodeEdgesView: View {
    let model: LayoutModel
    let canvasSize: CGSize

    var body: some View {
        Canvas { context, size in
            let center = CGPoint(x: size.width / 2, y: size.height / 2)
            let nodeMap = Dictionary(uniqueKeysWithValues: model.nodes.map { ($0.id, $0) })

            for edge in model.edges {
                guard let fromNode = nodeMap[edge.from_id], let toNode = nodeMap[edge.to_id] else {
                    continue
                }

                let fromPoint = CGPoint(
                    x: center.x + CGFloat(fromNode.x),
                    y: center.y + CGFloat(fromNode.y)
                )
                let toPoint = CGPoint(
                    x: center.x + CGFloat(toNode.x),
                    y: center.y + CGFloat(toNode.y)
                )

                var path = Path()
                path.move(to: fromPoint)
                path.addLine(to: toPoint)
                context.stroke(path, with: .color(.black.opacity(0.6)), lineWidth: 1.5)
            }
        }
    }
}

struct NodeNodesView: View {
    let model: LayoutModel
    let canvasSize: CGSize
    let onOpen: (LayoutNode) -> Void
    let onNavigate: (LayoutNode) -> Void
    let onNavigateUp: () -> Void

    var body: some View {
        let center = CGPoint(x: canvasSize.width / 2, y: canvasSize.height / 2)
        let placer = LabelPlacer(
            font: NSFont.systemFont(ofSize: 11),
            baseOffset: 10,
            maxOffset: 80,
            step: 6
        )
        let labelPlacements = placer.placements(for: model.nodes, center: center)

        ZStack {
            ForEach(model.nodes) { node in
                let position = CGPoint(
                    x: center.x + CGFloat(node.x),
                    y: center.y + CGFloat(node.y)
                )

                if node.is_center {
                    CenterNodeView(
                        node: node,
                        position: position,
                        onNavigateUp: onNavigateUp
                    )
                } else {
                    ChildNodeView(
                        node: node,
                        position: position,
                        labelPlacement: labelPlacements[node.id],
                        onOpen: onOpen,
                        onNavigate: onNavigate
                    )
                }
            }
        }
    }
}

struct CenterNodeView: View {
    let node: LayoutNode
    let position: CGPoint
    let onNavigateUp: () -> Void

    var body: some View {
        ZStack {
            Circle()
                .stroke(Color.black, lineWidth: 2)
                .frame(width: CGFloat(node.radius * 2), height: CGFloat(node.radius * 2))

            Button(action: onNavigateUp) {
                ZStack {
                    Circle()
                        .stroke(Color.black, lineWidth: 2)
                        .frame(width: 52, height: 52)
                    Image(systemName: "arrow.uturn.left")
                        .foregroundColor(.black)
                }
            }
            .buttonStyle(.plain)
        }
        .position(position)
    }
}

struct ChildNodeView: View {
    let node: LayoutNode
    let position: CGPoint
    let labelPlacement: LabelPlacement?
    let onOpen: (LayoutNode) -> Void
    let onNavigate: (LayoutNode) -> Void

    var body: some View {
        ZStack {
            Circle()
                .stroke(Color.black, lineWidth: 2)
                .frame(width: CGFloat(node.radius * 2), height: CGFloat(node.radius * 2))
                .position(position)
                .contentShape(Circle())
                .onTapGesture {
                    if node.entry_type == .File {
                        onOpen(node)
                    } else {
                        onNavigate(node)
                    }
                }

            if let placement = labelPlacement, placement.isVisible {
                Text(node.name)
                    .font(.system(size: 11))
                    .foregroundColor(.black)
                    .lineLimit(1)
                    .position(placement.position)
            }
        }
    }
}
