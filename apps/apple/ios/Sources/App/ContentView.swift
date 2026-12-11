import SwiftUI

/// One calm screen in the colours of pitypleasure.com.
struct ContentView: View {
    @EnvironmentObject private var protection: Protection
    @State private var newSites = ""
    @State private var unblockSite = ""
    @State private var message: String?
    @State private var removal: (words: String, allowed: Bool)?

    private let sky = Color(red: 0x1e / 255, green: 0x4c / 255, blue: 0x72 / 255)
    private let paper = Color(red: 0xf4 / 255, green: 0xea / 255, blue: 0xd6 / 255)
    private let cream = Color(red: 0xf8 / 255, green: 0xef / 255, blue: 0xdc / 255)
    private let pine = Color(red: 0x36 / 255, green: 0x3b / 255, blue: 0x32 / 255)
    private let saffron = Color(red: 0xd9 / 255, green: 0xa0 / 255, blue: 0x2a / 255)
    private let red = Color(red: 0xb5 / 255, green: 0x40 / 255, blue: 0x1d / 255)

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                Text("Pitypleasure").font(.system(size: 34, weight: .bold, design: .serif)).foregroundColor(sky)
                Text("Choose your freedom once.").font(.title3).foregroundColor(pine)

                VStack(alignment: .leading, spacing: 6) {
                    Text(protection.filterOn ? "✔ Protection is on." : "✖ Protection is off.")
                        .font(.headline).foregroundColor(protection.filterOn ? sky : red)
                    Text(protection.status).font(.subheadline).foregroundColor(pine)
                }
                .padding(16).frame(maxWidth: .infinity, alignment: .leading)
                .background(cream).cornerRadius(14)

                if !protection.filterOn {
                    button("Turn on protection", sky) {
                        Task {
                            do { try await protection.turnOn() } catch { message = error.localizedDescription }
                        }
                    }
                }

                Text("Block more sites").font(.system(.title2, design: .serif).bold()).foregroundColor(sky).padding(.top, 10)
                Text("One or many, separated by spaces, commas or new lines. Blocked at once, in every app.")
                    .font(.footnote).foregroundColor(pine)
                field("site.com, another-site.com", $newSites)
                button("Block for everyone", sky) {
                    message = protection.add(newSites)
                    newSites = ""
                }
                if protection.sites.isEmpty {
                    Text("Your own list is empty.").font(.subheadline).foregroundColor(pine)
                } else {
                    Text("Your own list:\n" + protection.sites.joined(separator: "\n")).font(.subheadline).foregroundColor(pine)
                }
                field("a site from your list", $unblockSite)
                button("Unblock after 7 days", pine) { message = protection.unblock(unblockSite) }

                button("I want to remove Pitypleasure", red) { removal = protection.askToRemove() }
                    .padding(.top, 20)
            }
            .padding(20)
        }
        .background(paper.ignoresSafeArea())
        .alert(message ?? "", isPresented: Binding(get: { message != nil }, set: { if !$0 { message = nil } })) {
            Button("OK", role: .cancel) {}
        }
        .alert(removal?.allowed == true ? "The choice is yours" : "Not yet. Breathe.",
               isPresented: Binding(get: { removal != nil }, set: { if !$0 { removal = nil } })) {
            if removal?.allowed == true {
                Button("Lift protection") { Task { await protection.release() } }
            }
            Button("Stay protected") { message = protection.stay() }
            Button("Close", role: .cancel) {}
        } message: {
            Text(removal?.words ?? "")
        }
    }

    private func button(_ title: String, _ color: Color, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Text(title).font(.headline).frame(maxWidth: .infinity, minHeight: 50)
                .foregroundColor(color == saffron ? pine : cream)
                .background(color).cornerRadius(25)
        }
    }

    private func field(_ hint: String, _ text: Binding<String>) -> some View {
        TextField(hint, text: text)
            .textInputAutocapitalization(.never).autocorrectionDisabled().keyboardType(.URL)
            .padding(12).background(Color.white).cornerRadius(12).foregroundColor(pine)
    }
}
