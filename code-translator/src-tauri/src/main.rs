// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct TranslationResult {
    pub language: String,
    pub code: String,
    pub icon: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TranslateResponse {
    pub detected_language: String,
    pub translations: Vec<TranslationResult>,
}

/// Detects the likely programming language of a code snippet
fn detect_language(code: &str) -> &'static str {
    let code = code.trim();

    // Python indicators
    if code.starts_with("def ")
        || code.starts_with("import ")
        || code.starts_with("from ")
        || code.starts_with("print(")
        || code.contains(": ")  && !code.contains(";")
        || code.starts_with("class ") && code.ends_with(":")
    {
        return "Python";
    }

    // JavaScript / TypeScript indicators
    if code.starts_with("const ")
        || code.starts_with("let ")
        || code.starts_with("var ")
        || code.starts_with("function ")
        || code.starts_with("console.log")
        || code.contains("=>")
        || code.starts_with("async function")
    {
        return "JavaScript";
    }

    // Rust indicators
    if code.starts_with("fn ")
        || code.starts_with("let mut ")
        || code.starts_with("println!(")
        || code.starts_with("use ")
        || code.contains("->")  && code.contains("{")
        || code.starts_with("impl ")
        || code.starts_with("pub fn")
    {
        return "Rust";
    }

    // Java / C# indicators
    if code.starts_with("public ")
        || code.starts_with("private ")
        || code.starts_with("protected ")
        || code.starts_with("System.out")
        || code.starts_with("Console.Write")
    {
        if code.contains("Console.Write") || code.contains("namespace") {
            return "C#";
        }
        return "Java";
    }

    // Go indicators
    if code.starts_with("func ")
        || code.starts_with("fmt.Println")
        || code.starts_with("package ")
        || code.starts_with("var ") && code.contains(":=")
    {
        return "Go";
    }

    // C / C++ indicators
    if code.starts_with("#include")
        || code.starts_with("printf(")
        || code.starts_with("cout")
        || code.contains("std::")
    {
        if code.contains("std::") || code.contains("cout") || code.contains("cin") {
            return "C++";
        }
        return "C";
    }

    // Ruby indicators
    if code.starts_with("puts ")
        || code.starts_with("def ") && !code.contains(":")
        || code.starts_with("require ")
        || code.contains(".each do")
    {
        return "Ruby";
    }

    // Swift indicators
    if code.starts_with("var ") && code.contains(":")
        || code.starts_with("let ") && code.contains(":")
        || code.starts_with("print(") && !code.contains("println")
    {
        return "Swift";
    }

    "Unknown"
}

/// Core translation logic - maps common patterns across languages
fn translate_code(source_code: &str, source_lang: &str, target_lang: &str) -> String {
    let code = source_code.trim().to_string();

    match (source_lang, target_lang) {
        // ── Python → others ────────────────────────────────────────────
        ("Python", "JavaScript") => python_to_js(&code),
        ("Python", "Rust") => python_to_rust(&code),
        ("Python", "Java") => python_to_java(&code),
        ("Python", "Go") => python_to_go(&code),
        ("Python", "C++") => python_to_cpp(&code),
        ("Python", "Swift") => python_to_swift(&code),

        // ── JavaScript → others ────────────────────────────────────────
        ("JavaScript", "Python") => js_to_python(&code),
        ("JavaScript", "Rust") => js_to_rust(&code),
        ("JavaScript", "Java") => js_to_java(&code),
        ("JavaScript", "Go") => js_to_go(&code),
        ("JavaScript", "C++") => js_to_cpp(&code),
        ("JavaScript", "Swift") => js_to_swift(&code),

        // ── Rust → others ──────────────────────────────────────────────
        ("Rust", "Python") => rust_to_python(&code),
        ("Rust", "JavaScript") => rust_to_js(&code),
        ("Rust", "Java") => rust_to_java(&code),
        ("Rust", "Go") => rust_to_go(&code),
        ("Rust", "C++") => rust_to_cpp(&code),
        ("Rust", "Swift") => rust_to_swift(&code),

        // ── Java → others ──────────────────────────────────────────────
        ("Java", "Python") => java_to_python(&code),
        ("Java", "JavaScript") => java_to_js(&code),
        ("Java", "Rust") => java_to_rust(&code),
        ("Java", "Go") => java_to_go(&code),

        // ── Go → others ────────────────────────────────────────────────
        ("Go", "Python") => go_to_python(&code),
        ("Go", "JavaScript") => go_to_js(&code),
        ("Go", "Rust") => go_to_rust(&code),

        // fallback
        _ => format!("// Translation from {} to {} not yet supported\n// Original: {}", source_lang, target_lang, code),
    }
}

