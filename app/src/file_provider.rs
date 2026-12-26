//! An opt-in, single-provider policy. The marker keeps an accidentally deleted
//! config from re-enabling keychain discovery on the next launch.
use std::path::Path;
use std::sync::LazyLock;

use local_inference::{ProviderTarget, Schema};
use serde::Deserialize;

pub const MODEL: &str = "glm-5.4";
const URL: &str = "https://open.bigmodel.cn/api/coding/paas/v4";
const CONFIG_ERROR: &str =
    "Check ~/.simplewarp/providers.toml. Only Zhipu Coding Plan glm-5.4 is allowed. No fallback.";
const KEY_ERROR: &str = "Cannot read the Zhipu Coding Plan key from OpenCode. Check ~/.local/share/opencode/auth.json. No fallback.";

static ENABLED: LazyLock<bool> =
    LazyLock::new(|| dirs::home_dir().is_none_or(|home| enabled_at(&home)));

fn enabled_at(home: &Path) -> bool {
    ["providers.toml", "require-file-provider"]
        .iter()
        .any(|name| {
            !matches!(home.join(".simplewarp").join(name).symlink_metadata(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound)
        })
}

pub fn enabled() -> bool {
    DEV || *ENABLED
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    provider: String,
    default_model: String,
    base_url: String,
    credential_source: String,
    fallback: bool,
}

#[derive(Deserialize)]
struct Credentials {
    #[serde(rename = "zhipuai-coding-plan")]
    zhipu: Key,
}

#[derive(Deserialize)]
struct Key {
    #[serde(rename = "type")]
    kind: String,
    key: String,
}

pub const DEV: bool = warp_core::channel::ChannelState::LOCAL_DEV;
#[path = "dev_routes.rs"]
pub mod dev_routes;

pub fn target(selected: &str) -> Result<ProviderTarget, &'static str> {
    let home = dirs::home_dir().ok_or(CONFIG_ERROR)?;
    if DEV {
        return dev_routes::resolve(&home, selected);
    }
    load(&home)
}

fn load(home: &Path) -> Result<ProviderTarget, &'static str> {
    let text = std::fs::read_to_string(home.join(".simplewarp/providers.toml"))
        .map_err(|_| CONFIG_ERROR)?;
    let config: Config = toml::from_str(&text).map_err(|_| CONFIG_ERROR)?;
    // Never let a configuration edit redirect a borrowed credential to another host.
    if config.provider != "zhipu"
        || config.default_model != MODEL
        || config.fallback
        || config.base_url != URL
        || config.credential_source != "opencode:zhipuai-coding-plan"
    {
        return Err(CONFIG_ERROR);
    }
    zhipu(home)
}

fn zhipu(home: &Path) -> Result<ProviderTarget, &'static str> {
    let file =
        std::fs::File::open(home.join(".local/share/opencode/auth.json")).map_err(|_| KEY_ERROR)?;
    let creds: Credentials = serde_json::from_reader(file).map_err(|_| KEY_ERROR)?;
    let key = creds.zhipu.key;
    if creds.zhipu.kind != "api" || key.is_empty() || !key.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(KEY_ERROR);
    }
    Ok(ProviderTarget {
        schema: Schema::OpenaiChatCompletions,
        base_url: URL.to_owned(),
        api_key: key,
        model: MODEL.to_owned(),
        is_custom: true,
    })
}

#[cfg(test)]
#[path = "file_provider_tests.rs"]
mod tests;
