# Asterinas 崩溃处理机制整体视图

> 基于 `os_com/` 源码分析（`ostd/` + `kernel/src/`）。
> 用于支撑 RustFS 的安全性设计决策，评估在现有基础设施上实现崩溃恢复的可行性。
> 该源码基线现已封存；后续实现前需在 `asterinas_ext4/ext4-research` 上复核接口路径。本文保留为历史分析，不作为新仓库 API 事实来源。

---

## 1. 分层架构概览

Asterinas 的崩溃处理分为两个层次：

```
用户进程层 (User Process)
    │
    ├─ init 进程 (PID=1) → 退出时触发系统 poweroff
    └─ 普通进程 → 被 oops 或信号终止
                │
          ┌─────┴──────┐
          │             │
    内核线程层 (Kernel Thread)     线程级 -- oops 机制隔离
    ├─ 内核工作线程 (kworker)
    ├─ first_kthread (init 进程创建者)
    └─ 各子系统内核线程
          │
          │ 每个内核线程都包裹在 catch_panics_as_oops 中
          │ panic → Err(OopsInfo) → 线程退出, 其他线程继续
          │
    硬件异常层 (CPU Exception)
          │
     ┌────┴────┐
     │         │
OSTD 层:      Kernel 层:
panic.rs      oops.rs
├─ 默认 handler ├─ #[ostd::panic_handler] (覆盖)
├─ catch_unwind │  ├─ PANIC_ON_OOPS? true→abort, false→rethrow
├─ begin_panic  │  ├─ catch_panics_as_oops() → catch_unwind 包装
└─ abort()      │  └─ OOPS_COUNT >= 10000 → abort
                │
          CPU 异常层 (Exception Table)
          ├─ page_fault_handler → SIGBUS/SIGSEGV
          ├─ ex_table → kernel-mode 访存 fault → EFAULT
          └─ 硬件异常 → 信号投递
```

### 核心文件索引

| 文件 | 作用 |
|------|------|
| `ostd/src/panic.rs` | OSTD 默认 panic handler（弱实现，可被 Kernel 层覆盖） |
| `kernel/src/thread/oops.rs` | Kernel 层 panic handler——实现"oops"机制（覆盖 OSTD 默认） |
| `kernel/src/thread/task.rs:131` | 用户线程入口包裹 `catch_panics_as_oops` |
| `kernel/src/thread/kernel_thread.rs:57` | 内核线程入口包裹 `catch_panics_as_oops` |
| `ostd/src/ex_table.rs` | 内核态访存异常表（`copy_from_user` 等出错时恢复为 `EFAULT`） |
| `kernel/src/thread/exception.rs` | CPU 异常分发（page fault → 信号） |
| `kernel/src/init.rs` | 内核初始化、init 进程生命周期管理 |
| `kernel/src/process/exit.rs` | 进程退出、孤儿进程 re-parenting |
| `kernel/src/thread/work_queue/` | 工作队列系统（kworker 等价，含 Worker 心跳监控与 spawn） |
| `ostd/src/power.rs` | Power 管理（poweroff、restart、machine_halt） |
| `kernel/src/arch/x86/power.rs` | x86 ACPI reset handler 注入 |
| `kernel/src/syscall/reboot.rs` | Linux `reboot(2)` 系统调用实现 |

---

## 2. 两层 Panic Handler

### 2.1 OSTD 层默认 Handler（`ostd/src/panic.rs`）

这是可被覆盖的"弱"（weak）handler，作为 Kernel 层未提供自定义 handler 时的 fallback：

```
#[ostd::panic_handler]（弱符号）
    │
    ├─ 用 per-CPU IN_PANIC flag 检测递归 panic（double panic）
    │   ├─ 首次 panic: 打印栈回溯（DWARF unwinding），调用 abort()
    │   └─ 二次 panic: 直接 abort()（double panic 检测）
    │
    └─ abort()
          └─ ostd::power::poweroff(ExitCode::Failure)
                ├─ QEMU exit（如果是 QEMU 环境）
                └─ halt 所有 CPU
```

