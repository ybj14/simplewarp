use super::*;
use std::fs;

#[test]
fn pinned_provider_requires_config_and_valid_opencode_key() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let config = home.join(".simplewarp/providers.toml");
    let auth = home.join(".local/share/opencode/auth.json");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::create_dir_all(auth.parent().unwrap()).unwrap();
    assert!(!enabled_at(home));
    fs::write(home.join(".simplewarp/require-file-provider"), "").unwrap();
    assert!(enabled_at(home));
    assert_eq!(load(home).unwrap_err(), CONFIG_ERROR);
    let valid = include_str!("../../providers.example.toml");
    for invalid in [
        valid.replace("false", "true"),
        valid.replace("open.bigmodel.cn", "example.org"),
        valid.replace(MODEL, "claude"),
        "invalid".to_owned(),
    ] {
        fs::write(&config, invalid).unwrap();
        assert_eq!(load(home).unwrap_err(), CONFIG_ERROR);
    }
    fs::write(&config, valid).unwrap();
    assert_eq!(load(home).unwrap_err(), KEY_ERROR);
    for bad in [
        "{}",
        "bad json",
        r#"{"zhipuai-coding-plan":{"type":"api","key":""}}"#,
    ] {
        fs::write(&auth, bad).unwrap();
        assert_eq!(load(home).unwrap_err(), KEY_ERROR);
    }
    for key in ["first", "rotated"] {
        fs::write(
            &auth,
            serde_json::json!({"zhipuai-coding-plan":{"type":"api","key":key}}).to_string(),
        )
        .unwrap();
        let target = load(home).unwrap();
        assert_eq!(target.api_key, key);
        assert_eq!(target.model, "glm-5.4");
        assert_eq!(
            target.endpoint_url(),
            "https://open.bigmodel.cn/api/coding/paas/v4/chat/completions"
        );
    }
}

#[test]
fn dev_follows_edits_without_changing_pinned_routes() {
    use super::dev_routes::{FOLLOW, resolve};
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path();
    for dir in [
        ".simplewarp-dev",
        ".local/share/opencode",
        "Tools/fallback-bridge",
        ".zcode/v2",
    ] {
        fs::create_dir_all(home.join(dir)).unwrap();
    }
    let config = home.join(".simplewarp-dev/providers.toml");
    let bridge = home.join("Tools/fallback-bridge/config.json");
    fs::write(
        home.join(".local/share/opencode/auth.json"),
        r#"{"zhipuai-coding-plan":{"type":"api","key":"direct"}}"#,
    )
    .unwrap();
    fs::write(
        &bridge,
        r#"{"host":"127.0.0.1","port":18791,"model":"auto","apiKey":"local"}"#,
    )
    .unwrap();
    fs::write(home.join(".zcode/v2/provider_config.json"),r#"{"config":{"providerConfigRules":{"providerRules":[{"providerId":"minimax","config":{"access":{"apiKey":"mini"}}},{"providerId":"moonshot-kimi","config":{"access":{"apiKey":"kimi"}}}]}}}"#).unwrap();
    assert!(resolve(home, FOLLOW).is_err());
    fs::write(&config, "default_model = 'glm-5.4'").unwrap();
    assert_eq!(resolve(home, FOLLOW).unwrap().api_key, "direct");
    fs::write(&config, "default_model = 'auto-fallback'").unwrap();
    let auto = resolve(home, FOLLOW).unwrap();
    assert_eq!(auto.api_key, "local");
    assert_eq!(auto.endpoint_url(), "http://127.0.0.1:18791/v1/messages");
    assert_eq!(resolve(home, MODEL).unwrap().api_key, "direct");
    assert_eq!(resolve(home, "minimax-m4").unwrap().api_key, "mini");
    assert_eq!(resolve(home, "k3.1-pro").unwrap().api_key, "kimi");
    fs::write(
        &bridge,
        r#"{"host":"other","port":18791,"model":"auto","apiKey":"local"}"#,
    )
    .unwrap();
    assert!(resolve(home, FOLLOW).is_err());
    fs::write(&config, "default_model = 'oops'").unwrap();
    assert!(resolve(home, FOLLOW).is_err());
    assert!(resolve(home, "unknown").is_err());
}
