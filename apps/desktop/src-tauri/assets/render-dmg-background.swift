import AppKit
import Foundation

// Rasterizes dmg-background.svg's layout with CoreGraphics. This keeps the
// multi-resolution TIFF reproducible on machines without a headless browser.
// Geometry mirrors dmg-background.svg; keep both files in lockstep.
guard CommandLine.arguments.count == 4 else {
    fputs("usage: render-dmg-background.swift <icon.png> <1x.tiff> <2x.tiff>\n", stderr)
    exit(2)
}
let iconPath = CommandLine.arguments[1]
let outputs = Array(CommandLine.arguments.dropFirst(2))

func render(scale: CGFloat, output: String) throws {
    let width = 660 * scale
    let height = 400 * scale
    guard let rep = NSBitmapImageRep(
        bitmapDataPlanes: nil,
        pixelsWide: Int(width),
        pixelsHigh: Int(height),
        bitsPerSample: 8,
        samplesPerPixel: 4,
        hasAlpha: true,
        isPlanar: false,
        colorSpaceName: .deviceRGB,
        bytesPerRow: 0,
        bitsPerPixel: 0
    ) else { throw NSError(domain: "render-dmg-background", code: 1) }

    NSGraphicsContext.saveGraphicsState()
    guard let context = NSGraphicsContext(bitmapImageRep: rep) else {
        throw NSError(domain: "render-dmg-background", code: 2)
    }
    NSGraphicsContext.current = context
    let cg = context.cgContext
    cg.setAllowsAntialiasing(true)
    cg.interpolationQuality = .high

    func topLeftRect(_ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ h: CGFloat) -> NSRect {
        NSRect(x: x * scale, y: height - (y + h) * scale, width: w * scale, height: h * scale)
    }

    NSColor(calibratedWhite: 0.031, alpha: 1).setFill()
    NSRect(x: 0, y: 0, width: width, height: height).fill()

    if let icon = NSImage(contentsOfFile: iconPath) {
        icon.draw(in: topLeftRect(319, 44, 22, 22), from: NSZeroRect, operation: .sourceOver, fraction: 1)
    }

    func drawCentered(_ string: String, baselineY: CGFloat, size: CGFloat, weight: NSFont.Weight, color: NSColor) {
        let font = NSFont.systemFont(ofSize: size * scale, weight: weight)
        let attributed = NSAttributedString(string: string, attributes: [
            .font: font,
            .foregroundColor: color,
        ])
        let textSize = attributed.size()
        let point = NSPoint(
            x: (width - textSize.width) / 2,
            y: height - baselineY * scale - textSize.height,
        )
        attributed.draw(at: point)
    }

    drawCentered("Proliferate X", baselineY: 94, size: 15, weight: .semibold, color: .white)
    drawCentered(
        "Drag Proliferate X into Applications to install",
        baselineY: 356,
        size: 12,
        weight: .medium,
        color: NSColor(calibratedWhite: 0.498, alpha: 1),
    )

    cg.setStrokeColor(NSColor(calibratedWhite: 1, alpha: 0.32).cgColor)
    cg.setLineWidth(2 * scale)
    cg.setLineDash(phase: 0, lengths: [0.1 * scale, 9 * scale])
    cg.setLineCap(.round)
    cg.move(to: CGPoint(x: 262 * scale, y: height - 170 * scale))
    cg.addLine(to: CGPoint(x: 384 * scale, y: height - 170 * scale))
    cg.strokePath()
    cg.setLineDash(phase: 0, lengths: [])

    cg.move(to: CGPoint(x: 387 * scale, y: height - 161 * scale))
    cg.addLine(to: CGPoint(x: 396 * scale, y: height - 170 * scale))
    cg.addLine(to: CGPoint(x: 387 * scale, y: height - 179 * scale))
    cg.strokePath()

    NSGraphicsContext.restoreGraphicsState()

    guard let data = rep.representation(using: .tiff, properties: [:]) else {
        throw NSError(domain: "render-dmg-background", code: 3)
    }
    try data.write(to: URL(fileURLWithPath: output))
}

do {
    try render(scale: 1, output: outputs[0])
    try render(scale: 2, output: outputs[1])
} catch {
    fputs("render-dmg-background: \(error)\n", stderr)
    exit(1)
}