关键函数：

- `__ostd_panic_handler(info)` —— 默认弱 handler（`ostd/src/panic.rs:17`）
- `abort()` —— 停机逻辑（`ostd/src/panic.rs:40`）
- `catch_unwind(f)` —— 包装 `unwinding::panic::catch_unwind`（`ostd/src/panic.rs:79`，x86_64/riscv64）
- `begin_panic(data)` —— 包装 `unwinding::panic::begin_panic`
- `print_stack_trace()` —— DWARF 栈回溯（受全局 `SpinLock` 保护，`ostd/src/panic.rs:85`）

> 注释要求（`kernel/src/arch/x86/power.rs:13`）："保持无 panic，因为可能会被 panic handler 调用"

### 2.2 Kernel 层 Oops Handler（`kernel/src/thread/oops.rs`）

使用 `#[ostd::panic_handler]` 属性**覆盖** OSTD 的默认 handler，实现 Linux 风格的"oops"语义：

```rust
#[ostd::panic_handler]
fn panic_handler(info: &core::panic::PanicInfo) -> ! {
    let message = info.message();

    if let Some(thread) = Thread::current() {
        let panic_on_oops = PANIC_ON_OOPS.load(Ordering::Relaxed);
        if !panic_on_oops && info.can_unwind() {
            // ① 包装为 OopsInfo，重新抛出等待 catch
            let message = if let Some(location) = info.location() {
                format!("{} at {}:{}", message, location.file(), location.line())
            } else {
                message.to_string()
            };
            panic::begin_panic(Box::new(OopsInfo { message, thread }));
        }
    }
    // ② 没人 catch → abort（系统停机）
    panic::abort();
}
```

**关键配置**（`oops.rs:32`）：

```rust
static PANIC_ON_OOPS: AtomicBool = AtomicBool::new(true);  // 默认 true

// 注释（oops.rs:29-31）:
// TODO: Control the kernel commandline parsing from the kernel crate.
// In Linux it can be dynamically changed by writing to
// /proc/sys/kernel/panic.
```

- `PANIC_ON_OOPS = true`（当前默认）：任何 panic → abort（系统停机）
- `PANIC_ON_OOPS = false`：panic → catch → 返回 `Err(OopsInfo)` → 线程继续
- 当前为**硬编码**，TODO 要求实现 `/proc/sys/kernel/panic` 动态控制

---

## 3. Oops 恢复机制

### 3.1 `catch_panics_as_oops`（`oops.rs:51-74`）

```rust
pub fn catch_panics_as_oops<F, R>(f: F) -> Result<R, OopsInfo>
where
    F: FnOnce() -> R,
{
    let result = panic::catch_unwind(f);

    match result {
        Ok(result) => Ok(result),
        Err(err) => {
            let info = err.downcast::<OopsInfo>().unwrap();
            log::error!("Oops! {}", info.message);

            let count = OOPS_COUNT.fetch_add(1, Ordering::Relaxed);
            if count >= MAX_OOPS_COUNT {     // 10000
                log::error!("Too many oops. The kernel panics.");
                panic::abort();              // 超过阈值
            }

            Err(*info)   // ← 线程通过 Err 恢复执行!
        }
    }
}
```

### 3.2 两个调用点

| 路径 | 文件:行 | 行为 |
|------|---------|------|
| 用户线程入口 | `thread/task.rs:131` | `let _ = oops::catch_panics_as_oops(user_task_func);` |
| 内核线程入口 | `thread/kernel_thread.rs:57` | `let _ = oops::catch_panics_as_oops(task_fn);` → 线程 `exit()` |

**所有内核线程和用户线程都在 oops 保护下。一个线程 panic 不会影响其他线程。**

### 3.3 OopsInfo 结构

```rust
pub struct OopsInfo {
    pub message: String,        // panic 消息（含代码位置）
    pub thread: Arc<Thread>,    // 发生 panic 的线程
}
```

### 3.4 Oops 与 Linux 的对比

