#![no_std]
#![no_main]

extern crate alloc;

#[macro_use]
mod host;
mod bgm;
mod equipment;
mod gather;
mod ground_hold;
mod gu;
mod hunter_interaction;
mod item;
mod monster;
mod monster_ailments;
mod monster_native;
mod monster_rewards;
mod quest;
mod registry;
mod save;
mod shortcuts;
mod species;
mod stage;
mod terrain;
mod town;
mod weapon;
mod world_contact;

#[unsafe(no_mangle)]
unsafe extern "C" fn gu_start(base: u32, services: *const host::Services) -> u32 {
    unsafe { host::init(services) };
    gu_bindings::memory::set_text(base);
    if !gu_bindings::service::on_game_thread() || !weapon::install(base) {
        return 1;
    }
    equipment::install_inventory(base);
    save::install(base);
    world_contact::install(base);
    ground_hold::install(base);
    hunter_interaction::install();
    bgm::install();
    gather::install();
    monster::install(base);
    monster_rewards::install();
    quest::install();
    stage::install();
    species::install();
    item::install(base);
    equipment::install(base);
    unsafe { gu_bindings::scene::publish() };
    0
}

#[unsafe(no_mangle)]
unsafe extern "C" fn gu_apply(data: *const u8, len: usize, owner: u32, module: usize) -> u32 {
    if data.is_null() || !(1..=1_048_576).contains(&len) || !gu_bindings::service::on_game_thread() {
        return 1;
    }
    let bytes = unsafe { core::slice::from_raw_parts(data, len) };
    let result = if module == 0 {
        registry::apply(bytes, owner)
    } else {
        unsafe { weapon::style::module::apply(bytes, module) }
    };
    match result {
        Ok(()) => 0,
        Err(err) => {
            host::reject(&err);
            2
        }
    }
}

use core::sync::atomic::{AtomicBool, Ordering};
static MIXED: AtomicBool = AtomicBool::new(false);
fn compatibility() -> bool {
    MIXED.load(Ordering::Relaxed)
}

#[unsafe(no_mangle)]
unsafe extern "C" fn gu_compat(commit: u32) -> u32 {
    if !unsafe { gu_bindings::service::legacy_services(commit != 0, &[]) } {
        return 1;
    }
    if commit == 0 {
        shortcuts::install(gu_bindings::memory::text());
        item::scan_romfs();
        monster_rewards::scan_romfs();
        equipment::scan_romfs();
        quest::scan_romfs();
    } else {
        MIXED.store(true, Ordering::Relaxed);
    }
    0
}

// Host-side optional equipment catalog (rm_native_equipment_catalog_v1).
// Rows describe only registered independent content weapons. Names are
// UTF-8, NUL-terminated and truncated to fit the fixed row. The host passes
// a guest pointer to the row buffer; index >= count only returns the count.
#[repr(C)]
struct EquipmentRow {
    id: u32,
    weapon: u32,
    style: u32,
    max_level: u32,
    upgrade: u32,
    name: [u8; 96],
    weapon_name: [u8; 64],
}

fn fill_equipment_row(
    out: &mut EquipmentRow,
    id: u32,
    weapon: u32,
    style: u32,
    max_level: u32,
    upgrade: u32,
    name: &[u8],
    weapon_name: &[u8],
) {
    out.id = id;
    out.weapon = weapon;
    out.style = style;
    out.max_level = max_level;
    out.upgrade = upgrade;
    out.name = [0; 96];
    out.weapon_name = [0; 64];
    let n = name.len().min(95);
    out.name[..n].copy_from_slice(&name[..n]);
    let w = weapon_name.len().min(63);
    out.weapon_name[..w].copy_from_slice(&weapon_name[..w]);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn gu_equipment_catalog(index: u32, out: *mut EquipmentRow) -> u32 {
    if index == u32::MAX {
        // Current local hunter's equipped independent content weapon. The
        // normal inventory row and the player's member-data record cannot
        // identify these: the host resolves the real ID through its cEquip
        // record table (the same path smithy/status UI uses).
        let Some(current) = (unsafe { crate::weapon::inventory::equipment_current() }) else {
            return 0;
        };
        if !out.is_null() {
            let mut value = EquipmentRow {
                id: 0,
                weapon: 0,
                style: 0,
                max_level: 0,
                upgrade: 0,
                name: [0; 96],
                weapon_name: [0; 64],
            };
            fill_equipment_row(
                &mut value,
                u32::from(current.id),
                u32::from(current.weapon),
                current.style,
                u32::from(current.max_level),
                u32::from(current.upgrade),
                current.name.to_bytes(),
                current.weapon_name.to_bytes(),
            );
            unsafe { out.write(value) };
        }
        return 1;
    }
    let rows = weapon::inventory::equipment_catalog();
    if !out.is_null() && (index as usize) < rows.len() {
        let row = &rows[index as usize];
        let mut value = EquipmentRow {
            id: 0,
            weapon: 0,
            style: 0,
            max_level: 0,
            upgrade: 0,
            name: [0; 96],
            weapon_name: [0; 64],
        };
        fill_equipment_row(
            &mut value,
            u32::from(row.id),
            u32::from(row.weapon),
            row.style,
            u32::from(row.max_level),
            0,
            row.name.to_bytes(),
            row.weapon_name.to_bytes(),
        );
        unsafe { out.write(value) };
    }
    rows.len() as u32
}
