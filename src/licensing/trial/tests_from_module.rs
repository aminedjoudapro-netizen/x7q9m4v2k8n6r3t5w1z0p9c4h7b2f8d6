
use super::*;
use crate::{
    entitlements,
    licensing::tests::{Fixture, fixture_key},
};
use ring::signature::{Ed25519KeyPair, KeyPair};
use std::sync::{Arc, Barrier};

fn fixture() -> (Fixture, String, i64) {
    let fixture = Fixture::new();
    let store = Store::open(&fixture.0).unwrap();
    let device = store.device().unwrap();
    drop(store);
    (
        fixture,
        device,
        expiry("2028-01-01T00:00:00Z").unwrap().unix_timestamp(),
    )
}

fn signed(message: &str, key: &Ed25519KeyPair) -> String {
    format!(
        "{message}.{}",
        URL_SAFE_NO_PAD.encode(key.sign(message.as_bytes()).as_ref())
    )
}

#[test]
fn signed_campaign_rejects_modified_payload_untrusted_keys_and_other_domains() {
    assert!(campaign(VOUCHER, POLICY_KEY).is_ok());
    assert!(campaign(&VOUCHER.replace("SWTC1", "SWL1"), POLICY_KEY).is_err());
    let modified = VOUCHER.replacen("eyJj", "eyJi", 1);
    assert!(campaign(&modified, POLICY_KEY).is_err());
    assert!(
        campaign(
            VOUCHER,
            &URL_SAFE_NO_PAD.encode(fixture_key().public_key().as_ref())
        )
        .is_err()
    );
}

#[test]
fn public_ipc_enforces_redeemed_choice_without_unlocking_other_actions() {
    let (fixture, _, _) = fixture();
    let dir = &fixture.0;
    for denied in [
        "repairs.dns",
        "optimization.snapshot",
        "monitoring.session",
        "gaming.session",
        "monitoring.background",
        "unknown",
    ] {
        assert_eq!(
            entitlements::require(dir, denied),
            Err("edition_required".into())
        );
    }
    assert!(entitlements::require(dir, "diagnostics.basic").is_ok());
    let denied = entitlements::trial(
        dir,
        &json!({"action":"start","feature":"repairs.dns","edition":"Enterprise"}),
    );
    assert_eq!(denied, Err("trial_invalid_feature".into()));
    let begin = entitlements::trial(
        dir,
        &json!({"action":"start","feature":"optimization.snapshot"}),
    )
    .unwrap();
    assert_eq!(begin["status"], "active");
    assert_eq!(begin["durationSeconds"], 1800);
    assert_eq!(status_at_dir(dir)["plan"], "Free");
    assert!(entitlements::require(dir, "optimization_snapshot").is_ok());
    for forbidden in [
        "monitoring.session",
        "gaming.session",
        "dns_repair",
        "monitoring.background",
    ] {
        assert_eq!(
            entitlements::require(dir, forbidden),
            Err("edition_required".into())
        );
    }
    assert_eq!(
        start_trial(dir, "monitoring.session"),
        Err("trial_ineligible".into())
    );
    assert_eq!(super::super::deactivate(dir).unwrap()["trial"], begin);
    assert!(start_trial(dir, "optimization.snapshot").is_err());
}

fn status_at_dir(dir: &Path) -> Value {
    super::super::status(dir).unwrap()
}

#[test]
fn expiration_and_clock_rollback_are_durable_and_preserve_free_capabilities() {
    for rolled_back in [false, true] {
        let (fixture, device, now) = fixture();
        let store = Store::open(&fixture.0).unwrap();
        assert_eq!(
            assess(&store, &device, "Advanced", now).unwrap()["status"],
            "included"
        );
        start_at(&store, &device, "Free", "monitoring.session", now).unwrap();
        assert_eq!(
            assess(&store, &device, "Free", now + 240).unwrap()["status"],
            "active"
        );
        assert_eq!(
            assess(&store, &device, "Free", now + 1799).unwrap()["status"],
            "active"
        );
        let terminal = if rolled_back { now + 950 } else { now + 1800 };
        assert_eq!(
            assess(&store, &device, "Free", terminal).unwrap()["status"],
            "expired"
        );
        drop(store);
        let reopened = Store::open(&fixture.0).unwrap();
        assert_eq!(
            assess(&reopened, &device, "Free", now + 1).unwrap()["status"],
            "expired"
        );
        assert!(start_at(&reopened, &device, "Free", "optimization.snapshot", now + 1).is_err());
    }
}

