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
