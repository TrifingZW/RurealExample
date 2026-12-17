# RurealExample 使用经历与当前状态

> 更新日期：2026-12-17  
> 项目：`D:/UnrealProjects/RurealExample`  
> 引擎：Unreal Engine 5.8.4（`5.8.4-58902052+++UE5+Release-5.8`，Win64 / x64 / Development）  
> Rureal 子模块：`Plugins/Rureal`（`https://github.com/TrifingZW/Rureal.git`）  
> 脚本模块：`Rust/my-module`（`my-module 0.1.0`，`abi=6`，`capabilities=0x7ff`）

## 1. 项目定位

RurealExample 是用于调试和验证 Rureal 的载体工程。Rureal 是面向 Unreal Engine 5 的 Rust 脚本方案，能力基线参考 UnrealSharp，API 设计参考 gdext。

当前目标不是做完整业务，而是以真实使用者的视角，把 Rureal 的能力逐层放进编辑器、Blueprint、PIE 和 GC 生命周期中验证，并把遇到的体验问题与缺陷反馈回插件本身。

## 2. 当前状态总览

两个仓库工作区当前均干净，所有已完成的验证代码与插件修复均已提交。

| 能力 | 状态 | 说明 |
|---|---|---|
| 热重载与模块加载 | 已验证 | `my-module` 可加载、卸载、重载 |
| 动态创建 Rust 脚本类型 | 已验证 | 脚本类注册、`BP_NewRustActor` 派生使用 |
| 编辑器属性与 Blueprint 函数调用 | 已验证 | `Counter`、`Label` 等属性与 `AddToCounter` 等函数 |
| Actor 生命周期 | 已验证 | `begin_play`、`tick`、`end_play` 与 `EEndPlayReason` |
| 引擎反射调用 | 已验证 | `get_actor_label`、`get_actor_location`、属性读写 |
| 默认组件与组件查询 | 已验证 | 声明 `Anchor` 场景组件，按名称/类路径查询一致 |
| 生成结构体对齐 | 已验证 | `layouts_ok=true`，无 alignment mismatch |
| 脚手架默认依赖 | 已验证 | 新模块/插件模板默认包含 `rureal-engine` |
| 对象引用与所有权 | 已验证 | 强/弱引用、GC 回收、软类/软对象、销毁、Drop |
| 删除监听器清理 | 已修复并验证 | 解决 UE 5.8 清零序列号导致的悬空引用崩溃 |
| Rust 测试并行稳定性 | 已修复并验证 | `rureal-core` 测试共享缓存统计串行化 |
| 枚举/结构体/委托反射 | 已验证 | Blueprint 编译、属性默认值和委托绑定均已通过 PIE 验证；修复了覆盖函数 metadata 继承与委托签名命名，详见阶段 7 |
| 接口双向调用 | 已验证 | `IProbeRustContract` / `IProbeBlueprintContract`：Blueprint 调用 Rust、Rust 通过 `UInterface::call` 调用 Blueprint 均通过 |
| 生命周期取消与异步任务 | 已验证 | `end_play` 显式取消计时器、世界清理回收孤儿计时器、PIE 停止后 `spawn` + `sleep` 不恢复执行 |
| 静态变量 | 已验证 | `GameStaticVar` 跨 PIE 递增保留；`WorldStaticVar` 每次 PIE 重置并由世界清理回收 |
| 容器与结构体属性 | 已验证 | `RsArray<EActorMode>`、`RsMap<String, i32>` 函数入参/返回；`Probe History`（`RsArray<FProbeStats>`）Class Defaults 编辑与回读通过 |
| 世界子系统 | 已验证 | `UProbeWorldSubsystem` 生命周期日志与 Rust `world_subsystem` 查询通过 |
| 委托 Class Defaults 清理 | 已修复并验证 | 移除脚本委托属性的 `Edit` 标记，Class Defaults 不再出现无意义的 `On Probe Signal = 0` 行 |

