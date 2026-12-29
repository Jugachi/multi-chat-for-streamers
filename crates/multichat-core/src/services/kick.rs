//! Kick chat. Kick has no official chat library; its web player reads chat from
//! a public Pusher websocket. We look up the channel's chatroom id once, then subscribe.

use super::Ctx;
use crate::emotes::Emotes;
use crate::html::escape;
use crate::hub::{Activity, Badge, ChatMessage, ConnState};
use crate::platform::Platform;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message;

const P: Platform = Platform::Kick;
const DEFAULT_PUSHER_KEY: &str = "34bf7a0ff419a2a775b9";
const DEFAULT_PUSHER_CLUSTER: &str = "us2";
const RETRY: Duration = Duration::from_secs(30);

struct ChannelInfo {
    channel_id: Option<u64>,
    chatroom_id: u64,
    /// `(months, image_url)` sorted ascending by months.
    sub_badges: Vec<(u64, String)>,
}

fn pusher_url(cluster: &str, app_key: &str) -> String {
    format!("wss://ws-{cluster}.pusher.com/app/{app_key}?protocol=7&client=js&version=8.4.0&flash=false")
}

/// Accepts "name", "@name" or a kick.com URL.
pub fn normalize(input: &str) -> String {
    let mut s = input.trim().to_string();
    let lower = s.to_lowercase();
    if let Some(i) = lower.find("kick.com/") {
        s = s[i + "kick.com/".len()..].split(['/', '?', '#']).next().unwrap_or("").to_string();
    }
    s.trim_start_matches('@').to_lowercase()
}

pub async fn run(ctx: Ctx, channel: String) {
    loop {
        ctx.hub.set_state(P, ConnState::Connecting, "Looking up Kick channel...");
        let info = match fetch_channel_info(&ctx.http, &channel).await {
            Ok(info) => info,
            Err(e) => {
                ctx.retry_later(P, &format!("Lookup failed ({e})."), RETRY).await;
                continue;
            }
        };
        let ws_url = negotiate_pusher_url(&ctx.http, info.channel_id).await;
        let reason = match session(&ctx, &ws_url, info.chatroom_id, &info.sub_badges).await {
            Ok(()) => "Chat connection closed.".to_string(),
            Err(e) => format!("Chat connection failed ({e})."),
        };
        ctx.retry_later(P, &reason, RETRY).await;
    }
}

async fn fetch_json(http: &reqwest::Client, url: &str) -> anyhow::Result<Value> {
    let res = http.get(url).header("Accept", "application/json").send().await?;
    let status = res.status();
    if status.is_success() {
        if let Ok(json) = res.json::<Value>().await {
            return Ok(json);
        }
    } else if status.as_u16() != 403 {
        anyhow::bail!("Kick API returned HTTP {}", status.as_u16());
    }
    // Cloudflare blocks reqwest's TLS fingerprint on kick.com with HTTP 403;
    // fall back to the system `curl` binary (pre-installed on Windows 10+, macOS, Linux).
    fetch_json_via_curl(url).await
}