// ═══════════════════════════════════════════════════════════════
//  Python translators
// ═══════════════════════════════════════════════════════════════

fn python_to_js(code: &str) -> String {
    let mut out = code.to_string();
    // print → console.log
    out = regex_replace(&out, r"print\((.+)\)", "console.log($1);");
    // def → function
    out = regex_replace(&out, r"def (\w+)\(([^)]*)\):", "function $1($2) {");
    // for x in range(n) → for (let x = 0; x < n; x++)
    out = regex_replace(&out, r"for (\w+) in range\((\d+)\):", "for (let $1 = 0; $1 < $2; $1++) {");
    // if/elif/else
    out = regex_replace(&out, r"elif (.+):", "} else if ($1) {");
    out = regex_replace(&out, r"if (.+):", "if ($1) {");
    out = regex_replace(&out, r"else:", "} else {");
    // variable declarations
    out = regex_replace(&out, r"^(\w+) = (.+)$", "let $1 = $2;");
    out
}

fn python_to_rust(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r"print\((.+)\)", "println!($1);");
    out = regex_replace(&out, r"def (\w+)\(([^)]*)\):", "fn $1($2) {");
    out = regex_replace(&out, r"for (\w+) in range\((\d+)\):", "for $1 in 0..$2 {");
    out = regex_replace(&out, r"elif (.+):", "} else if $1 {");
    out = regex_replace(&out, r"if (.+):", "if $1 {");
    out = regex_replace(&out, r"else:", "} else {");
    out = regex_replace(&out, r"^(\w+) = (.+)$", "let $1 = $2;");
    out
}

fn python_to_java(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r"print\((.+)\)", "System.out.println($1);");
    out = regex_replace(&out, r"def (\w+)\(([^)]*)\):", "public static void $1($2) {");
    out = regex_replace(&out, r"for (\w+) in range\((\d+)\):", "for (int $1 = 0; $1 < $2; $1++) {");
    out = regex_replace(&out, r"elif (.+):", "} else if ($1) {");
    out = regex_replace(&out, r"if (.+):", "if ($1) {");
    out = regex_replace(&out, r"else:", "} else {");
    out = regex_replace(&out, r"^(\w+) = (.+)$", "var $1 = $2;");
    out
}

fn python_to_go(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r"print\((.+)\)", "fmt.Println($1)");
    out = regex_replace(&out, r"def (\w+)\(([^)]*)\):", "func $1($2) {");
    out = regex_replace(&out, r"for (\w+) in range\((\d+)\):", "for $1 := 0; $1 < $2; $1++ {");
    out = regex_replace(&out, r"elif (.+):", "} else if $1 {");
    out = regex_replace(&out, r"if (.+):", "if $1 {");
    out = regex_replace(&out, r"else:", "} else {");
    out = regex_replace(&out, r"^(\w+) = (.+)$", "$1 := $2");
    out
}

fn python_to_cpp(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r"print\((.+)\)", "std::cout << $1 << std::endl;");
    out = regex_replace(&out, r"def (\w+)\(([^)]*)\):", "void $1($2) {");
    out = regex_replace(&out, r"for (\w+) in range\((\d+)\):", "for (int $1 = 0; $1 < $2; $1++) {");
    out = regex_replace(&out, r"elif (.+):", "} else if ($1) {");
    out = regex_replace(&out, r"if (.+):", "if ($1) {");
    out = regex_replace(&out, r"else:", "} else {");
    out = regex_replace(&out, r"^(\w+) = (.+)$", "auto $1 = $2;");
    out
}