## 3. 经历任务时间线

### 阶段 0：已有基础验证

在本次连续改进前，工程已经验证过：

- Rust 模块热重载与重载后类注册；
- 从 Rust 动态注册脚本类，并由 Blueprint 继承（`BP_NewRustActor` → `ANewRustActor`）；
- 编辑器参数（`Counter`、`Label`）在 Rust 侧可见；
- Blueprint 调用 Rust 的 `AddToCounter` 等函数；
- Actor 生命周期：`begin_play`、`tick`、`end_play`，以及 `EEndPlayReason::RemovedFromWorld` / `EndPlayInEditor`。

### 阶段 1：引擎调用与默认组件

在 `Rust/my-module/src/new_rust_actor.rs` 中扩展 `ANewRustActor`：

- `Cargo.toml` 增加 `rureal-engine` 依赖；
- `#[uclass]` 声明默认场景组件 `components = { Anchor: "/Script/Engine.SceneComponent" }`；
- `begin_play` 中：
  - `AActor::from_object` 建立类型化引擎视图；
  - 调用 `rureal_engine::assert_layouts()`；
  - 调用 `get_actor_label`、`has_authority`、`get_actor_location`；
  - 通过 `actor_component_by_name` 与 `actor_component_by_class` 查询 `Anchor`；
  - 使用 `USceneComponent` 调用 `get_world_location`；
  - 通过生成访问器完成 `CustomTimeDilation` 1 → 1.5 → 1 属性往返。

**发现的缺陷：** 9 个 CoreUObject 镜像结构体在生成 Rust 侧使用自然对齐，而引擎要求更高对齐，`assert_layouts()` 报错并返回 `false`：

- `FColor`：Rust 1，引擎 4；
- `FMatrix`、`FMatrix44f`、`FPlane`、`FPlane4f`、`FQuat`、`FQuat4f`、`FVector4`、`FVector4f`：Rust 8/4，引擎 16。

### 阶段 2：结构体对齐修复与脚手架默认依赖

插件改动：

- `Source/RurealGlue/Exporter/ReflectionExporter.cs`
  - 增加 `MirroredStructAlignments` 表，在反射 JSON 中写出 `alignment` 字段；
- `rureal-codegen`
  - 解析可选 `alignment` 字段并校验为正的 2 的幂；
  - 生成结构体时输出 `#[repr(C, align(N))]`；
  - 补充解析、渲染与生成的编译回归测试；
- `xtask scaffold`、`Templates/Blank`、`Templates/RustOnly`
  - 新模块与插件模板默认生成 `rureal-engine` 依赖；
  - 更新脚手架测试断言。

UBT 重建后验证：

- `CoreUObject.rureal.json` 中 9 个结构体带有 `alignment`；
- 生成的绑定中出现 8 个 `#[repr(C, align(16))]` 与 1 个 `#[repr(C, align(4))]`；
- PIE 日志 `layouts_ok=true`，对齐错误消失。

### 阶段 3：对象引用与所有权验证（`ObjectRefProbe`）

新增 `Rust/my-module/src/object_ref_probe.rs`，并接入 `ANewRustActor` 的 `begin_play`、`tick`、`end_play`：

- 使用 `UClass::<marker::AActor>::spawn_actor` 生成 Actor；
- 用 `.into_owned()` 获得 `StrongObjectPtr`，并保留对应 `WeakObjectPtr`；
- 创建临时 `UDataTable`（`RurealOwnershipProbe`）测试强引用跨 GC 保活与释放后回收；
- 调用 `SystemLibrary::collect_garbage()` 请求 GC；
- tick #3：确认 GC 后强/弱引用均有效；随后销毁生成 Actor、释放 GC 探针强引用并再次请求 GC；
- tick #8：确认销毁 + GC 后对应强/弱引用失效，`upgrade()` 返回 `None`；
- 软引用测试：
  - `SoftClassPtr("/Script/Engine.Actor")` 命中，`/Script/Engine.DoesNotExist` 返回空；
  - `SoftObjectPtr("/Game/BP_NewRustActor.BP_NewRustActor")` 命中且有效，缺失资产返回空；
