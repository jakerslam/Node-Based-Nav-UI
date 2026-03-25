import SwiftUI
import AppKit

struct ContentView: View {
    @State private var currentPath: String = "/"
    @State private var layoutModel: LayoutModel?
    @State private var errorMessage: String?
    @State private var watcher = DirectoryWatcher()
    @State private var reloadWorkItem: DispatchWorkItem?

    private let adapter = FileSystemAdapter()
    private let engine = LayoutEngine()
    private let centerRadius: Float = 80
    private let layoutConfig = LayoutConfig.default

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
            }
            .onAppear {
                watcher.setHandler {
                    scheduleReload()
                }
                load(path: currentPath)
            }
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
    let onOpen: (LayoutNode) -> Void
    let onNavigate: (LayoutNode) -> Void

    var body: some View {
        VStack(spacing: 6) {
            Circle()
                .stroke(Color.black, lineWidth: 2)
                .frame(width: CGFloat(node.radius * 2), height: CGFloat(node.radius * 2))

            Text(node.name)
                .font(.caption2)
                .foregroundColor(.black)
                .lineLimit(1)
        }
        .position(position)
        .contentShape(Rectangle())
        .onTapGesture {
            if node.entry_type == .File {
                onOpen(node)
            } else {
                onNavigate(node)
            }
        }
    }
}
