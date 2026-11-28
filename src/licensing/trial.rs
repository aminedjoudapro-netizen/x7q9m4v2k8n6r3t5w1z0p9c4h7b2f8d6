//! The publisher's signed, offline campaign grants exactly one local selection.
//! No client-side signing key, checkout response or unsigned input can grant a plan.
#[cfg(test)]
#[path = "trial/tests_from_module.rs"]
mod tests;
use super::*;
use crate::account::{Protection, protect};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

const POLICY_KEY: &str = "PWU5zV0YZ6uhMcMrVgGKs9yMUjbYJAmXFniDtnQtpq8";
const VOUCHER: &str = include_str!("../../commercial/trial-authorization.txt");
const CAMPAIGN_NAME: &str = "desktop-discovery-1";
const OPTIONS: [&str; 2] = ["optimization.snapshot", "monitoring.session"];
const DURATION: i64 = 1800;
const LEDGER: &str = "discovery-state.dpapi";
const SPENT: &str = "discovery-redeemed";
pub(super) const OWNER_RECEIPT: &str = "owner-trial.lic";
const LIMIT: usize = 8192;
const UNAVAILABLE: &str = "trial_unavailable";

struct Campaign {
    opens: i64,
    closes: i64,
}
static CAMPAIGN: LazyLock<Result<Campaign>> = LazyLock::new(|| campaign(VOUCHER, POLICY_KEY));