#[test]
fn consumed_missing_unreadable_or_wrong_installation_receipts_never_grant() {
    let (fixture, device, now) = fixture();
    let store = Store::open(&fixture.0).unwrap();
    start_at(&store, &device, "Free", "monitoring.session", now).unwrap();
    assert!(assess(&store, &URL_SAFE_NO_PAD.encode([3u8; 16]), "Free", now).is_err());
    store.replace(LEDGER, b"{\"status\":\"active\"}").unwrap();
    assert!(assess(&store, &device, "Free", now).is_err());
    discard(&fixture.0.join(LEDGER)).unwrap();
    assert_eq!(
        assess(&store, &device, "Free", now).unwrap()["status"],
        "used"
    );
    assert!(start_at(&store, &device, "Free", "monitoring.session", now).is_err());
}

#[test]
fn racing_choices_commit_only_one_selection() {
    let (fixture, _, _) = fixture();
    let barrier = Arc::new(Barrier::new(2));
    std::thread::scope(|scope| {
        let threads = OPTIONS.map(|feature| {
            let barrier = barrier.clone();
            let dir = &fixture.0;
            scope.spawn(move || {
                barrier.wait();
                start_trial(dir, feature)
            })
        });
        let results = threads.map(|thread| thread.join().unwrap());
        assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
        let committed = results.into_iter().find_map(Result::ok).unwrap();
        assert_eq!(status_at_dir(&fixture.0)["trial"], committed);
    });
}

#[test]
fn renewals_upgrades_downgrades_expiry_and_all_seven_owner_offers() {
    let (fixture, device, unix) = fixture();
    let now = OffsetDateTime::from_unix_timestamp(unix).unwrap();
    let commerce = fixture_key();
    let owner = fixture_key();
    let commercial = commerce.public_key().as_ref();
    let owner_key = owner.public_key().as_ref();
    for plan in [
        "Enterprise",
        "Free",
        "Standard",
        "Advanced",
        "Professional",
        "Business Standard",
        "Business Premium",
        "Enterprise",
    ] {
        let msg = owner_message(&device, plan, "2099-01-01T00:00:00Z").unwrap();
        let token = signed(&msg, &owner);
        let claims = verify_edition(&token, commercial, Some(owner_key), &device, now).unwrap();
        assert!(claims.owner);
        assert_eq!(claims.plan, plan);
        assert!(verify_edition(&token, commercial, None, &device, now).is_err());
        assert!(verify_edition(&token, commercial, Some(commercial), &device, now).is_err());
        assert!(
            verify_edition(
                &signed(&msg, &commerce),
                commercial,
                Some(owner_key),
                &device,
                now
            )
            .is_err()
        );
    }
    let expired = signed(
        &owner_message(&device, "Standard", "2027-12-31T23:59:59Z").unwrap(),
        &owner,
    );
    assert_eq!(
        verify_edition(&expired, commercial, Some(owner_key), &device, now)
            .err()
            .unwrap(),
        EXPIRED
    );
    let dir = &fixture.0;
    for (plan, end) in [
        ("Standard", "2097-01-01T00:00:00Z"),
        ("Standard", "2098-01-01T00:00:00Z"),
        ("Enterprise", "2099-01-01T00:00:00Z"),
        ("Standard", "2099-01-01T00:00:00Z"),
    ] {
        let token = signed(&signing_message(&device, plan, end).unwrap(), &commerce);
        let result = activate_with(dir, &token, commercial, now).unwrap();
        assert_eq!(result["plan"], plan);
        assert_eq!(result["expires"], end);
        assert_eq!(result["source"], "license");
        assert_eq!(result["trial"]["status"], "included");
    }
}

#[test]
fn staging_trial_is_device_bound_absolute_and_separate_from_public_trial_and_sales() {
    let (fixture, device, now) = fixture();
    let key = fixture_key();
    let public = key.public_key().as_ref();
    let token = signed(
        &owner_trial_message(&device, "monitoring.session", "2028-01-01T00:30:00Z").unwrap(),
        &key,
    );
    assert_eq!(
        owner_view(&token, &device, public, now - 1).unwrap()["status"],
        "unavailable"
    );
    assert_eq!(
        owner_view(&token, &device, public, now).unwrap()["status"],
        "active"
    );
    assert_eq!(
        owner_view(&token, &device, public, now + 1800).unwrap()["status"],
        "expired"
    );
    assert!(owner_view(&token, &URL_SAFE_NO_PAD.encode([0u8; 16]), public, now).is_err());
    assert!(owner_view(&token, &device, fixture_key().public_key().as_ref(), now).is_err());
    assert!(
        verify_edition(
            &token,
            public,
            None,
            &device,
            OffsetDateTime::from_unix_timestamp(now).unwrap()
        )
        .is_err()
    );
    assert!(owner_trial_message(&device, "repairs.dns", "2028-01-01T00:30:00Z").is_err());
    let store = Store::open(&fixture.0).unwrap();
    install_owner(&store, &token, &device, public).unwrap();
    assert!(store.read(LEDGER, LIMIT).unwrap().is_none());
    assert!(store.read(LICENCE, TOKEN_LIMIT).unwrap().is_none());
}