async fn fetch_json_via_curl(url: &str) -> anyhow::Result<Value> {
    let mut cmd = tokio::process::Command::new("curl");
    cmd.args([
        "-sS",
        "--max-time",
        "15",
        "-H",
        "Accept: application/json",
        "-A",
        super::USER_AGENT,
        "-w",
        "\n%{http_code}",
        url,
    ]);
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let output = cmd.output().await.map_err(|e| anyhow::anyhow!("Kick API returned HTTP 403 and curl fallback failed ({e})"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("curl failed: {}", stderr.trim());
    }
    let stdout = String::from_utf8(output.stdout)?;
    let (body, code_str) = stdout.rsplit_once('\n').ok_or_else(|| anyhow::anyhow!("unexpected curl output"))?;
    let code: u16 = code_str.trim().parse().unwrap_or(0);
    if !(200..300).contains(&code) {
        anyhow::bail!("Kick API returned HTTP {code}");
    }
    Ok(serde_json::from_str(body)?)
}

async fn fetch_channel_info(http: &reqwest::Client, slug: &str) -> anyhow::Result<ChannelInfo> {
    let data = fetch_json(http, &format!("https://kick.com/api/v2/channels/{slug}")).await?;
    let chatroom_id = data["chatroom"]["id"].as_u64().ok_or_else(|| anyhow::anyhow!("channel not found"))?;
    let channel_id = data["id"].as_u64();
    let mut sub_badges: Vec<(u64, String)> = data["subscriber_badges"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|b| {
            let months = b["months"].as_u64()?;
            let src = b["badge_image"]["src"].as_str().filter(|s| !s.is_empty())?;
            Some((months, src.to_string()))
        })
        .collect();
    sub_badges.sort_by_key(|(m, _)| *m);
    Ok(ChannelInfo { channel_id, chatroom_id, sub_badges })
}

/// Asks Kick's realtime negotiation endpoint for the current Pusher app key & cluster
/// so key rotations don't break chat; falls back to the last known key on error.
async fn negotiate_pusher_url(http: &reqwest::Client, channel_id: Option<u64>) -> String {
    if let Some(id) = channel_id {
        let client_id = format!(
            "{:08x}-{:04x}-4{:03x}-8{:03x}-{:012x}",
            fastrand::u32(..),
            fastrand::u16(..),
            fastrand::u16(..) & 0x0fff,
            fastrand::u16(..) & 0x0fff,
            fastrand::u64(..) & 0xffff_ffff_ffff
        );
        let body = json!({
            "client": { "id": client_id, "type": "web" },
            "capabilities": { "accepted_providers": [{ "provider": "pusher" }] }
        });
        let url = format!("https://web.kick.com/api/v1/realtime/channels/{id}/chat/connection");
        if let Ok(res) = http
            .post(&url)
            .header("Accept", "application/json")
            .header("Origin", "https://kick.com")
            .header("Referer", "https://kick.com/")
            .json(&body)
            .send()
            .await
        {
            if let Ok(json) = res.json::<Value>().await {
                if let Some(conn) = json["data"]["connections"]
                    .as_array()
                    .and_then(|arr| arr.iter().find(|c| c["provider"] == "pusher"))
                {
                    if let (Some(key), Some(cluster)) = (
                        conn["credentials"]["app_key"].as_str(),
                        conn["credentials"]["cluster"].as_str(),
                    ) {
                        return pusher_url(cluster, key);
                    }
                }
            }
        }
    }
    pusher_url(DEFAULT_PUSHER_CLUSTER, DEFAULT_PUSHER_KEY)
}

async fn session(ctx: &Ctx, ws_url: &str, chatroom_id: u64, sub_badges: &[(u64, String)]) -> anyhow::Result<()> {
    let (ws, _) = tokio_tungstenite::connect_async(ws_url).await?;
    let (mut tx, mut rx) = ws.split();
    while let Some(frame) = rx.next().await {
        let text = match frame? {
            Message::Text(t) => t.to_string(),
            Message::Close(_) => return Ok(()),
            _ => continue,
        };
        let Ok(packet) = serde_json::from_str::<Value>(&text) else { continue };
        // Pusher double-encodes event payloads as a JSON string.
        let data = match &packet["data"] {
            Value::String(s) => serde_json::from_str(s).unwrap_or(Value::Null),
            other => other.clone(),
        };
        match packet["event"].as_str().unwrap_or("") {
            "pusher:connection_established" => {
                let sub = json!({ "event": "pusher:subscribe", "data": { "auth": "", "channel": format!("chatrooms.{chatroom_id}.v2") } });
                tx.send(Message::text(sub.to_string())).await?;
            }
            "pusher_internal:subscription_succeeded" => {
                ctx.hub.set_state(P, ConnState::Connected, "");
                ctx.hub.announce_connected(P);
            }
            "pusher:ping" => tx.send(Message::text(json!({ "event": "pusher:pong", "data": {} }).to_string())).await?,
            "pusher:error" => println!("Kick chat error: {data}"),
            event => handle_event(ctx, event, &data, sub_badges),
        }
    }
    Ok(())
}

pub fn handle_event(ctx: &Ctx, event: &str, data: &Value, sub_badges: &[(u64, String)]) {
    let act = |kind: &'static str, text: String| ctx.hub.activity(Activity { platform: P.name(), kind, text });
    let s = |v: &Value| match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    };
    match event {
        "App\\Events\\ChatMessageEvent" => ctx.hub.chat(ChatMessage {
            platform: P.name(),
            author: escape(&s(&data["sender"]["username"])),
            message: format_message(data["content"].as_str().unwrap_or(""), &ctx.emotes),
            color: data["sender"]["identity"]["color"].as_str().unwrap_or(P.brand_color()).to_string(),
            badges: parse_badges(&data["sender"]["identity"]["badges"], sub_badges),
        }),
        "App\\Events\\SubscriptionEvent" => {
            let months = data["months"].as_u64().unwrap_or(1);
            let name = s(&data["username"]);
            if months > 1 {
                act("resub", format!("{name} resubscribed for {months} months!"));
            } else {
                act("sub", format!("{name} just subscribed!"));
            }
        }
        "App\\Events\\GiftedSubscriptionsEvent" => {
            let count = data["gifted_usernames"].as_array().map(Vec::len).unwrap_or(0).max(1);
            act("gift", format!("{} gifted {count} sub{}!", s(&data["gifter_username"]), if count == 1 { "" } else { "s" }));
        }
        "App\\Events\\StreamHostEvent" => {
            act("host", format!("{} is hosting with {} viewers!", s(&data["host_username"]), s(&data["number_viewers"])));
        }
        _ => {}
    }
}

