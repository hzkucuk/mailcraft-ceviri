// mailcraft-dikte: mikrofonu dinler, söyleneni bu Mac'te yazıya çevirir (ses bilgisayardan çıkmaz, dosyaya yazılmaz).
// Argüman: dil kodu ("tr"). stdin kapanınca durur; kalan sözü yazıp çıkar.
// "--dosya <ses>" ikinci argümanla mikrofon yerine ses dosyası okunur (deneme için).
// stdout'a satır satır JSON: {"ready":true} | {"soon":"..."} | {"said":"..."} | {"error":"denied"|"missing"|"failed"}.
import AVFoundation
import Foundation
import Speech

func yaz(_ o: [String: Any]) {
    guard var d = try? JSONSerialization.data(withJSONObject: o) else { return }
    d.append(0x0A)
    try? FileHandle.standardOutput.write(contentsOf: d)
}
func hata(_ neden: String) -> Never { yaz(["error": neden]); exit(0) }

/// Bu kadar süre söz duyulmazsa mikrofon açık unutulmuştur: kapanır.
let SESSIZLIK: TimeInterval = 60

final class SonSoz: @unchecked Sendable {
    private let kilit = NSLock()
    private var an = Date()
    func duyuldu() { kilit.withLock { an = Date() } }
    var gecen: TimeInterval { kilit.withLock { Date().timeIntervalSince(an) } }
}

final class Cevirici: @unchecked Sendable {
    let c: AVAudioConverter
    let hedef: AVAudioFormat
    init?(_ kaynak: AVAudioFormat, _ hedef: AVAudioFormat) {
        guard let c = AVAudioConverter(from: kaynak, to: hedef) else { return nil }
        c.primeMethod = .none
        self.c = c
        self.hedef = hedef
    }
    func cevir(_ b: AVAudioPCMBuffer) -> AVAudioPCMBuffer? {
        let n = AVAudioFrameCount((Double(b.frameLength) * hedef.sampleRate / b.format.sampleRate).rounded(.up)) + 16
        guard let cikis = AVAudioPCMBuffer(pcmFormat: hedef, frameCapacity: n) else { return nil }
        nonisolated(unsafe) var verildi = false
        nonisolated(unsafe) let giris = b
        var e: NSError?
        let s = c.convert(to: cikis, error: &e) { _, durum in
            if verildi { durum.pointee = .noDataNow; return nil }
            verildi = true
            durum.pointee = .haveData
            return giris
        }
        return s == .error || cikis.frameLength == 0 ? nil : cikis
    }
}

let arg = CommandLine.arguments
let istenen = arg.count > 1 ? arg[1] : "tr"
let dosya = arg.count > 3 && arg[2] == "--dosya" ? arg[3] : nil

guard let dil = await DictationTranscriber.supportedLocale(equivalentTo: Locale(identifier: istenen)) else { hata("missing") }
let yazici = DictationTranscriber(locale: dil, preset: .progressiveLongDictation)
// Dil paketi bu program için ayrılır; indirilecek bir şey varsa (paket kurulu değilse) burada indirilmez, söylenir.
do {
    if try await AssetInventory.assetInstallationRequest(supporting: [yazici]) != nil { hata("missing") }
} catch { hata("missing") }
if dosya == nil {
    guard await AVCaptureDevice.requestAccess(for: .audio) else { hata("denied") }
}
guard let bicim = await SpeechAnalyzer.bestAvailableAudioFormat(compatibleWith: [yazici]) else { hata("failed") }

let cozucu = SpeechAnalyzer(modules: [yazici])
let (akis, besle) = AsyncStream<AnalyzerInput>.makeStream()
let son = SonSoz()

let noktalama = Noktalama(dil: dil)
noktalama.hazirla()
let canli = CanliNoktalama(noktalama) { yaz($0) }

let sonuclar = Task {
    for try await r in yazici.results {
        son.duyuldu()
        let metin = String(r.text.characters)
        if r.isFinal { await canli.kesinlesti(metin) } else { await canli.duyuldu(metin) }
    }
}

do {
    try await cozucu.start(inputSequence: akis)
    let motor = AVAudioEngine()
    if let dosya {
        let f = try AVAudioFile(forReading: URL(fileURLWithPath: dosya))
        guard let c = Cevirici(f.processingFormat, bicim) else { hata("failed") }
        yaz(["ready": true])
        while f.framePosition < f.length, let b = AVAudioPCMBuffer(pcmFormat: f.processingFormat, frameCapacity: 4096) {
            try f.read(into: b)
            if let g = c.cevir(b) { besle.yield(AnalyzerInput(buffer: g)) }
            // "canli": konuşma hızında.
            if arg.last == "canli" { try await Task.sleep(for: .seconds(Double(b.frameLength) / b.format.sampleRate)) }
        }
    } else {
        let giris = motor.inputNode
        let ses = giris.outputFormat(forBus: 0)
        guard ses.sampleRate > 0, ses.channelCount > 0, let c = Cevirici(ses, bicim) else { hata("failed") }
        giris.installTap(onBus: 0, bufferSize: 4096, format: ses) { @Sendable b, _ in
            if let g = c.cevir(b) { besle.yield(AnalyzerInput(buffer: g)) }
        }
        try motor.start()
        son.duyuldu()
        yaz(["ready": true])
        // Düğmeye yeniden basılınca (ya da MailCraft kapanınca) stdin kapanır.
        let dur = DispatchSemaphore(value: 0)
        Thread.detachNewThread {
            _ = FileHandle.standardInput.readDataToEndOfFile()
            dur.signal()
        }
        await withCheckedContinuation { (devam: CheckedContinuation<Void, Never>) in
            Thread.detachNewThread {
                while dur.wait(timeout: .now() + 1) == .timedOut, son.gecen < SESSIZLIK {}
                devam.resume()
            }
        }
        motor.stop()
        giris.removeTap(onBus: 0)
    }
    besle.finish()
    try await cozucu.finalizeAndFinishThroughEndOfInput()
    try await sonuclar.value
} catch {
    hata("failed")
}