- `end_play` 与 `Drop` 输出收尾日志。

**PIE 验证结果：**

```
ANewRustActor reflection values: mode=Idle, probe_stats=(counter=0, threshold=0.00)
ObjectRefProbe spawn: ... strong_valid=true, weak_valid=true, upgrade=true
ObjectRefProbe gc probe: id=..., name=Some("RurealOwnershipProbe"), strong_valid=true, weak_valid=true, upgrade=true
ObjectRefProbe tick #3 after GC: spawned strong_valid=true, weak_valid=true, upgrade=true | gc strong_valid=true, weak_valid=true, upgrade=true
ObjectRefProbe destroy spawned: ok=true, strong_valid=false, weak_valid=false, upgrade=false
ObjectRefProbe release gc strong: id=..., strong_valid=false
ObjectRefProbe tick #8 after destroy+GC: spawned strong_valid=false, weak_valid=false, upgrade=false | gc strong_valid=false, weak_valid=false, upgrade=false
ObjectRefProbe end_play: reason=EndPlayInEditor, step=2, spawned weak_valid=false, upgrade=false | gc weak_valid=false, upgrade=false
ObjectRefProbe dropped: step=2, spawned_strong_id=0, gc_strong_id=0
```

日志中另有编辑器预览世界实例的 `ObjectRefProbe dropped: step=0`，属于正常现象。

### 阶段 4：对象删除导致的崩溃与修复

**现象：** 首次真实 PIE 运行时在第二次 GC 后直接崩溃：

```
Assertion failed: Index >= 0 [UObjectArray.h:1083]
FUObjectArray::IndexToObject()
FRurealRuntimeHost::ResolveObjectId() [RsRuntimeHost.cpp]
```

**根因：**

- UE 5.8 的 `UObject::ConditionalFinishDestroy()` 先调用 `GUObjectArray.ResetSerialNumber(this)` 将槽位序列号清零，再调用删除监听器；
- Rureal 的 `FRsReferencePool`、`FRsInstanceTable`、`FRsScriptInstanceTracker` 都通过 `Item->GetSerialNumber()` 重建对象 id，此时读到 0，直接忽略删除通知；
- `ReferencePool` 中残留指向已释放对象的 `TObjectPtr`，下一次 `ResolveObjectId` 对其调用 `IsValid`/`IsUnreachable` 时触发 `Index >= 0` 断言。

**修复：**

- 新增 `Rureal::Interop::FRsTrackedObjectIds`：
  - 对象存活时按索引记录 `{对象身份, 完整 ObjectId}`；
  - 删除监听器优先从记录取出 id，不依赖已清零的序列号；
  - 内部使用临界区，兼容并行清扫线程。
- `FRsReferencePool`
  - `RegisterObject` 时记录 id；
  - `FEntry::Object` 改为 `TWeakObjectPtr<UObject>`，解析和 GC 引用收集均通过弱引用安全取值；
  - `AddReferencedObjects` 使用 `TObjectPtr<UObject>` 局部值，消除增量 GC 弃用警告。
- `FRsInstanceTable`
  - `Attach` 记录 id，`Detach`/`ProcessDeletion`/`Shutdown` 清理记录。
- `FRsScriptInstanceTracker`
  - 在 `OnScriptInstanceCreated` 和 `MapDuplicatedScriptClass` 时登记对象；
  - 删除监听使用跟踪记录，`OnUObjectArrayShutdown` 清理。
- 新增 UE 自动化回归测试 `Rureal.Runtime.DeferredDeletionSerialReset`，模拟“先清零序列号再通知删除”，覆盖 InstanceTable 与 ReferencePool（含工作线程排队路径）。

**验证：**

