# 📱 CodeTrans — Android Code Language Translator
### Built in Rust · Powered by Tauri Mobile

A native Android app that takes a line of code, auto-detects the language, 
and shows the equivalent in **Python, JavaScript, Rust, Java, Go, C++, and Swift**.

---

## 🏗️ Architecture

```
code-translator/
├── src/
│   └── index.html          ← Frontend UI (HTML/CSS/JS)
├── src-tauri/
│   ├── src/
│   │   └── main.rs         ← Rust backend (detection + translation logic)
│   ├── Cargo.toml          ← Rust dependencies
│   ├── build.rs            ← Tauri build script
│   └── tauri.conf.json     ← App config (bundle ID, Android settings)
├── package.json            ← Node/Tauri CLI dependencies
└── vite.config.js          ← Vite bundler config
```

**How it works:**
1. User types code in the HTML frontend
2. `invoke('translate', { code })` calls Rust over Tauri's IPC bridge
3. Rust `detect_language()` identifies the source language using pattern matching
4. Rust `translate_code()` applies language-specific transformations
5. Results (6 translations) are returned and rendered with syntax highlighting

---

## 🔧 Prerequisites

### 1. Install Rust
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

### 2. Install Node.js (v18+)
Download from https://nodejs.org or use:
```bash
brew install node   # macOS
# or
winget install OpenJS.NodeJS   # Windows
```

### 3. Install Android Studio + SDK
- Download: https://developer.android.com/studio
- During setup, install: **Android SDK**, **Android NDK**, **Android Emulator**
- Set environment variables:
```bash
export ANDROID_HOME="$HOME/Library/Android/sdk"     # macOS
export NDK_HOME="$ANDROID_HOME/ndk/$(ls $ANDROID_HOME/ndk)"
```

### 4. Add Android Rust targets
```bash
rustup target add \
  aarch64-linux-android \
  armv7-linux-androideabi \
  i686-linux-android \
  x86_64-linux-android
```

### 5. Install Tauri CLI
```bash
cargo install tauri-cli
```

---

## 🚀 Running the App

### Install JS dependencies
```bash
npm install
```

### Run on Android Emulator (live reload)
```bash
npm run android
# or
cargo tauri android dev
```

### Build release APK
```bash
npm run android:build
# or
cargo tauri android build
```
The APK will be at:
`src-tauri/gen/android/app/build/outputs/apk/release/app-release.apk`

### Run on Desktop (for testing without Android)
```bash
cargo tauri dev
```

---

## 🌐 Supported Languages

| From ↓ / To → | Python | JS | Rust | Java | Go | C++ | Swift |
|---------------|--------|----|------|------|----|-----|-------|
| **Python**    | —      | ✅ | ✅   | ✅   | ✅ | ✅  | ✅    |
| **JavaScript**| ✅     | —  | ✅   | ✅   | ✅ | ✅  | ✅    |
| **Rust**      | ✅     | ✅ | —    | ✅   | ✅ | ✅  | ✅    |
| **Java**      | ✅     | ✅ | ✅   | —    | ✅ | —   | —     |
| **Go**        | ✅     | ✅ | ✅   | —    | —  | —   | —     |

---

## 💡 Example Translations

**Input:** `print("Hello, World!")`  
**Detected:** Python

| Language   | Output |
|------------|--------|
| JavaScript | `console.log("Hello, World!");` |
| Rust       | `println!("Hello, World!");` |
| Java       | `System.out.println("Hello, World!");` |
| Go         | `fmt.Println("Hello, World!")` |
| C++        | `std::cout << "Hello, World!" << std::endl;` |
| Swift      | `print("Hello, World!")` |

---

## 🔌 Extending Translations

To add more translation rules, edit `src-tauri/src/main.rs`:

```rust
fn python_to_kotlin(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r"print\((.+)\)", "println($1)");
    out = regex_replace(&out, r"def (\w+)\(([^)]*)\):", "fun $1($2): Unit {");
    out
}
```

Then add it to the `translate_code()` match statement:
```rust
("Python", "Kotlin") => python_to_kotlin(&code),
```

---

## 📦 Dependencies

- **[Tauri](https://tauri.app)** — Rust-native app framework with Android support
- **[Serde](https://serde.rs)** — JSON serialization for IPC
- **[Regex](https://docs.rs/regex)** — Pattern matching for code translation
- **[Vite](https://vitejs.dev)** — Frontend build tool

---

## 📄 License
MIT