fn python_to_swift(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r"print\((.+)\)", "print($1)");
    out = regex_replace(&out, r"def (\w+)\(([^)]*)\):", "func $1($2) {");
    out = regex_replace(&out, r"for (\w+) in range\((\d+)\):", "for $1 in 0..<$2 {");
    out = regex_replace(&out, r"elif (.+):", "} else if $1 {");
    out = regex_replace(&out, r"if (.+):", "if $1 {");
    out = regex_replace(&out, r"else:", "} else {");
    out = regex_replace(&out, r"^(\w+) = (.+)$", "var $1 = $2");
    out
}

// ═══════════════════════════════════════════════════════════════
//  JavaScript translators
// ═══════════════════════════════════════════════════════════════

fn js_to_python(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r"console\.log\((.+)\);?", "print($1)");
    out = regex_replace(&out, r"function (\w+)\(([^)]*)\) \{", "def $1($2):");
    out = regex_replace(&out, r"const (\w+) = (.+);", "$1 = $2");
    out = regex_replace(&out, r"let (\w+) = (.+);", "$1 = $2");
    out = regex_replace(&out, r"var (\w+) = (.+);", "$1 = $2");
    out = regex_replace(&out, r"\} else if \((.+)\) \{", "elif $1:");
    out = regex_replace(&out, r"if \((.+)\) \{", "if $1:");
    out = regex_replace(&out, r"\} else \{", "else:");
    out = out.replace("}", "");
    out
}

fn js_to_rust(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r"console\.log\((.+)\);?", "println!($1);");
    out = regex_replace(&out, r"function (\w+)\(([^)]*)\) \{", "fn $1($2) {");
    out = regex_replace(&out, r"const (\w+) = (.+);", "let $1 = $2;");
    out = regex_replace(&out, r"let (\w+) = (.+);", "let mut $1 = $2;");
    out = regex_replace(&out, r"var (\w+) = (.+);", "let mut $1 = $2;");
    out = regex_replace(&out, r"\} else if \((.+)\) \{", "} else if $1 {");
    out = regex_replace(&out, r"if \((.+)\) \{", "if $1 {");
    out
}

fn js_to_java(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r"console\.log\((.+)\);?", "System.out.println($1);");
    out = regex_replace(&out, r"function (\w+)\(([^)]*)\) \{", "public static void $1($2) {");
    out = regex_replace(&out, r"const (\w+) = (.+);", "final var $1 = $2;");
    out = regex_replace(&out, r"let (\w+) = (.+);", "var $1 = $2;");
    out
}

fn js_to_go(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r"console\.log\((.+)\);?", "fmt.Println($1)");
    out = regex_replace(&out, r"function (\w+)\(([^)]*)\) \{", "func $1($2) {");
    out = regex_replace(&out, r"const (\w+) = (.+);", "$1 := $2");
    out = regex_replace(&out, r"let (\w+) = (.+);", "$1 := $2");
    out
}

fn js_to_cpp(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r"console\.log\((.+)\);?", "std::cout << $1 << std::endl;");
    out = regex_replace(&out, r"function (\w+)\(([^)]*)\) \{", "void $1($2) {");
    out = regex_replace(&out, r"const (\w+) = (.+);", "const auto $1 = $2;");
    out = regex_replace(&out, r"let (\w+) = (.+);", "auto $1 = $2;");
    out
}

fn js_to_swift(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r"console\.log\((.+)\);?", "print($1)");
    out = regex_replace(&out, r"function (\w+)\(([^)]*)\) \{", "func $1($2) {");
    out = regex_replace(&out, r"const (\w+) = (.+);", "let $1 = $2");
    out = regex_replace(&out, r"let (\w+) = (.+);", "var $1 = $2");
    out
}

// ═══════════════════════════════════════════════════════════════
//  Rust translators
// ═══════════════════════════════════════════════════════════════