- `Rureal.Runtime.DeferredDeletionSerialReset`：Success；
- `Rureal.Runtime.InstanceTableDeferredDeletion`、`InstanceTableReentrantDeletion`、`ReferencePoolDeferredDeletion`：Success；
- `Rureal.Runtime.ScriptInheritanceLifecycle`：Success；
- 自动 `-game -nullrhi` 与真实 PIE 均不再崩溃，弱引用/GC 探针日志符合预期。

### 阶段 5：并行测试抖动修复

`rureal-core` 的 `frame_reuse` 测试共享模块级全局 `CACHE` 及其统计，默认并行测试时其他测试会穿插修改 `layout_hits` 等计数，导致差值断言偶发失败。

修复：

- 在 `reuse.rs` 中增加仅测试可用的 `TEST_CACHE_LOCK` 与 `test_cache_guard()`；
- 使用 `PoisonError::into_inner` 处理锁中毒；
- 所有读写全局布局缓存或统计的测试在入口持有该守卫。

验证：

- `cargo test -p rureal-core` 并行连续 3 次全部通过（每次 217 项）；
- `cargo test --workspace --quiet` 全部通过。

### 阶段 6：反射契约验证（枚举、结构体、委托）

新增 `Rust/my-module/src/reflection_probe.rs`：

- `#[uenum] EActorMode`：`Idle` / `Listening` / `Completed`；
- `#[ustruct] FProbeStats`：`counter: i32`、`threshold: f32`，显式 `unsafe impl ScriptStructBlittable` 支持按值调用；
- `#[udelegate] FProbeSignal`：`fn on_probe_signal(&mut self, value: i32)`。

扩展 `ANewRustActor`：

- `#[uclass(delegates = { on_probe_signal: "FProbeSignal" })]`；
- 属性 `Mode: EActorMode`、`Probe Stats: FProbeStats`；
- Blueprint 可调用函数 `apply_probe_stats(mode, stats) -> stats`；
- `#[uapi] impl FProbeSignal for ANewRustActor`；
- `begin_play` 记录初始反射属性值，并通过 0.25 秒定时器延迟广播 `OnProbeSignal`；
- `tick #1` 记录同步后的属性值。

**运行中发现并已修复的插件问题：**

1. **Blueprint 编译报错：函数与属性命名冲突**  
   `BP_NewRustActor` 编译时出现：
   ```
   命名冲突——函数和属性命名相同——'OnProbeSignal'
   ```
   原因：`#[uapi]` 为委托实现生成的处理函数与委托属性同名。  
   修复：委托处理函数改为 `${PropertyName}__Handler`（如 `OnProbeSignal__Handler`），同时保持其为 BlueprintCallable / BlueprintInternalUseOnly，绑定仍指向原属性名。

2. **枚举在 Blueprint 中的存储与名称约定**  
   修复：脚本枚举改为 Blueprint 字节存储（判别值范围 `0..=255`），并调整反射枚举条目名称，不再拼接 `EnumName::` 前缀。

对应插件提交：`a923a08 fix(reflection): use byte-backed enums and distinct delegate handlers`。

### 阶段 7：Blueprint 最终复验与两个反射缺陷修复

在 `BP_NewRustActor` 中重新编译并验证反射契约时，发现并修复了两处插件缺陷：

1. **Blueprint 重载列表丢失 `BeginPlay`**
   - 现象：重载列表只显示 `ReceiveBeginPlay`，没有 `BeginPlay`。
   - 原因：脚本类创建覆盖 UFunction 时只复制 flags，未继承父函数 metadata；`AActor::ReceiveBeginPlay` 的 `DisplayName = "BeginPlay"` 丢失，而引擎蓝图重载菜单按 `DisplayName` 展示。
   - 修复：`RsScriptClasses.cpp` 在确认父函数后调用 `FMetaData::CopyMetadata(ParentFunction, NewFunction)`，与引擎 `KismetCompiler` 及 UnrealSharp `CSFunctionFactory::CreateOverriddenFunction` 一致；不设置 `BlueprintInternalUseOnly`，否则引擎会把覆盖项从重载列表隐藏。
   - 回归：`Rureal.Runtime.ScriptEventOverrideAdmission` 增加父 metadata 继承与 `AActor::ReceiveBeginPlay` 显示名断言。
