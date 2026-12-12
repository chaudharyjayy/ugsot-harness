import Vision
import AppKit
let url = URL(fileURLWithPath: CommandLine.arguments[1])
guard let img = NSImage(contentsOf: url),
      let cg = img.cgImage(forProposedRect: nil, context: nil, hints: nil) else {
    print("load fail"); exit(1)
}
// Output pixel coords are relative to the (possibly upscaled) image.
// The caller divides by the upscale factor it applied.
let W = cg.width, H = cg.height
let req = VNRecognizeTextRequest()
req.recognitionLevel = .accurate
req.usesLanguageCorrection = false
let handler = VNImageRequestHandler(cgImage: cg, options: [:])
try? handler.perform([req])
for r in (req.results ?? []) {
    if let c = r.topCandidates(1).first {
        let b = r.boundingBox
        let px = Int(b.origin.x * Double(W))
        let py = Int((1 - b.origin.y - b.height) * Double(H))
        let pw = Int(b.width * Double(W)), ph = Int(b.height * Double(H))
        print("\(px),\(py),\(pw),\(ph)\t\(c.string)")
    }
}
