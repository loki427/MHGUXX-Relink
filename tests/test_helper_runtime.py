#!/usr/bin/env python3
"""Generic offline-helper contract guard (no game files or host binary required)."""
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]


def source(relative: str) -> str:
    return (ROOT / relative).read_text(encoding="utf-8")


checks = 0


def require(condition: bool, message: str) -> None:
    global checks
    checks += 1
    if not condition:
        raise AssertionError(message)


party = source("runtime/gu/src/weapon/party.rs")
equipment = source("runtime/gu/src/weapon/quest_equipment.rs")
custom = source("runtime/gu/src/weapon/style/custom.rs")
inventory = source("runtime/gu/src/weapon/inventory.rs")
native_header = source("runtime/mod_native.h")
runtime_mod = source("runtime/runtime_mod.c")
helper_sources = {
    "runtime/gu/src/weapon/party.rs": party,
    "runtime/gu/src/weapon/quest_equipment.rs": equipment,
    "runtime/gu/src/weapon/style/custom.rs": custom,
    "runtime/gu/src/weapon/inventory.rs": inventory,
    "runtime/mod_native.h": native_header,
}

# The compatibility path is driven by registrations and live game data, never
# by a public mod id, a private file or a known equipment id.
forbidden = ("accel-axe-official", "counter-support-rm", "accel_axe_official", "counter_support_rm")
for name, text in helper_sources.items():
    for needle in forbidden:
        require(needle not in text, f"{name}: helper code depends on {needle!r}")

sample_ids = ("4609", "4610", "4611", "4613", "4865", "4866", "4867")
for name in (
    "runtime/gu/src/weapon/party.rs",
    "runtime/gu/src/weapon/quest_equipment.rs",
    "runtime/gu/src/weapon/style/custom.rs",
    "runtime/gu/src/weapon/inventory.rs",
):
    text = source(name)
    for needle in sample_ids:
        require(needle not in text, f"{name}: hard-coded sample equipment id {needle}")

require("Role::Assist" in party and "assist_plan" in party, "helper plan is selected by role")
require("weapon.definition.entry" in party and "entry.kind.is_none()" in party,
        "helper eligibility comes from a registered independent content definition")
require("inventory::definition(id)" in equipment and "helper_weapon(source)" in equipment,
        "helper equipment resolves its live id through the inventory registry")
require("is_local_slot(slot)" in equipment and "crate::gu::online()" in equipment,
        "helper adoption excludes the local slot and online quests")
require("BTreeMap<u32, Battle>" in custom and "update_battle(actor" in custom,
        "custom style state is isolated per actor")
require("assist_hit_art_gauge" in custom and "on_damage: Some(assist_hit_art_gauge)" in custom,
        "custom hits feed the helper art gauge")
require("equipment_catalog()" in inventory and "sort_by_key(|row| (row.weapon, row.id))" in inventory,
        "catalog enumerates all registered independent weapons in a stable order")
require("RM_EQUIPMENT_CATALOG_V1" in native_header and "RmEquipmentCatalogV1" in native_header,
        "optional catalog ABI is declared in the native header")
require("rm_native_equipment_catalog_v1" in runtime_mod, "optional catalog export is implemented")
start = runtime_mod.index("RM_NATIVE_EXPORT int rm_native_equipment_catalog_v1")
end = runtime_mod.find("RM_NATIVE_EXPORT", start + 1)
export_block = runtime_mod[start:end]
for needle in sample_ids:
    require(needle not in export_block, f"catalog export hard-codes sample equipment id {needle}")
require("row->op == RM_EQUIPMENT_COUNT" in export_block and
        "row->op == RM_EQUIPMENT_PLAYER" in export_block and
        "row->op == RM_EQUIPMENT_AT" in export_block,
        "catalog export handles count, player and indexed queries")
require("row->version != RM_EQUIPMENT_CATALOG_V1" in export_block and
        "row->size != sizeof *row" in export_block,
        "catalog export rejects a mismatched ABI")

print(f"helper-runtime: {checks} contract checks OK")