2. **绑定 `OnProbeSignal` 时 Blueprint 编译失败**
   - 现象：`OnProbeSignal_Event` 无法确定签名，`K2Node_CreateDelegate` 报“坏的或未知类型（委托）”。
   - 原因：脚本委托签名 UFunction 直接命名为 `FProbeSignal`，缺少 UHT 约定的 `__DelegateSignature` 后缀；`FMemberReference::FillSimpleMemberReference` 因此未能把签名外层识别为 `/Script/RurealGenerated` 包，蓝图引脚引用无法解析。
   - 修复：`RsScriptDescriptors.cpp` 按 UHT 规则注册为 `<去掉前缀 F 的委托名>__DelegateSignature`（`ProbeSignal__DelegateSignature`），`FindScriptDelegate` 仍以 `FProbeSignal` 索引。
   - 回归：新增 `Rureal.Runtime.ScriptDelegateSignatureReference` 验证 `FillSimpleMemberReference`/`ResolveSimpleMemberReference` 闭环；同步更新 `Rureal.Runtime.FailedEntryReflection` 的签名对象清理断言。

**最终 Blueprint/PIE 验证：**

- `BP_NewRustActor` 重新编译无 `LogBlueprint: Error` / `LogRureal: Error`；
- 蓝图重载列表恢复 `BeginPlay`，蓝图 Event BeginPlay 调用父实现，日志出现 `ANewRustActor begins play: counter=7, label=Rureal Actor`；
- 蓝图默认覆盖生效：`Mode=Idle`、`Probe Stats=(counter=0, threshold=1.25)`；
- `OnProbeSignal` 绑定 `PrintString("Hello")`，PIE 日志同时出现 `LogBlueprintUserMessages ... Hello`、`ANewRustActor OnProbeSignal received: value=7, counter=7` 与 `delayed broadcast OnProbeSignal: accepted=true, value=7`；
- 引擎调用、组件查询、对象引用/GC 探针日志与 `layouts_ok=true` 均正常。

**对应插件提交：**

- `1b88ead fix(runtime): inherit metadata for overridden script events`
- `2c39918 fix(runtime): name script delegate signatures per UHT convention`

**自动化运行说明：**

- 与改动直接相关的测试通过：`Rureal.Runtime.ScriptEventOverrideAdmission`、`Rureal.Runtime.ScriptDelegateSignatureReference`、`Rureal.Runtime.FailedEntryReflection`、4 个 `Descriptor*Rejections`、`Rureal.Runtime.ScriptInheritanceLifecycle`、`Rureal.Runtime.DeferredDeletionSerialReset`。
- 在 `RurealExample` 中执行全量 `Rureal.*` 套件为 135 通过 / 51 失败：失败项都依赖插件自带夹具脚本/探测函数（如 `ITestRustProbe`、`ProbeArrayReturnStaging`、`rureal_template` 等）未在本工程加载；`Rureal.UnloadSafety` 的崩溃已在未修改的基线版本复现，属于既有问题，与本次改动无关。完整 177 项需在插件夹具环境运行。

### 阶段 8：接口、生命周期、容器与子系统扩展验证

继续以 `my-module` 探针扩展真实使用体验：

1. **接口 `#[uinterface]` 双向调用**
   - 新增 `interface_probe.rs`：`IProbeRustContract` 由 Rust 实现 `RustPing`，`IProbeBlueprintContract` 由 Blueprint 实现 `BlueprintPing`。
   - PIE 验证：`begin_play` 自动调用 `BlueprintPing(5)` 返回 `105`；Blueprint 调用 `RustPing(10)` 进入 Rust 实现；`Invoke Blueprint Ping(20/30)` 返回 `120/130`。
   - 未实现接口时失败路径返回 `None` 并输出明确提示，不崩溃。
