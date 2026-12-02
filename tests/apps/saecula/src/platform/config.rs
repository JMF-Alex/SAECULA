use super::*;

#[test]
fn partial_config_keeps_defaults() {
    let c: Config = toml::from_str("vsync = false").unwrap();
    assert_eq!(
        c,
        Config {
            vsync: false,
            ..Config::default()
        }
    );
}

#[test]
fn unknown_keys_are_rejected() {
    assert!(toml::from_str::<Config>("vsinc = false").is_err());
}

#[test]
fn shipped_config_parses() {
    toml::from_str::<Config>(include_str!("../../../../../saecula.toml")).unwrap();
}

#[test]
fn missing_file_gives_defaults() {
    assert_eq!(Config::load(Path::new("definitely/not/here.toml")), Config::default());
}

#[test]
fn settings_round_trip_through_toml() {
    let mut c = Config::default();
    c.keys.stop = KeyCode::KeyX;
    c.fullscreen = true;
    let text = toml::to_string(&c).unwrap();
    assert!(text.contains("stop = \"KeyX\""), "{text}");
    assert_eq!(toml::from_str::<Config>(&text).unwrap(), c);
}