fn campaign(token: &str, key: &str) -> Result<Campaign> {
    let data = verified_payload(token, "SWTC1", &decode_key(key)?)?;
    if data["campaign"] != CAMPAIGN_NAME
        || data["durationSeconds"] != DURATION
        || data["choices"] != json!(OPTIONS)
    {
        return Err(UNAVAILABLE.into());
    }
    let opens = expiry(data["notBefore"].as_str().ok_or(UNAVAILABLE)?)?.unix_timestamp();
    let closes = expiry(data["redeemBefore"].as_str().ok_or(UNAVAILABLE)?)?.unix_timestamp();
    if closes <= opens {
        return Err(UNAVAILABLE.into());
    }
    Ok(Campaign { opens, closes })
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Receipt {
    campaign: String,
    device: String,
    feature: String,
    start: i64,
    last_seen: i64,
    closed: bool,
}

fn view(status: &str, feature: Option<&str>, expires: Option<i64>) -> Value {
    let display = expires
        .and_then(|ts| OffsetDateTime::from_unix_timestamp(ts).ok())
        .and_then(|date| canonical_expiry(date).ok());
    let options: &[&str] = if status == "eligible" { &OPTIONS } else { &[] };
    json!({"status": status, "feature": feature, "expires": display,
        "options": options, "durationSeconds": DURATION})
}

fn write_receipt(store: &Store, receipt: &Receipt) -> Result<()> {
    let mut bytes = serde_json::to_vec(receipt).map_err(|_| UNAVAILABLE)?;
    let sealed = protect(&mut bytes, Protection::Seal)?;
    store.replace(LEDGER, &sealed)
}

fn assess(store: &Store, device: &str, plan: &str, now: i64) -> Result<Value> {
    if plan != "Free" {
        return Ok(view("included", None, None));
    }
    if let Some(key) = owner_key() {
        if let Some(bytes) = store.read(OWNER_RECEIPT, TOKEN_LIMIT)? {
            let token = std::str::from_utf8(&bytes).map_err(|_| UNAVAILABLE)?;
            return owner_view(token, device, &key, now);
        }
    }
    let policy = CAMPAIGN.as_ref().map_err(|_| UNAVAILABLE)?;
    let witness = store.read(SPENT, 1)?;
    let Some(mut bytes) = store.read(LEDGER, LIMIT)? else {
        if witness.is_some() {
            return Ok(view("used", None, None));
        }
        let eligible = now >= policy.opens
            && now
                .checked_add(DURATION)
                .is_some_and(|end| end <= policy.closes);
        return Ok(view(
            if eligible { "eligible" } else { "unavailable" },
            None,
            None,
        ));
    };
    if witness.as_deref() != Some(b"1") || bytes.len() > LIMIT {
        return Err(UNAVAILABLE.into());
    }
    let clear = protect(&mut bytes, Protection::Open)?;
    let mut receipt: Receipt = serde_json::from_slice(&clear).map_err(|_| UNAVAILABLE)?;
    let end = receipt.start.checked_add(DURATION).ok_or(UNAVAILABLE)?;
    if receipt.device != device
        || receipt.campaign != CAMPAIGN_NAME
        || !OPTIONS.contains(&receipt.feature.as_str())
        || receipt.start < policy.opens
        || end > policy.closes
        || receipt.last_seen < receipt.start
    {
        return Err(UNAVAILABLE.into());
    }

    // A clock rollback beyond two seconds or observed expiration closes the receipt permanently.
    // Throttle DPAPI writes during one-second sampling to one checkpoint per minute.
    if !receipt.closed {
        if now >= end || now < receipt.start || now.saturating_add(2) < receipt.last_seen {
            receipt.closed = true;
            write_receipt(store, &receipt)?;
        } else if now.saturating_sub(receipt.last_seen) >= 60 {
            receipt.last_seen = now;
            write_receipt(store, &receipt)?;
        }
    }
    Ok(view(
        if receipt.closed { "expired" } else { "active" },
        Some(&receipt.feature),
        Some(end),
    ))
}

pub(super) fn status(store: &Store, device: &str, plan: &str, now: OffsetDateTime) -> Value {
    assess(store, device, plan, now.unix_timestamp())
        .unwrap_or_else(|_| view("unavailable", None, None))
}

fn start_at(store: &Store, device: &str, plan: &str, feature: &str, now: i64) -> Result<Value> {
    if !OPTIONS.contains(&feature) {
        return Err("trial_invalid_feature".into());
    }
    let state = assess(store, device, plan, now)?;
    if state["status"] != "eligible" {
        return Err("trial_ineligible".into());
    }
    let receipt = Receipt {
        campaign: CAMPAIGN_NAME.into(),
        device: device.into(),
        feature: feature.into(),
        start: now,
        last_seen: now,
        closed: false,
    };
    // A crash after this first durable write leaves the trial spent, without granting free access.
    store.replace(SPENT, b"1")?;
    write_receipt(store, &receipt)?;
    Ok(view("active", Some(feature), Some(now + DURATION)))
}

pub fn start_trial(dir: &Path, requested: &str) -> Result<Value> {
    let now = OffsetDateTime::now_utc();
    let store = Store::open(dir)?;
    let device = store.device()?;
    let plan = store
        .current(&trusted_key()?, &device, now)?
        .map_or("Free", |c| c.plan);
    start_at(&store, &device, plan, requested, now.unix_timestamp())
}

/// Absolute 30-minute staging simulation, signed for one installation. Past expiry is intentional.
pub fn owner_trial_message(device: &str, feature: &str, expires: &str) -> Result<String> {
    if !valid_device(device) || !OPTIONS.contains(&feature) {
        return Err(INVALID.into());
    }
    let data =
        json!({"deviceId":device,"feature":feature,"expires":canonical_expiry(expiry(expires)?)?});
    let payload = serde_json::to_vec(&data).map_err(|_| INVALID)?;
    Ok(format!("SWOT1.{}", URL_SAFE_NO_PAD.encode(payload)))
}

fn owner_view(token: &str, device: &str, key: &[u8], now: i64) -> Result<Value> {
    let data = verified_payload(token, "SWOT1", key)?;
    if data["deviceId"] != device {
        return Err(OTHER_DEVICE.into());
    }
    let feature = data["feature"]
        .as_str()
        .filter(|v| OPTIONS.contains(v))
        .ok_or(INVALID)?;
    let end = expiry(data["expires"].as_str().ok_or(INVALID)?)?.unix_timestamp();
    let status = if now >= end {
        "expired"
    } else if now >= end - DURATION {
        "active"
    } else {
        "unavailable"
    };
    Ok(view(status, Some(feature), Some(end)))
}

pub(super) fn install_owner(store: &Store, token: &str, device: &str, key: &[u8]) -> Result<()> {
    owner_view(
        token,
        device,
        key,
        OffsetDateTime::now_utc().unix_timestamp(),
    )?;
    store.replace(OWNER_RECEIPT, token.as_bytes())
}