2. **生命周期取消与异步任务**
   - `begin_play` 调度 8 秒可取消计时器、5 秒孤儿计时器与 4 秒 `spawn` + `sleep` 异步任务。
   - `end_play` 显式取消并输出 `cancel_result=Some(true)`；PIE 提前停止并等待超过延迟后，孤儿计时器与异步任务均未触发。
3. **静态变量**
   - 连续两次 PIE 日志：`game=0->1`、`game=1->2`，`world` 两次均为 `0->1`，验证进程级持久与世界级隔离清理。
4. **容器与结构体属性**
   - `probe_mode_array` 验证 `RsArray<EActorMode>` 输入/返回：Blueprint 传入 `[Idle, Listening, Completed]`，Rust 输出 `count=3, active=2`，蓝图打印长度 `3`。
   - `probe_text_map` 验证 `RsMap<String, i32>` 输入：`alpha=10`、`beta=20`，`total=30`。
   - `Probe History`（`RsArray<FProbeStats>`）在 Class Defaults 编辑两项，Rust 回读 `counter=1/2, threshold=1.50/2.50`。
   - 记录限制：`RsArray<FProbeStats>` 作为脚本函数参数仍不支持自定义结构体容器（阶段 9 已改为宏预检给出清晰错误）；`RsMap<EActorMode, i32>` 已在阶段 9 支持。
5. **世界子系统**
   - 新增 `subsystem_probe.rs` 的 `UProbeWorldSubsystem`，PIE 日志验证 `initialize → world_begin_play → deinitialize`。
   - `begin_play` 中通过 `world_subsystem` 查询返回子系统对象 id。
6. **委托属性 Class Defaults 噪音**
   - 现象：Class Defaults 中出现 `On Probe Signal = 0` 的可编辑行。
   - 原因：`#[uclass]` 宏为委托属性设置了 `SCRIPT_PROPERTY_EDIT`。
   - 修复：移除 `Edit` 标记，仅保留 `BlueprintVisible | BlueprintAssignable`；增加宏单元测试 `delegate_properties_are_blueprint_assignable_without_editable_defaults`。
   - 验证：Class Defaults 行消失，Event Dispatchers 与 PIE 委托绑定保持正常。
7. **清理历史遗留**
   - 删除早期脚手架脚本类 `my_rust_type`、`my_rust_type2`、`my_rust_actor`、`test_rust_actor`。
   - 删除旧资产 `BP_Test.uasset`、`NewBlueprint.uasset`。
   - 启动日志仅剩 `ANewRustActor` 与 `UProbeWorldSubsystem`。

### 阶段 9：P0 接口错误传播与容器约束改进

1. **接口调用失败传播**
   - 在 `RsRuntimeSupport.cpp` 增加线程局部脚本失败作用域；`URsFunction::DispatchRust` 在失败时标记该作用域；
   - `CallInterfaceFunction` 在动态接口调用期间开启失败作用域，失败时返回 `false`，使 Rust `UInterface::call` 返回 `None`，不再返回伪造的 `Some(I32(0))`；
   - 已可向上传播的接口脚本失败不再额外抛出 Blueprint 运行时错误。
   - 验证：临时通过 `begin_play` 重入调用自身 `RustPing`，无头 `-game` 日志出现 `probe_reentrant_call: rejected as expected (None)`，未再出现 `failed with code -1`；延后接口调用仍返回 `result=42`。
2. **脚本枚举容器键**
   - 在 `rureal-core` 为 `T: ScriptEnum + Clone` 实现 `RurealKey`（按枚举判别值比较与哈希）；
   - `RsMap<EActorMode, i32>` 与 `RsSet<EActorMode>` 脚本函数签名现可编译；新增 `probe_mode_map` 探针与 `script_enum_keys_compare_by_discriminant` 单测；
   - 移除 `rureal/tests/thunk_status.rs` 中重复的 `RurealKey` 实现。
