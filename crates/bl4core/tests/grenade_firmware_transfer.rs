use bl4core::db::{allowed_pools, pool_part_allowed, Db};
use bl4core::item::{analyze, build_item, Severity};
use bl4core::serial::PartRef;

const HEAVY_GADGET_POOL: u32 = 244;
const HEAVY_GADGET_LEGENDARY_INDEX: u32 = 21;
const FIRMWARE_POOLS: [u32; 6] = [234, 243, 244, 245, 246, 247];

fn legendary_order_grenade(db: &Db) -> bl4core::serial::Serial {
    let category = db.categories.values().find(|c| c.key == "ord_grenade_gadget").unwrap();
    build_item(db, category.id, "comp_05_legendary", 56, 12345).unwrap()
}

#[test]
fn transferred_firmware_from_any_gadget_pool_is_allowed_on_grenades() {
    let db = Db::embedded();
    let base = legendary_order_grenade(&db);

    for pool in FIRMWARE_POOLS {
        let firmware = *db.part_by_key.get(&(pool, "part_firmware_risky_boots".to_string())).unwrap();
        let mut serial = base.clone();
        serial.add_part(firmware);

        let info = analyze(&db, &serial);
        assert!(!info.issues.iter().any(|issue| {
            issue.sev == Severity::Error && issue.msg.contains(&format!("category {pool}"))
        }), "transferred firmware from pool {pool} should be accepted: {:?}", info.issues.iter().map(|i| &i.msg).collect::<Vec<_>>());
    }
}

#[test]
fn cross_pool_firmware_is_limited_to_gadget_kinds_and_firmware_slot() {
    for kind in ["heavy", "grenade", "shield", "repkit", "enhancement", "classmod"] {
        for pool in FIRMWARE_POOLS {
            assert!(pool_part_allowed(kind, pool, "firmware"), "{kind} should accept firmware pool {pool}");
            if !allowed_pools(kind).contains(&pool) {
                assert!(!pool_part_allowed(kind, pool, "inv_comp"), "{kind} should not accept non-firmware from foreign pool {pool}");
            }
        }
    }
    assert!(!pool_part_allowed("weapon", HEAVY_GADGET_POOL, "firmware"));
}

#[test]
fn heavy_pool_rarity_component_is_still_rejected_on_grenades() {
    let db = Db::embedded();
    let mut serial = legendary_order_grenade(&db);
    serial.add_part(PartRef { cat: HEAVY_GADGET_POOL, idx: HEAVY_GADGET_LEGENDARY_INDEX });

    let info = analyze(&db, &serial);
    assert!(info.issues.iter().any(|issue| {
        issue.sev == Severity::Error && issue.msg.contains("category 244")
    }), "non-firmware part from category 244 should remain disallowed");
}
