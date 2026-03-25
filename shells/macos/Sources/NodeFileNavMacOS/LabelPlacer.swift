import Foundation
import AppKit

struct LabelPlacement {
    let position: CGPoint
    let size: CGSize
    let isVisible: Bool
}

struct LabelPlacer {
    let font: NSFont
    let baseOffset: CGFloat
    let maxOffset: CGFloat
    let step: CGFloat

    func placements(for nodes: [LayoutNode], center: CGPoint) -> [UInt32: LabelPlacement] {
        var placements: [UInt32: LabelPlacement] = [:]
        var occupied: [CGRect] = []

        let sorted = nodes.sorted { a, b in
            let angleA = atan2(a.y, a.x)
            let angleB = atan2(b.y, b.x)
            return angleA < angleB
        }

        for node in sorted {
            if node.is_center {
                continue
            }

            let text = node.name as NSString
            let size = text.size(withAttributes: [.font: font])

            let angle = atan2(CGFloat(node.y), CGFloat(node.x))
            let unit = CGPoint(x: cos(angle), y: sin(angle))

            var offset = baseOffset + CGFloat(node.radius)
            var placedRect: CGRect?

            while offset <= maxOffset + CGFloat(node.radius) {
                let position = CGPoint(
                    x: center.x + CGFloat(node.x) + unit.x * offset,
                    y: center.y + CGFloat(node.y) + unit.y * offset
                )

                let rect = CGRect(
                    x: position.x - size.width / 2,
                    y: position.y - size.height / 2,
                    width: size.width,
                    height: size.height
                )

                if !occupied.contains(where: { $0.intersects(rect) }) {
                    placedRect = rect
                    placements[node.id] = LabelPlacement(
                        position: position,
                        size: size,
                        isVisible: true
                    )
                    occupied.append(rect)
                    break
                }

                offset += step
            }

            if placedRect == nil {
                placements[node.id] = LabelPlacement(
                    position: CGPoint(
                        x: center.x + CGFloat(node.x),
                        y: center.y + CGFloat(node.y)
                    ),
                    size: size,
                    isVisible: false
                )
            }
        }

        return placements
    }
}
