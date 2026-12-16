// mailcraft-ceviri: stdin'den JSON {"texts":[...]} alır, dili algılar, Türkçeye çevirir.
// stdout'a JSON yazar: {"language":"en","name":"İngilizce","texts":[...]} ya da {"error":"same"|"unknown"|"unsupported"|"missing"|"failed"}.
import Foundation
import NaturalLanguage
import Translation

struct Girdi: Decodable { let texts: [String] }
struct Cikti: Encodable {
    var language: String? = nil
    var name: String? = nil
    var texts: [String]? = nil
    var error: String? = nil
    var detail: String? = nil
}

func yaz(_ c: Cikti) {
    if let d = try? JSONEncoder().encode(c) { FileHandle.standardOutput.write(d) }
}

func algila(_ texts: [String]) -> String? {
    let r = NLLanguageRecognizer()
    // Adresler dil algılamasını yanıltmasın.
    let ornek = texts.joined(separator: "\n")
        .replacingOccurrences(of: #"(https?://|www\.)\S+|\S+@\S+"#, with: " ", options: .regularExpression)
    r.processString(String(ornek.prefix(20_000)))
    return r.dominantLanguage.flatMap { $0 == .undetermined ? nil : $0.rawValue }
}

let veri = FileHandle.standardInput.readDataToEndOfFile()
guard let girdi = try? JSONDecoder().decode(Girdi.self, from: veri) else {
    yaz(Cikti(error: "failed", detail: "input")); exit(0)
}
guard let dil = algila(girdi.texts) else { yaz(Cikti(error: "unknown")); exit(0) }
if dil == "tr" { yaz(Cikti(language: dil, error: "same")); exit(0) }

let ad = Locale(identifier: "tr").localizedString(forLanguageCode: dil)?.capitalized(with: Locale(identifier: "tr")) ?? dil
let kaynak = Locale.Language(identifier: dil)
let hedef = Locale.Language(identifier: "tr")
switch await LanguageAvailability().status(from: kaynak, to: hedef) {
case .installed: break
case .supported: yaz(Cikti(language: dil, name: ad, error: "missing")); exit(0)
default: yaz(Cikti(language: dil, name: ad, error: "unsupported")); exit(0)
}

do {
    let oturum = TranslationSession(installedSource: kaynak, target: hedef)
    var sonuc = girdi.texts
    let istekler = girdi.texts.enumerated()
        .filter { $0.element.contains(where: \.isLetter) }
        .map { TranslationSession.Request(sourceText: $0.element, clientIdentifier: String($0.offset)) }
    for y in try await oturum.translations(from: istekler) {
        if let k = y.clientIdentifier, let i = Int(k), sonuc.indices.contains(i) { sonuc[i] = y.targetText }
    }
    yaz(Cikti(language: dil, name: ad, texts: sonuc))
} catch {
    yaz(Cikti(language: dil, error: "failed", detail: "\(error)"))
}