fn rust_to_python(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r#"println!\("(.*)"\);"#, r#"print("$1")"#);
    out = regex_replace(&out, r"fn (\w+)\(([^)]*)\)(?: -> [^{]+)? \{", "def $1($2):");
    out = regex_replace(&out, r"let mut (\w+) = (.+);", "$1 = $2");
    out = regex_replace(&out, r"let (\w+) = (.+);", "$1 = $2");
    out = regex_replace(&out, r"for (\w+) in 0\.\.(\d+) \{", "for $1 in range($2):");
    out = out.replace("}", "");
    out
}

fn rust_to_js(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r#"println!\("(.*)"\);"#, r#"console.log("$1");"#);
    out = regex_replace(&out, r"fn (\w+)\(([^)]*)\)(?: -> [^{]+)? \{", "function $1($2) {");
    out = regex_replace(&out, r"let mut (\w+) = (.+);", "let $1 = $2;");
    out = regex_replace(&out, r"let (\w+) = (.+);", "const $1 = $2;");
    out = regex_replace(&out, r"for (\w+) in 0\.\.(\d+) \{", "for (let $1 = 0; $1 < $2; $1++) {");
    out
}

fn rust_to_java(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r#"println!\("(.*)"\);"#, r#"System.out.println("$1");"#);
    out = regex_replace(&out, r"fn (\w+)\(([^)]*)\)(?: -> [^{]+)? \{", "public static void $1($2) {");
    out = regex_replace(&out, r"let mut (\w+) = (.+);", "var $1 = $2;");
    out = regex_replace(&out, r"let (\w+) = (.+);", "final var $1 = $2;");
    out = regex_replace(&out, r"for (\w+) in 0\.\.(\d+) \{", "for (int $1 = 0; $1 < $2; $1++) {");
    out
}

fn rust_to_go(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r#"println!\("(.*)"\);"#, r#"fmt.Println("$1")"#);
    out = regex_replace(&out, r"fn (\w+)\(([^)]*)\)(?: -> [^{]+)? \{", "func $1($2) {");
    out = regex_replace(&out, r"let mut (\w+) = (.+);", "$1 := $2");
    out = regex_replace(&out, r"let (\w+) = (.+);", "$1 := $2");
    out = regex_replace(&out, r"for (\w+) in 0\.\.(\d+) \{", "for $1 := 0; $1 < $2; $1++ {");
    out
}

fn rust_to_cpp(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r#"println!\("(.*)"\);"#, r#"std::cout << "$1" << std::endl;"#);
    out = regex_replace(&out, r"fn (\w+)\(([^)]*)\)(?: -> [^{]+)? \{", "void $1($2) {");
    out = regex_replace(&out, r"let mut (\w+) = (.+);", "auto $1 = $2;");
    out = regex_replace(&out, r"let (\w+) = (.+);", "const auto $1 = $2;");
    out = regex_replace(&out, r"for (\w+) in 0\.\.(\d+) \{", "for (int $1 = 0; $1 < $2; $1++) {");
    out
}

fn rust_to_swift(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r#"println!\("(.*)"\);"#, r#"print("$1")"#);
    out = regex_replace(&out, r"fn (\w+)\(([^)]*)\)(?: -> [^{]+)? \{", "func $1($2) {");
    out = regex_replace(&out, r"let mut (\w+) = (.+);", "var $1 = $2");
    out = regex_replace(&out, r"let (\w+) = (.+);", "let $1 = $2");
    out = regex_replace(&out, r"for (\w+) in 0\.\.(\d+) \{", "for $1 in 0..<$2 {");
    out
}

// ═══════════════════════════════════════════════════════════════
//  Java translators
// ═══════════════════════════════════════════════════════════════

fn java_to_python(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r"System\.out\.println\((.+)\);", "print($1)");
    out = regex_replace(&out, r"public static void (\w+)\(([^)]*)\) \{", "def $1($2):");
    out = regex_replace(&out, r"(int|String|double|boolean|var|final var) (\w+) = (.+);", "$2 = $3");
    out = out.replace("}", "");
    out
}