3. **自定义结构体容器诊断**
   - `rureal-sys` 的脚本函数签名校验现在对 `RsArray<FProbeStats>`、结构体 Map 值、结构体 Map 键给出明确编译错误，而不是落到晦涩的 `ParamElement`/`ScriptEnum` trait 错误；
   - 新增 `script_function_containers_reject_script_structs_with_clear_errors` 单测。
4. **验证结果**
   - `cargo test --workspace --quiet`（插件 Rust 工作区）：通过；
   - `cargo fmt --all -- --check`：通过；
   - UBT 重建 Editor 目标：成功；
   - `Rureal.Runtime.ScriptEventOverrideAdmission`：Success；
   - 无头 `-game -nullrhi` 重入接口探针：返回 `None`，无 Blueprint 运行时错误。

## 4. 当前工程文件

### Rust 脚本模块

- `Rust/my-module/Cargo.toml`
  - 依赖 `rureal` 与 `rureal-engine`
- `Rust/my-module/src/lib.rs`
  - 注册 `new_rust_actor`、`object_ref_probe`、`reflection_probe`、`interface_probe`、`subsystem_probe`
- `Rust/my-module/src/new_rust_actor.rs`
  - 主要验证载体：生命周期、引擎调用、组件、属性往返、引用探针、接口调用、计时器/异步任务、静态变量、容器、WorldSubsystem 查询
- `Rust/my-module/src/object_ref_probe.rs`
  - 对象引用、GC、软引用、销毁与 Drop 探针
- `Rust/my-module/src/reflection_probe.rs`
  - 枚举、结构体、委托类型定义
- `Rust/my-module/src/interface_probe.rs`
  - `IProbeRustContract` 与 `IProbeBlueprintContract` 接口定义
- `Rust/my-module/src/subsystem_probe.rs`
  - `UProbeWorldSubsystem` 世界子系统探针

### 工程内容

- `Content/BP_NewRustActor.uasset`
  - 继承 `ANewRustActor` 的 Blueprint；实现 `IProbeBlueprintContract`，调用 `Rust Ping`、`Invoke Blueprint Ping`、`Probe Mode Array`、`Probe Text Map`，绑定 `OnProbeSignal` 输出 `Hello`，并验证 `Mode`/`Probe Stats`/`Probe History`/`Counter` 默认值
- `Content/RurealExample/RurealExampleLevel.umap`
  - 放置 `BP_NewRustActor` 的默认测试关卡
- `Config/DefaultEngine.ini`
  - 默认地图与启动地图指向 `RurealExampleLevel`
- 已删除旧资产：`BP_Test.uasset`、`NewBlueprint.uasset`

## 5. 关键提交记录

### 主仓库（RurealExample）

| 提交 | 说明 |
|---|---|
| `8cd8c88` | `feat(example): exercise engine calls and default component` |
| `ddcf6dc` | `feat(example): verify object reference ownership` |
| `9ed9b93` | `feat(example): exercise reflection enums structs delegates` |
| `ec1d623` / `0f2b317` / `33c6d92` | `chore: update Rureal submodule` |
| `27211e7` | `test(example): verify blueprint override and delegate binding` |
| `c6c978f` | `feat(example): verify interfaces lifecycle containers and subsystems` |
| `48234b1` | `test(example): exercise extended probes in blueprint` |
| `f60f51e` | `chore(example): remove legacy blueprint assets` |
| `c02a7c6` | `chore: update Rureal submodule` |
| `726ee32` | `feat(example): verify interface property and enum map probes` |
| `bfd79a5` | `test(example): wire interface probe target in blueprint` |
| `98a4ec3` / `29b5f73` / `64151d4` / `9274565` | `chore: update Rureal submodule` |

### Rureal 插件子模块

