# 离线帮手与独立内容装备的通用宿主支持

## 范围

本改动把“离线队友模组 + 独立内容装备模组”的连接做成宿主通用路径。典型组合是爆速斧
`accel-axe-official` 与助战猎人 `counter-support-rm`，但兼容代码不读取这两个模组的名称、私有文件或
固定装备 ID；任何满足[通用规则](../RUNTIME-MODS-HELPERS.md)的队友/内容模组都走同一路径。

代码落在 `d7e319de82de897991eb69fe9ad1c63c2d7bef38` 之上。12 个被改动的 GU/Rust/头文件与该实验
宿主源码逐字节相同；`runtime/runtime_mod.c` 仅按最新基线重新定位新增的导出函数和头文件包含。实验
宿主基于 `5438a0751f5f7bf9fb312e6d3031381c6d92edf8` 构建并完成下列实机测试。

## 离线检查

| 检查 | 结果 |
| --- | --- |
| `python tests/test_helper_runtime.py` | `helper-runtime: 66 contract checks OK`；检查通用路径不含公开模组名和示例装备 ID，并核对角色、装备解析、按 actor 状态、可选导出与字段 |
| `python tools/check_host_symbols.py build/mhguxx-relink.exe` | `23/23 COFF symbols + 74/74 exports OK`；新增的 `rm_native_equipment_catalog_v1` 已包含在守卫列表 |
| `make test-native-abi` | 通过；`RmEquipmentCatalogV1` 固定为 200 字节，`RmHostApi` v13/v17/v18 仍为 944/992/1016 字节 |
| `make test-helper-runtime` | 通过（与上面的通用性契约检查相同） |
| MSYS2 UCRT64 构建 | `make -j16 ... obj/gu/armv7a-none-eabi/release/relink-gu build/mhguxx-relink.exe`，退出 0；Rust 1.101.0、Clang 23.1.8 |

## 实机结果（GU 1.4.0，隔离配置）

测试使用两块独立内容装备（4613 等级 6 与 4609 等级 7），由现有队友模组创建两个离线帮手：

- 内容模组注册成功：`register_content ... registered (rc=0)`，目录返回 85 行，全部来自运行时注册表。
- 两名帮手均获得内容装备并由 Lua 名单接受；日志记录 `helper init actor=... slot=1/2`，能量按成员独立。
- 帮手成功进入内容风格的多种起手、闪避与狩技动作；狩技槽实际扣除并恢复，镜头保护触发。
- 本地玩家仍使用原有内容风格输入路径；日志中有玩家喷气冲刺转向，未出现玩家输入被覆盖。
- 最终洁净运行日志含 `Runtime Mods: 2 loaded, 0 failed` 和正常退出码 0。

## 未覆盖

- 未在本次整理的 `d7e319de` 基线上重新启动游戏；实机结论来自上述等价源码树的构建。
- 未验证其他队友/内容模组组合、原生武器帮手、联机任务、Android、OHOS。
- 未做存档兼容性变更；本改动不写存档或网络数据。
