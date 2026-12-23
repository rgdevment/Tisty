import AppKit
// wall <png>: pone el fondo de escritorio en todas las pantallas
let u = URL(fileURLWithPath: CommandLine.arguments[1])
for s in NSScreen.screens { try! NSWorkspace.shared.setDesktopImageURL(u, for: s, options: [.imageScaling: NSImageScaling.scaleAxesIndependently.rawValue, .allowClipping: true]) }
print("listo")
