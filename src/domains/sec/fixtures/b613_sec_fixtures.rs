//! Batch 613 `sec` fixture preflight — the alderson transcription (Plan 606
//! / Research 611). Source: divergentlabsxyz/alderson @
//! `f305633fec14af2b0315b51bbfb06b68ee7d5e4c` (Apache-2.0). ORIGINAL MODELS
//! ONLY (the transcription law); `mac` is a toy keyed checksum standing in
//! for HMAC-SHA256.
//!
//! `rustc --edition 2024 --test b613_sec_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - R1: unsigned admits a forgery; body-only admits a replay an hour later;
//!   a timestamp header left out of the MAC admits a replay with a refreshed
//!   header; the bound form admits a fresh delivery and rejects all three.
//! - R2': wipe-at-cap re-arms an honest entity's cooldown under a fresh-key
//!   flood; refuse-new and shed-expired keep it; all three stay bounded.

use std::collections::HashMap;

const KEY: u64 = 0x9e37_79b9_7f4a_7c15;
const TOLERANCE_SECS: u64 = 300;

fn mac(key: u64, message: &[u8]) -> u64 {
    message.iter().fold(key, |state, byte| {
        (state ^ u64::from(*byte))
            .wrapping_mul(0x0000_0100_0000_01b3)
            .rotate_left(23)
    })
}

#[derive(Clone)]
struct Delivery {
    body: Vec<u8>,
    timestamp: u64,
    signature: u64,
}

fn bound_message(timestamp: u64, body: &[u8]) -> Vec<u8> {
    let mut message = timestamp.to_string().into_bytes();
    message.push(b'.');
    message.extend_from_slice(body);
    message
}

fn send(body: &[u8], now: u64, bind: bool) -> Delivery {
    let signature = if bind {
        mac(KEY, &bound_message(now, body))
    } else {
        mac(KEY, body)
    };
    Delivery {
        body: body.to_vec(),
        timestamp: now,
        signature,
    }
}

fn fresh(delivery: &Delivery, now: u64) -> bool {
    now.abs_diff(delivery.timestamp) <= TOLERANCE_SECS
}

fn accept_unsigned(_: &Delivery) -> bool {
    true
}

fn accept_body_only(delivery: &Delivery) -> bool {
    mac(KEY, &delivery.body) == delivery.signature
}

fn accept_unbound_timestamp(delivery: &Delivery, now: u64) -> bool {
    fresh(delivery, now) && accept_body_only(delivery)
}

fn accept_bound(delivery: &Delivery, now: u64) -> bool {
    fresh(delivery, now)
        && mac(KEY, &bound_message(delivery.timestamp, &delivery.body)) == delivery.signature
}

#[test]
fn r1_only_the_bound_form_rejects_forgery_and_replay() {
    let sent_at = 1_000_000;
    let later = sent_at + 3_600;
    let forged = Delivery {
        body: b"{\"tier\":\"ok\"}".to_vec(),
        timestamp: later,
        signature: 0,
    };
    let body_only = send(b"{\"tier\":\"block\"}", sent_at, false);
    let refreshed = Delivery {
        timestamp: later,
        ..body_only.clone()
    };

    assert!(accept_unsigned(&forged), "no MAC: forgery admitted");
    assert!(accept_body_only(&body_only), "body-only MAC never expires");
    assert!(
        accept_unbound_timestamp(&refreshed, later),
        "refreshed header admitted"
    );

    let bound = send(b"{\"tier\":\"block\"}", sent_at, true);
    assert!(accept_bound(&bound, sent_at + 5), "fresh delivery admitted");
    assert!(!accept_bound(&bound, later), "stale replay rejected");
    let bound_refreshed = Delivery {
        timestamp: later,
        ..bound
    };
    assert!(
        !accept_bound(&bound_refreshed, later),
        "refreshed header breaks the MAC"
    );
    assert!(!accept_bound(&forged, later), "forgery rejected");
}

const CAP: usize = 64;
const COOLDOWN_SECS: u64 = 600;

#[derive(Clone, Copy)]
enum FullTable {
    Wipe,
    RefuseNew,
    ShedExpired,
}

struct Cooldowns {
    last_alert: HashMap<u64, u64>,
    policy: FullTable,
}

impl Cooldowns {
    /// Returns whether the alert goes out (not suppressed by a cooldown).
    fn admit(&mut self, tenant: u64, now: u64) -> bool {
        if let Some(&at) = self.last_alert.get(&tenant) {
            if now - at < COOLDOWN_SECS {
                return false;
            }
        }
        if self.last_alert.len() >= CAP {
            match self.policy {
                FullTable::Wipe => self.last_alert.clear(),
                FullTable::RefuseNew => {}
                FullTable::ShedExpired => {
                    self.last_alert.retain(|_, at| now - *at < COOLDOWN_SECS);
                }
            }
        }
        if self.last_alert.len() < CAP || self.last_alert.contains_key(&tenant) {
            self.last_alert.insert(tenant, now);
        }
        true
    }
}

fn honest_alert_repeats_after_flood(policy: FullTable) -> bool {
    let mut cooldowns = Cooldowns {
        last_alert: HashMap::new(),
        policy,
    };
    let honest = 0;
    assert!(cooldowns.admit(honest, 1_000));
    assert!(
        !cooldowns.admit(honest, 1_001),
        "the cooldown holds before the flood"
    );
    for minted in 1..=(CAP as u64 * 3) {
        cooldowns.admit(minted, 1_002);
        assert!(
            cooldowns.last_alert.len() <= CAP,
            "bounded under every policy"
        );
    }
    cooldowns.admit(honest, 1_003)
}

#[test]
fn r2_wipe_at_cap_rearms_the_honest_entity() {
    assert!(honest_alert_repeats_after_flood(FullTable::Wipe));
    assert!(!honest_alert_repeats_after_flood(FullTable::RefuseNew));
    assert!(!honest_alert_repeats_after_flood(FullTable::ShedExpired));
}

#[test]
fn r2_expired_entries_free_their_slots() {
    let mut cooldowns = Cooldowns {
        last_alert: HashMap::new(),
        policy: FullTable::ShedExpired,
    };
    for tenant in 0..CAP as u64 {
        cooldowns.admit(tenant, 0);
    }
    cooldowns.admit(9_999, COOLDOWN_SECS);
    assert!(cooldowns.last_alert.contains_key(&9_999));
}
