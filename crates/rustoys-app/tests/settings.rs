use app_lib::settings::{self, Settings};

fn temp_path(name: &str) -> std::path::PathBuf {
    std::env::temp_dir()
        .join(format!("rustoys-test-{}-{}", std::process::id(), name))
        .join("settings.json")
}

#[test]
fn load_returns_defaults_when_file_missing() {
    let s = settings::load(&temp_path("missing"));
    assert_eq!(s, Settings::default());
    assert!(s.background_resident);
    assert!(s.hide_dock_when_closed);
}

#[test]
fn save_then_load_roundtrips() {
    let path = temp_path("roundtrip");
    let s = Settings { background_resident: false, hide_dock_when_closed: true };
    settings::save(&path, s).unwrap();
    assert_eq!(settings::load(&path), s);
}

#[test]
fn load_returns_defaults_on_corrupt_file() {
    let path = temp_path("corrupt");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "not json").unwrap();
    assert_eq!(settings::load(&path), Settings::default());
}
