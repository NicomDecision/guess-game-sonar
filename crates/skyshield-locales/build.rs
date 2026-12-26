// rust-i18n reads the YAML in a proc macro; without these Cargo leaves stale
// compiled translations when only the locale files change.
fn main() {
  println!("cargo:rerun-if-changed=locales");
  for lang in ["en", "uk", "fr", "es", "pl"] {
    println!("cargo:rerun-if-changed=locales/{lang}.yml");
  }
}