| 提交 | 说明 |
|---|---|
| `61ba7f8` | `fix(reflection): preserve engine struct alignment in generated mirrors` |
| `5362e53` | `feat(xtask): include rureal-engine in scaffolded modules` |
| `d953e93` | `test(runtime): serialize frame cache reuse tests` |
| `e7e1182` | `fix(runtime): process object deletions after serial reset` |
| `a923a08` | `fix(reflection): use byte-backed enums and distinct delegate handlers` |
| `1b88ead` | `fix(runtime): inherit metadata for overridden script events` |
| `2c39918` | `fix(runtime): name script delegate signatures per UHT convention` |
| `2ffde57` | `fix(macros): stop marking script delegates as editable defaults` |
| `d69c2f5` | `fix(runtime): propagate dynamic interface call failures` |
| `75efd18` | `feat(runtime): support script enum container keys` |
| `51093ae` | `fix(macros): reject script struct containers with clear errors` |

## 6. 已验证的自动化与命令

- Rust：
  - `cargo check`（`Rust/my-module`）：通过
  - `cargo test --workspace --quiet`（插件 Rust 工作区）：通过
  - `cargo test -p rureal-macros`：54 项通过
  - `cargo test -p rureal-core`：218 项通过
  - `cargo fmt --all -- --check`：通过
- C# 反射导出器：
  - `dotnet build RurealGlue.ubtplugin.csproj`：通过
- UE：
  - UBT 构建 `RurealExampleEditor Win64 Development`：通过
  - 自动化测试（针对改动）：
    - `Rureal.Runtime.DeferredDeletionSerialReset`
    - `Rureal.Runtime.InstanceTableDeferredDeletion`
    - `Rureal.Runtime.InstanceTableReentrantDeletion`
    - `Rureal.Runtime.ReferencePoolDeferredDeletion`
    - `Rureal.Runtime.ScriptInheritanceLifecycle`
  - 自动化测试（反射/委托/覆盖函数修复）：
    - `Rureal.Runtime.ScriptEventOverrideAdmission`
    - `Rureal.Runtime.ScriptDelegateSignatureReference`
    - `Rureal.Runtime.FailedEntryReflection`
    - `Rureal.DescriptorRejections`
    - `Rureal.DescriptorHeaderRejections`
    - `Rureal.DescriptorPayloadRejections`
    - `Rureal.DescriptorFunctionTableRejections`
  - 最终重建后 `Rureal.Runtime.ScriptEventOverrideAdmission` 冒烟：通过
  - 自动 `UnrealEditor -game -nullrhi` 冒烟：通过，无 `LogRureal: Error`

## 7. 尚待完成 / 需要注意

1. **完整 UE 自动化套件**
   - `RurealExample` 未加载插件自带测试夹具脚本/模块，直接运行 `Rureal.*` 会有 51 项夹具依赖失败；完整 177 项需在插件夹具环境运行。
   - `Rureal.UnloadSafety` 的崩溃已在未修改的基线版本复现，需单独跟踪。
2. **后续可继续体验的方向**
   - 接口引用属性、接口生命周期/GC 失效与原生接口实现；
   - 异步加载 `AsyncObject` 的世界清理取消，以及把非 `Send` Future 接入 `spawn` 的体验问题；
   - GameInstance / Engine / LocalPlayer 子系统；
   - 结构体/枚举更复杂嵌套容器，以及脚本函数容器参数对自定义结构体/枚举的限制；
   - 复制与 RPC（`rpc_*`、`mark_actor_replicates` 等）。

## 8. 备注

- 项目依赖的引擎是 Win64 / UE 5.8；Rureal README 声明其他平台与引擎版本不在当前验证范围内。
- 构建产物目录（`Binaries/`、`Intermediate/`、`Saved/`、`Script/`、`Rust/my-module/target/`）均被 `.gitignore` 忽略。
- 验证日志保存在 `Saved/Logs/`，如 `RurealAutoVerify.log`、`RurealReflectionAutoVerify.log`、`RurealExample.log`，属于本地产物不入库。