/// Parses Kick `sender.identity.badges` into normalized badges.
pub fn parse_badges(raw: &Value, sub_badges: &[(u64, String)]) -> Vec<Badge> {
    let mut out = Vec::new();
    for b in raw.as_array().into_iter().flatten() {
        if b["active"].as_bool() == Some(false) {
            continue;
        }
        let kind_str = b["type"].as_str().unwrap_or("");
        let text = b["text"].as_str().unwrap_or("");
        let count = b["count"].as_u64();
        let (kind, default_title, image) = match kind_str {
            "broadcaster" => ("broadcaster", "Broadcaster", None),
            "moderator" => ("moderator", "Moderator", None),
            "vip" => ("vip", "VIP", None),
            "founder" => ("founder", "Founder", None),
            "og" => ("og", "OG", None),
            "verified" => ("verified", "Verified", None),
            "staff" => ("staff", "Staff", None),
            "sub_gifter" | "sub_gifter_top" => ("gifter", "Sub Gifter", None),
            "subscriber" => {
                let months = count.unwrap_or(1);
                let img = sub_badges.iter().rev().find(|(m, _)| *m <= months).map(|(_, url)| url.clone());
                ("subscriber", "Subscriber", img)
            }
            _ => continue,
        };
        let title = if !text.is_empty() {
            match (kind_str, count) {
                ("subscriber", Some(m)) if m > 1 => format!("{text} ({m} months)"),
                ("sub_gifter", Some(c)) if c > 0 => format!("{text} ({c})"),
                _ => text.to_string(),
            }
        } else {
            default_title.to_string()
        };
        out.push(Badge { kind: kind.into(), title, image });
    }
    out
}

/// Kick emotes arrive inline as `[emote:12345:NAME]`.
pub fn format_message(content: &str, emotes: &Emotes) -> String {
    let mut html = String::new();
    let mut rest = content;
    while let Some(start) = rest.find("[emote:") {
        let after = &rest[start..];
        let Some(end) = after.find(']') else { break };
        let inner = &after["[emote:".len()..end];
        match inner.split_once(':') {
            Some((id, name)) if !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()) => {
                html.push_str(&emotes.parse(&rest[..start]));
                html.push_str(&format!(r#"<img src="https://files.kick.com/emotes/{id}/fullsize" class="emote" alt="{}">"#, escape(name)));
            }
            _ => html.push_str(&emotes.parse(&rest[..start + end + 1])),
        }
        rest = &after[end + 1..];
    }
    html.push_str(&emotes.parse(rest));
    html
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_input() {
        assert_eq!(normalize("https://kick.com/SomeStreamer?x=1"), "somestreamer");
        assert_eq!(normalize("@Foo"), "foo");
    }

    #[test]
    fn formats_emotes() {
        let e = Emotes::default();
        assert_eq!(
            format_message("gg [emote:37226:KEKW] <3", &e),
            r#"gg <img src="https://files.kick.com/emotes/37226/fullsize" class="emote" alt="KEKW"> &lt;3"#
        );
        assert_eq!(format_message("[emote:x:bad] ok", &e), "[emote:x:bad] ok");
    }

    #[test]
    fn parses_kick_badges_and_sub_images() {
        let raw = json!([
            { "type": "moderator", "text": "Moderator", "active": true },
            { "type": "subscriber", "text": "Subscriber", "count": 4, "active": true },
            { "type": "vip", "text": "VIP", "active": false }
        ]);
        let sub_badges = vec![(1, "https://kick/1m.png".into()), (3, "https://kick/3m.png".into()), (6, "https://kick/6m.png".into())];
        let badges = parse_badges(&raw, &sub_badges);
        assert_eq!(badges.len(), 2);
        assert_eq!(badges[0].kind, "moderator");
        assert_eq!(badges[1].kind, "subscriber");
        assert_eq!(badges[1].title, "Subscriber (4 months)");
        assert_eq!(badges[1].image.as_deref(), Some("https://kick/3m.png"));
    }
}