```
Linux (C):                            Asterinas (Rust):
─────────────────                     ──────────────────────────
空指针解引用                            panic!("assert failed")
  → CPU page fault                       → #[ostd::panic_handler]
  → oops (print + fixup)                 → 标记为 per-thread oops
  → 如果 panic_on_oops=1                 → 如果 NOT panic_on_oops
    → panic() → reboot                      → begin_panic() → catch_unwind()
  → 如果 panic_on_oops=0                 → Err(OopsInfo) → 线程继续
    → kill thread → continue

    两者都支持"panic_on_oops"语义
    但 Rust 的 catch_unwind 提供了更优雅的恢复路径
    （无需信号处理、无需 fixup、类型安全的 OopsInfo downcast）
```

---

## 4. 线程/任务模型与崩溃隔离

### 4.1 三层执行模型

```
OSTD Task（最低层, ostd/src/task/）
  └─ Task 函数 + 共享数据 + per-task 本地数据 + 内核栈 + TaskContext
       │
kernel/src/thread/Thread
  ├─ 调度属性（CPU affinity, sched_policy）
  ├─ is_exited 标志
  └─ data: PosixThread | KernelThread
       │
kernel/src/process/posix_thread/PosixThread
  ├─ 凭证、信号掩码、文件表
  ├─ 文件系统信息、命名空间
  └─ is_init_process 标志
```

### 4.2 内核线程的崩溃隔离

```rust
// kernel_thread.rs:49-59
// 每个内核线程的主函数被 oops 包裹
ThreadOptions::new(|| {
    let _ = oops::catch_panics_as_oops(task_fn);
    current_thread!().exit();  // 线程正常或异常退出后调用 exit()
})
.spawn();
```

- 内核线程 panic → `catch_panics_as_oops` 捕获 → `Err(OopsInfo)` → 线程 `exit()`
- **不会影响其他线程、不会崩溃系统**

### 4.3 用户线程的崩溃隔离

```rust
// task.rs:128-135
// 用户态入口的 oops 保护
// TODO: 理想情况下, 用户线程的 oops 应杀死整个进程, 而非仅结束线程
let _ = oops::catch_panics_as_oops(user_task_func);
```

- 用户线程 panic → 线程退出（TODO: 应杀死整个进程）
- 其他线程不受影响

---

## 5. Init 进程生命周期

### 5.1 创建与监控（`init.rs:85-117`）

```
BSP Idle Thread (init.rs:85-117):
    │
    ① 创建 first_kthread (init.rs:89)
       → first_kthread 完成组件初始化 (init.rs:158-169)
       → spawn_init_process() (init.rs:147)
       → 存入 INIT_PROCESS Once (init.rs:156)
    │
    ② 循环检查 INIT_PROCESS.get() → Some? (init.rs:95-99)
       → halt_cpu() 等待
    │
    ③ 获得 init process 后, 循环检查 is_zombie() (init.rs:104)
       → halt_cpu() 等待
    │
    ④ init 退出 → poweroff(exit_code) (init.rs:110-116)
```

**关键语义**（`init.rs:108`）：

```rust
// "根据 Linux 实现，init 进程退出应 panic。
//  当前选择 poweroff 以方便 QEMU 测试。"
let exit_code = if raw_exit_code == 0 {
    ostd::power::ExitCode::Success
} else {
    ostd::power::ExitCode::Failure
};
ostd::power::poweroff(exit_code);
```

### 5.2 孤儿进程回收（`exit.rs`）

进程退出时：
1. `move_children_to_reaper_process()` —— 遍历子进程
2. 查找 subreaper，顺序：线程组 leader → 最近 ancestor → init
3. 无 subreaper 时的默认：全部移交 init 进程（PID=1）
4. init 进程自身永不 re-parent（`is_init_process` 检查）

---

## 6. Work Queue 系统与 Worker 自动恢复

### 6.1 架构（kworker 等价）

