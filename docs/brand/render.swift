// Makes the pictures in docs/images on a Mac. Draw the receipts first:
//
//   cargo run -p tillroll --all-features --example receipt -- docs/images
//   swift docs/brand/render.swift            (or with names: banner logo)
//
// The photos of real prints in docs/brand/photos are cropped, not retouched.
import AppKit
import WebKit

let brand = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
let images = brand.deletingLastPathComponent().appendingPathComponent("images")
// Page, width and height in points, pixels per point.
let pages: [(String, CGFloat, CGFloat, CGFloat)] = [
  ("banner.html", 1280, 520, 2), ("arabic.html", 1280, 430, 2),
  ("social.html", 1280, 640, 1), ("logo.svg", 512, 512, 1),
  ("printed.html", 1280, 720, 1.5), ("letters.html", 1280, 720, 1.5),
]

final class Renderer: NSObject, WKNavigationDelegate {
  var queue: [(String, CGFloat, CGFloat, CGFloat)]
  var view: WKWebView!
  init(_ queue: [(String, CGFloat, CGFloat, CGFloat)]) { self.queue = queue }

  func next() {
    guard let (page, width, height, scale) = queue.first else { exit(0) }
    let size = NSRect(x: 0, y: 0, width: width * scale, height: height * scale)
    view = WKWebView(frame: size)
    view.setValue(false, forKey: "drawsBackground")
    view.pageZoom = page.hasSuffix(".svg") ? 1 : scale
    view.navigationDelegate = self
    view.loadFileURL(
      brand.appendingPathComponent(page),
      allowingReadAccessTo: brand.deletingLastPathComponent().deletingLastPathComponent())
  }

  func webView(_ view: WKWebView, didFinish _: WKNavigation!) {
    // Fonts load after the page.
    DispatchQueue.main.asyncAfter(deadline: .now() + 0.7) { self.save() }
  }

  func save() {
    let (page, width, height, scale) = queue.removeFirst()
    view.takeSnapshot(with: nil) { image, error in
      guard let image else { fatalError("\(page): \(error!)") }
      // The screen's own scale must not change the size.
      let bitmap = NSBitmapImageRep(
        bitmapDataPlanes: nil, pixelsWide: Int(width * scale), pixelsHigh: Int(height * scale),
        bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
        colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
      NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: bitmap)
      NSGraphicsContext.current!.imageInterpolation = .high
      image.draw(in: NSRect(x: 0, y: 0, width: width * scale, height: height * scale))
      NSGraphicsContext.current!.flushGraphics()
      // Photos are far smaller as JPEG.
      let photo = ["printed.html", "letters.html"].contains(page)
      let name = page.split(separator: ".")[0] + (photo ? ".jpg" : ".png")
      try! bitmap.representation(using: photo ? .jpeg : .png, properties: [.compressionFactor: 0.86])!
        .write(to: images.appendingPathComponent(String(name)))
      print(name)
      self.next()
    }
  }
}

let names = CommandLine.arguments.dropFirst()
NSApplication.shared.setActivationPolicy(.prohibited)
let renderer = Renderer(pages.filter { page in
  names.isEmpty || names.contains(String(page.0.split(separator: ".")[0]))
})
renderer.next()
NSApplication.shared.run()
