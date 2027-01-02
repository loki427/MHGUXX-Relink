// Optional host-to-game query used by rm_native_equipment_catalog_v1.
#ifndef MHGU_EQUIPMENT_QUERY_H
#define MHGU_EQUIPMENT_QUERY_H
#include <stdint.h>

// Keep this layout in sync with EquipmentRow in runtime/gu/src/main.rs.
typedef struct GuEquipmentRow {
    uint32_t id;
    uint32_t weapon;
    uint32_t style;
    uint32_t max_level;
    uint32_t upgrade;
    char name[96];
    char weapon_name[64];
} GuEquipmentRow;

struct Cpu;
// index >= count (or out == NULL) only returns the count. Returns 0 when
// the game-side catalog is unavailable.
uint32_t gu_equipment_row(struct Cpu *cpu, uint32_t index, void *out, uint32_t size);
#endif