```
WorkQueue (mod.rs:110)
  └─ SpinLock 保护的 WorkItem 链表
       │
       └─ WorkerPool (worker_pool.rs:27, per-CPU)
            ├─ LocalWorkerPool (本地 per-CPU 队列)
            │
            ├─ Worker (worker.rs:21, 内核线程)
            │    ├─ 循环: 取 WorkItem → 执行 → 设置 heartbeat
            │    ├─ 空闲: WaitQueue 休眠
            │    └─ 受 oops 保护 (Worker 也在 kernel_thread 光罩下)
            │
            └─ Monitor (worker_pool.rs:66, 监控线程, 每 100ms)
                 ├─ 心跳检测
                 ├─ 调用 schedule() 增减 Worker
                 └─ 未检测到 heartbeat → spawn 新 Worker
```

### 6.2 Worker 恢复机制

Worker 内核线程也在 `catch_panics_as_oops` 保护下。如果执行 WorkItem 时 panic：

1. Worker 线程退出（被 oops 机制捕获）
2. Monitor 每 100ms 检查 heartbeat 发现 Worker 消失
3. Monitor 调用 `schedule()` → spawning 替代 Worker

**这是 Asterinas 中唯一具备自动恢复能力的子系统。**

---

## 7. CPU 异常处理

### 7.1 异常分发（`exception.rs`）

```
CPU 异常 (exception.rs:34-74)
  │
  ├─ Page Fault → Vmar::handle_page_fault()
  │              ├─ 成功 → 完成
  │              └─ ENXIO → sigqueue SIGBUS 给进程
  │
  ├─ 非 Page Fault 异常 → 转换为信号:
  │    ├─ SIGSEGV（段错误）
  │    ├─ SIGILL（非法指令）
  │    ├─ SIGFPE（算术异常）
  │    └─ enqueue_signal_async() → 由进程的信号处理代码处理
  │
  └─ Kernel-mode 访存异常 → ex_table → EFAULT（返回错误码）
```

### 7.2 异常表（`ex_table.rs`）

用于内核态访问用户态内存时的 fault 恢复。当 `copy_from_user` 等函数访问用户态地址时：

- 用户态地址未映射 → CPU 触发 page fault
- `ex_table` 查找到该地址的 fallback 入口
- 跳转到 fallback 入口 → 返回 `EFAULT` 错误码
- **不会崩溃内核**

---

## 8. 系统关机/重启

### 8.1 Power 管理（`ostd/src/power.rs`）

```rust
// 重启/关机由可注入的 handler 处理（Once 语义）
fn poweroff(code) {
    if let Some(handler) = POWEROFF_HANDLER.get() {
        handler(code);        // 调用注入的 handler
    } else {
        machine_halt();       // fallback: 停机
    }
    coverage::on_system_exit(code);
}

fn machine_halt() {
    // 向所有 CPU 发送 IPI → 禁用本地 IRQ → halt
    // 当前 CPU: IrqGuard + halt
}
```

### 8.2 x86 实现（`kernel/src/arch/x86/power.rs`）

- ACPI reset handler 注入（`try_acpi_reset` 写 I/O 端口）
- 注释要求："保持无 panic，因为可能被 panic handler 调用"

### 8.3 Reboot Syscall（`kernel/src/syscall/reboot.rs`）

- 验证 Linux reboot magic number（`LINUX_REBOOT_MAGIC1/MAGIC2`）
- 检查 `CAP_SYS_BOOT` 能力
- `CMD_RESTART` → `restart(Success)`
- `CMD_HALT` / `CMD_POWER_OFF` → `poweroff(Success)`
- **TODO（reboot.rs:60）**："执行关机前的清理工作"——**当前未实现**（无文件系统同步）

---

## 9. 存在 vs 缺少的机制

### 9.1 存在的基础设施（可用于 RustFS）

