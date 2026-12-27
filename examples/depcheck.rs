// Temporary dependency readiness probe.
fn main() {
    let _ = std::any::type_name::<eframe::NativeOptions>();
    let _ = syntect::parsing::SyntaxSet::load_defaults_newlines();
    let _ = rfd::FileDialog::new();
    let _ = encoding_rs::UTF_8;
    let _: Option<regex::Regex> = None;
}
