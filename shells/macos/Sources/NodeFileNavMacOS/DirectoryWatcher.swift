import Foundation
import Dispatch
import Darwin

final class DirectoryWatcher {
    private var source: DispatchSourceFileSystemObject?
    private var descriptor: Int32 = -1
    private var handler: (() -> Void)?

    func setHandler(_ handler: @escaping () -> Void) {
        self.handler = handler
    }

    func watch(path: String) {
        stop()

        descriptor = open(path, O_EVTONLY)
        guard descriptor >= 0 else {
            return
        }

        let source = DispatchSource.makeFileSystemObjectSource(
            fileDescriptor: descriptor,
            eventMask: [.write, .delete, .rename, .attrib, .extend],
            queue: DispatchQueue.main
        )

        source.setEventHandler { [weak self] in
            self?.handler?()
        }

        source.setCancelHandler { [weak self] in
            if let descriptor = self?.descriptor, descriptor >= 0 {
                close(descriptor)
            }
            self?.descriptor = -1
        }

        self.source = source
        source.resume()
    }

    func stop() {
        source?.cancel()
        source = nil
    }

    deinit {
        stop()
    }
}