| 基础设施 | 位置 | 状态 | RustFS 可行性 |
|----------|------|------|-------------|
| `catch_unwind` | `ostd/src/panic.rs` | ✅ 可用 | 内核态 panic 捕获，零运行时开销 |
| `catch_panics_as_oops` | `kernel/src/thread/oops.rs` | ✅ 可用（调用前需设 `PANIC_ON_OOPS=false`） | 线程级 oops 隔离，返回 `Err(OopsInfo)` |
| `PANIC_ON_OOPS` 开关 | `oops.rs:32` | ⚠️ 硬编码 `true`，需改为 `false` | 需要新增 `/proc/sys/kernel/panic` 或 sysctl |
| `panic_can_unwind` | `kernel/src/lib.rs:16` | ✅ 已启用 | 内核编译时已启用 unwind |
| Worker Monitor | `work_queue/worker_pool.rs` | ✅ 可用 | 心跳 + 自动 spawn 模式可供 RustFS 复用 |
| `OopsInfo` | `oops.rs:35-41` | ✅ 可用 | `message` + `thread` 可用于 FS 恢复诊断 |
| `reboot` syscall | `kernel/src/syscall/reboot.rs` | ✅ 可用 | 系统重启退出路径 |

### 9.2 不存在、但需要新增的机制

| 机制 | 说明 | RustFS 需求 |
|------|------|-------------|
| **进程崩溃恢复** | 无 p-crash 恢复（如 Ananke 的 p-log + AIM） | 不需要（单地址空间 + catch_unwind 更轻量） |
| **文件系统运行时恢复** | 无 FS 级别的 panic 后自恢复 | 需要 Level 1（在线恢复） |
| **文件系统 checkpoint 回滚** | 无 on-disk checkpoint 实现 | 需要 Level 2（历史一致状态的回退方案） |
| **服务管理器** | 无 systemd/init 等价物 | 不需要（线程级恢复更轻量） |
| **优雅关机** | reboot syscall 有 TODO（关机前未同步 FS） | RustFS 依赖 UPS 而非文件系统关机同步 |
| **内核命令行控制** | `PANIC_ON_OOPS` 为硬编码 | 需要改为可动态配置，或为 FS 组件单独配置 |

---

## 10. 关键架构观察

### 10.1 "Panic 即 Oops"的设计哲学

Asterinas 将 Rust `panic!()` 视为可恢复的异常控制流（oops），而非致命的系统错误。这与 Linux 中 C 语言内核 crash 有本质区别：

```
C 语言内核: 空指针解引用 → 系统 crash（不可恢复）
Rust 内核: 某个线程 panic → oops（可恢复，其他线程不受影响）
```

### 10.2 Rust 在崩溃恢复中的跨语言优势

| 优势 | 表现 | 对 RustFS 的意义 |
|------|------|-----------------|
| 内存安全 | 消除空指针、use-after-free、double-free 等来源 | FS 逻辑 bug 不表现为内存破坏 |
| `catch_unwind` | 内核态原生支持 panic 捕获 | 无需复杂信号处理即可在 panic 后执行恢复代码 |
| 类型安全 | `OopsInfo` 通过 `downcast` 安全恢复 | 恢复代码可安全访问 panic 上下文信息 |
| 所有权 | panic 时资源在 Drop 中自动释放 | FS 状态在 panic 后可安全丢弃或替换 |
| 编译期不变量 | `#[deny(unsafe_code)]` | FS 组件不引入未定义行为 |

### 10.3 对 RustFS 安全设计的启示

1. **可直接利用**：`catch_panics_as_oops` 提供现成的线程级 panic 隔离。FS 操作只要包裹在内，panic 不影响其他 kernel 线程。需设置 `PANIC_ON_OOPS = false`。

2. **需要新增 Level 1（在线恢复）**：在 `catch_panics_as_oops` 返回 `Err(OopsInfo)` 后运行 FS 状态检查代码，验证 inode/bitmap 不变量。验证通过则继续服务。

3. **需要新增 Level 2（checkpoint 回滚）**：在线恢复失败时，丢弃所有内存中的 FS 状态，从磁盘上的已知一致 checkpoint 重新加载。

4. **不需要 p-log**（vs Ananke）：单地址空间 + 所有权系统 + `catch_unwind` 提供了更轻量的替代方案——不需要每操作日志、不需要双副本 CRC、不需要进程重启。