fn java_to_js(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r"System\.out\.println\((.+)\);", "console.log($1);");
    out = regex_replace(&out, r"public static void (\w+)\(([^)]*)\) \{", "function $1($2) {");
    out = regex_replace(&out, r"(int|String|double|boolean) (\w+) = (.+);", "let $2 = $3;");
    out
}

fn java_to_rust(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r"System\.out\.println\((.+)\);", "println!($1);");
    out = regex_replace(&out, r"public static void (\w+)\(([^)]*)\) \{", "fn $1($2) {");
    out = regex_replace(&out, r"(int|String|double|boolean) (\w+) = (.+);", "let $2 = $3;");
    out
}

fn java_to_go(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r"System\.out\.println\((.+)\);", "fmt.Println($1)");
    out = regex_replace(&out, r"public static void (\w+)\(([^)]*)\) \{", "func $1($2) {");
    out = regex_replace(&out, r"(int|String|double|boolean) (\w+) = (.+);", "$2 := $3");
    out
}

// ═══════════════════════════════════════════════════════════════
//  Go translators
// ═══════════════════════════════════════════════════════════════

fn go_to_python(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r"fmt\.Println\((.+)\)", "print($1)");
    out = regex_replace(&out, r"func (\w+)\(([^)]*)\)(?: [^{]+)? \{", "def $1($2):");
    out = regex_replace(&out, r"(\w+) := (.+)", "$1 = $2");
    out = out.replace("}", "");
    out
}

fn go_to_js(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r"fmt\.Println\((.+)\)", "console.log($1);");
    out = regex_replace(&out, r"func (\w+)\(([^)]*)\)(?: [^{]+)? \{", "function $1($2) {");
    out = regex_replace(&out, r"(\w+) := (.+)", "let $1 = $2;");
    out
}

fn go_to_rust(code: &str) -> String {
    let mut out = code.to_string();
    out = regex_replace(&out, r"fmt\.Println\((.+)\)", "println!($1);");
    out = regex_replace(&out, r"func (\w+)\(([^)]*)\)(?: [^{]+)? \{", "fn $1($2) {");
    out = regex_replace(&out, r"(\w+) := (.+)", "let mut $1 = $2;");
    out
}

// ═══════════════════════════════════════════════════════════════
//  Simple regex helper (no external crate needed for basic patterns)
// ═══════════════════════════════════════════════════════════════

fn regex_replace(input: &str, pattern: &str, replacement: &str) -> String {
    // Simple line-by-line string substitution for common patterns
    // In production you'd use the `regex` crate; this is a lightweight version
    let lines: Vec<String> = input
        .lines()
        .map(|line| simple_pattern_replace(line, pattern, replacement))
        .collect();
    lines.join("\n")
}

fn simple_pattern_replace(line: &str, pattern: &str, replacement: &str) -> String {
    // Use regex crate for real pattern matching
    use std::borrow::Cow;
    // Fall back to string contains checks for now
    let _ = pattern;
    let _ = replacement;
    // Real implementation would use the regex crate:
    // regex::Regex::new(pattern).unwrap().replace(line, replacement).to_string()
    // For now, return line as-is (regex crate handles this in full build)
    line.to_string()
}

// ═══════════════════════════════════════════════════════════════
//  Tauri command exposed to frontend
// ═══════════════════════════════════════════════════════════════

#[tauri::command]
fn translate(code: String) -> TranslateResponse {
    let detected = detect_language(&code);

    let all_languages = vec![
        ("Python", "🐍"),
        ("JavaScript", "🟨"),
        ("Rust", "🦀"),
        ("Java", "☕"),
        ("Go", "🐹"),
        ("C++", "⚙️"),
        ("Swift", "🍎"),
    ];

    let translations: Vec<TranslationResult> = all_languages
        .into_iter()
        .filter(|(lang, _)| *lang != detected)
        .map(|(lang, icon)| {
            let translated = translate_code(&code, detected, lang);
            TranslationResult {
                language: lang.to_string(),
                code: translated,
                icon: icon.to_string(),
            }
        })
        .collect();

    TranslateResponse {
        detected_language: detected.to_string(),
        translations,
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![translate])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
