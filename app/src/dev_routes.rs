//! Local Dev policy. IDs are stable across restored conversations. A direct
//! selection never goes through the bridge, even when the file selects Auto.
use super::{MODEL, ProviderTarget, Schema};
use serde::Deserialize;
use std::path::Path;

pub const FOLLOW: &str = "follow-config";
pub const CHOICES: &[(&str, &str, &str)] = &[
    (FOLLOW, "跟随配置", "随配置更新"),
    (MODEL, "glm-5.4", "智谱直连，不回退"),
    ("minimax-m4", "MiniMax M4", "MiniMax 直连，不回退"),
    ("k3.1-pro", "Kimi K3.1 Pro", "Kimi 直连，不回退"),
    ("auto-fallback", "Auto Fallback", "本机桥接"),
];
const INVALID: &str = "检查 ~/.simplewarp-dev/providers.toml 的 default_model（glm-5.4、minimax-m4、k3.1-pro、auto-fallback）。已停止请求。";
const BRIDGE: &str = "请检查本机 fallback-bridge 的配置和口令（127.0.0.1:18791）。";
const DIRECT: &str = "所选模型的 ZCode 凭据不可用，未回退。";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Policy {
    default_model: String,
}

fn read(home: &Path, file: &str) -> Option<serde_json::Value> {
    serde_json::from_reader(std::fs::File::open(home.join(file)).ok()?).ok()
}

fn configured(home: &Path) -> Result<String, &'static str> {
    let text = std::fs::read_to_string(home.join(".simplewarp-dev/providers.toml"))
        .map_err(|_| INVALID)?;
    let policy = toml::from_str::<Policy>(&text).map_err(|_| INVALID)?;
    Ok(policy.default_model)
}

// Only read the non-secret policy when refreshing the selector. The request
// resolves it again so an open window never pins a stale default.
pub fn follow_label() -> String {
    let configured = dirs::home_dir().and_then(|home| configured(&home).ok());
    let name = CHOICES
        .iter()
        .skip(1)
        .find(|(id, _, _)| Some(*id) == configured.as_deref())
        .map_or("配置错误", |(_, name, _)| *name);
    format!("跟随配置 · {name}")
}

pub fn resolve(home: &Path, selected: &str) -> Result<ProviderTarget, &'static str> {
    let policy;
    let route = match selected {
        FOLLOW | "" => {
            policy = configured(home)?;
            policy.as_str()
        }
        id => id,
    };
    let target = direct_or_bridge(home, route)?;
    log::info!("SimpleWarp Dev model route: {route}");
    Ok(target)
}

fn direct_or_bridge(home: &Path, route: &str) -> Result<ProviderTarget, &'static str> {
    let (url, model, key) = match route {
        MODEL => return super::zhipu(home),
        "auto-fallback" => {
            let cfg = read(home, "Tools/fallback-bridge/config.json").ok_or(BRIDGE)?;
            if cfg["host"] != "127.0.0.1" || cfg["port"] != 18791 || cfg["model"] != "auto" {
                return Err(BRIDGE);
            }
            (
                "http://127.0.0.1:18791/v1",
                "auto",
                cfg["apiKey"].as_str().ok_or(BRIDGE)?.to_owned(),
            )
        }
        "minimax-m4" | "k3.1-pro" => {
            let (provider, url, model) = if route == "minimax-m4" {
                (
                    "minimax",
                    "https://api.minimaxi.com/anthropic/v1",
                    "MiniMax-M4",
                )
            } else {
                (
                    "moonshot-kimi",
                    "https://api.kimi.com/coding/v1",
                    "k3.1-pro",
                )
            };
            let doc = read(home, ".zcode/v2/provider_config.json").ok_or(DIRECT)?;
            let key = doc
                .pointer("/config/providerConfigRules/providerRules")
                .and_then(|v| v.as_array())
                .and_then(|rules| rules.iter().find(|r| r["providerId"] == provider))
                .and_then(|r| r.pointer("/config/access/apiKey"))
                .and_then(|v| v.as_str())
                .ok_or(DIRECT)?;
            (url, model, key.to_owned())
        }
        _ => return Err(INVALID),
    };
    if key.is_empty() || !key.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(if route == "auto-fallback" {
            BRIDGE
        } else {
            DIRECT
        });
    }
    Ok(ProviderTarget {
        schema: Schema::AnthropicMessages,
        base_url: url.into(),
        model: model.into(),
        api_key: key,
        is_custom: true,
    })
}
