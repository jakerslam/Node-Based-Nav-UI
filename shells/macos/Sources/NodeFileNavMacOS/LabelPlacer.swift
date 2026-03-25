import Foundation
import AppKit

struct LabelPlacement {
    let position: CGPoint
    let size: CGSize
    let isVisible: Bool
    let text: String
}

struct LabelPlacer {
    let font: NSFont
    let baseOffset: CGFloat
    let maxOffset: CGFloat
    let step: CGFloat
    let maxLabelWidth: CGFloat
    let nodePadding: CGFloat

    func placements(for nodes: [LayoutNode], center: CGPoint) -> [UInt32: LabelPlacement] {
        var placements: [UInt32: LabelPlacement] = [:]
        var occupied: [CGRect] = []

        for node in nodes {
            let radius = CGFloat(node.radius) + nodePadding
            let rect = CGRect(
                x: center.x + CGFloat(node.x) - radius,
                y: center.y + CGFloat(node.y) - radius,
                width: radius * 2,
                height: radius * 2
            )
            occupied.append(rect)
        }

        let sorted = nodes.sorted { a, b in
            let angleA = atan2(a.y, a.x)
            let angleB = atan2(b.y, b.x)
            return angleA < angleB
        }

        for node in sorted {
            if node.is_center {
                continue
            }

            let displayText = truncate(text: node.name, maxWidth: maxLabelWidth)
            let text = displayText as NSString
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
                        isVisible: true,
                        text: displayText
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
                    isVisible: false,
                    text: displayText
                )
            }
        }

        return placements
    }

    private func truncate(text: String, maxWidth: CGFloat) -> String {
        let nsText = text as NSString
        let fullWidth = nsText.size(withAttributes: [.font: font]).width
        if fullWidth <= maxWidth {
            return text
        }

        let suffix = "..."
        let suffixWidth = (suffix as NSString).size(withAttributes: [.font: font]).width
        if suffixWidth >= maxWidth {
            return suffix
        }

        var low = 0
        var high = text.count
        var best = ""
        let characters = Array(text)

        while low <= high {
            let mid = (low + high) / 2
            let prefix = String(characters.prefix(mid))
            let candidate = prefix + suffix
            let width = (candidate as NSString).size(withAttributes: [.font: font]).width

            if width <= maxWidth {
                best = candidate
                low = mid + 1
            } else {
                high = mid - 1
            }
        }

        return best.isEmpty ? suffix : best
    }
}
