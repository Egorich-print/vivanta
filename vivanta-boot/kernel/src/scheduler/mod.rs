// ---------------------------------------------------------------------------
// vivanta_kernel scheduler — Thread lifecycle, RunQueue, scheduling policy
// ---------------------------------------------------------------------------

pub mod process_table;
pub mod runqueue;
pub mod task;
pub mod task_manager;
pub mod thread;

use crate::vmm::AddressSpaceId;
use alloc::vec::Vec;
use process_table::ProcessTable;
use runqueue::RunQueue;
use task::{TaskId, TaskState};
use thread::{Priority, Thread, ThreadEntry, ThreadId, ThreadState};
use vivanta_arch_api::pmm::FrameAllocator;

/// Per-thread kernel stack, physically contiguous. 64 KiB: the -O0 fork
/// path alone needs ~35 KiB live (sys_fork's by-value AddressSpace plus
/// duplicate_as/VaAllocator frames), and 16 KiB demonstrably overflowed
/// into adjacent memory (measured SP 18 KiB past the bottom at fork
/// entry), silently wiping live page tables. See INV-003.
pub const KERNEL_STACK_SIZE: usize = 65536;

static mut RUNQUEUE: Option<RunQueue> = None;
static mut PROCESS_TABLE: Option<ProcessTable> = None;
/// Boot/idle thread identities. Set once during `init_boot`, read-only
/// afterwards — Relaxed atomics remove the static-mut hazard entirely.
static BOOT_THREAD_ID: AtomicU64 = AtomicU64::new(0);
static IDLE_THREAD_ID: AtomicU64 = AtomicU64::new(0);
/// Frame allocator used to reclaim kernel stacks of terminated threads.
/// Set once during boot (kernel_main) after the PMM is initialised.
static mut STACK_ALLOCATOR: Option<*mut dyn FrameAllocator> = None;

/// Register the allocator used to free kernel stacks on thread exit (G2).
/// The PMM outlives all threads; the pointer stays valid for the kernel's
/// whole lifetime (same aliasing contract as PmmBackend).
pub fn register_stack_allocator(alloc: &mut (dyn FrameAllocator + 'static)) {
    let ptr: *mut dyn FrameAllocator = alloc;
    unsafe {
        STACK_ALLOCATOR = Some(ptr);
    }
}

/// Get the stack allocator (PMM) for allocating kernel stacks.
pub fn stack_allocator() -> Option<&'static mut dyn FrameAllocator> {
    unsafe { STACK_ALLOCATOR.as_mut().map(|p| &mut **p) }
}
use alloc::collections::VecDeque;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static NEED_RESCHEDULE: AtomicBool = AtomicBool::new(false);

/// Failpoint harness for the open scheduler race (mission 2026-10, wave 1.1).
///
/// Compiled out entirely unless the `sched-failpoint` cargo feature is on,
/// so a release image carries no counters and no extra instructions.
#[cfg(feature = "sched-failpoint")]
pub mod failpoint;

/// Where a context switch was initiated from.
///
/// The switch site needs its origin because the exception-frame base is only
/// meaningful for a switch made from inside an exception handler — that is,
/// from the timer reschedule path.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SwitchOrigin {
    /// A voluntary `yield_now()` from kernel code.
    Voluntary,
    /// The timer reschedule path: `scheduler_reschedule` → `maybe_reschedule`.
    Timer,
    /// Thread termination (`thread_exit`).
    Exit,
}

/// The ThreadId of the currently running thread (NOT a runqueue index).
/// Index-based `current` aliased stale threads after slot reuse; ThreadId is
/// immutable and never reused, so churn (spawn A, B, kill A, spawn C) cannot
/// corrupt it (G4 §8).
static CURRENT_THREAD: AtomicU64 = AtomicU64::new(0);

/// Wait queue for waitpid blocking.
/// Each entry is (waiting_thread_id, waited_child_task_id).
/// waited_child_task_id = 0 means wait for any child.
static mut WAIT_QUEUE: Option<VecDeque<(ThreadId, TaskId)>> = None;

fn wait_queue() -> &'static mut VecDeque<(ThreadId, TaskId)> {
    unsafe {
        if WAIT_QUEUE.is_none() {
            WAIT_QUEUE = Some(VecDeque::new());
        }
        WAIT_QUEUE.as_mut().unwrap()
    }
}

/// Add current thread to wait queue for the given child task (0 = any child).
/// Must be called with the thread still Running; caller must yield after.
pub fn wait_for_child(child_task_id: TaskId) {
    let _g = unsafe { vivanta_arch_api::interrupts::disable_interrupts() };
    let current_id = current_thread_id();
    wait_queue().push_back((current_id, child_task_id));
    thread_set_state(current_id, ThreadState::Blocked);
}

/// Wake up threads waiting for the given child task (or any child if 0).
pub fn wake_waiters(child_task_id: TaskId) {
    let _g = unsafe { vivanta_arch_api::interrupts::disable_interrupts() };
    let mut to_wake = Vec::new();
    let mut remaining = VecDeque::new();

    for (waiter, waited_for) in wait_queue().drain(..) {
        if waited_for == 0 || waited_for == child_task_id {
            to_wake.push(waiter);
        } else {
            remaining.push_back((waiter, waited_for));
        }
    }

    *wait_queue() = remaining;

    for waiter in to_wake {
        // Only a genuinely blocked thread may become runnable again. A waiter
        // that SIGKILL already terminated must stay Terminated, otherwise a
        // later child exit resurrects a killed thread (kernel/src/signal.rs
        // has no async delivery to unblock it).
        let blocked = rq()
            .get(waiter)
            .is_some_and(|t| t.state == ThreadState::Blocked);
        if blocked {
            thread_set_state(waiter, ThreadState::Ready);
        }
    }
}

/// Read the current ThreadId.
pub fn current_thread_id() -> ThreadId {
    CURRENT_THREAD.load(Ordering::Relaxed)
}

/// Test helper: override current ThreadId for syscall gates (e.g. getpid/waitpid).
/// Caller must restore the previous value; single-core IRQ-guarded context.
pub fn set_current_thread_id(id: ThreadId) {
    CURRENT_THREAD.store(id, Ordering::Relaxed);
}

/// Get the current thread's info.
pub fn current_thread() -> Option<&'static Thread> {
    rq().get(current_thread_id())
}

/// G4 invariant check: how many threads are in the Running state right now.
/// The scheduler model requires exactly one Running thread on single-core.
pub fn running_thread_count() -> usize {
    rq().iter()
        .filter(|t| t.state == ThreadState::Running)
        .count()
}

// ---------------------------------------------------------------------------
// RunQueue accessor helpers (unsafe because static mut)
// ---------------------------------------------------------------------------

pub fn thread_set_state(id: ThreadId, new_state: ThreadState) {
    rq().set_state(id, new_state)
        .expect("thread_set_state failed");
}

/// Remove a thread from the runqueue by id (deallocates its slot).
///
/// ThreadId is immutable and never reused (monotonic `alloc_id`), so this is
/// the only registry reference to clear — no other structures still hold the
/// thread once the runqueue slot is freed. Caller must first drop any
/// underlying `Task` from the process table (e.g. via `reap_zombie`).
pub fn remove_thread(id: ThreadId) -> Option<Thread> {
    rq().remove(id)
}

fn rq() -> &'static mut RunQueue {
    unsafe {
        if RUNQUEUE.is_none() {
            RUNQUEUE = Some(RunQueue::new());
        }
        RUNQUEUE.as_mut().unwrap()
    }
}

/// Get the process table (for syscalls).
pub fn process_table() -> &'static mut ProcessTable {
    pt()
}

fn pt() -> &'static mut ProcessTable {
    unsafe {
        if PROCESS_TABLE.is_none() {
            PROCESS_TABLE = Some(ProcessTable::new());
        }
        PROCESS_TABLE.as_mut().unwrap()
    }
}

// ---------------------------------------------------------------------------
// Scheduler API
// ---------------------------------------------------------------------------

/// Get the `AddressSpaceId` of the currently running thread.
pub fn current_thread_address_space() -> AddressSpaceId {
    rq().get(current_thread_id())
        .map(|t| t.address_space)
        .unwrap_or(0)
}

/// Wake up a sleeping thread.
pub fn wake(id: ThreadId) {
    let _guard = unsafe { vivanta_arch_api::interrupts::disable_interrupts() };

    if let Some(t) = rq().get_mut(id) {
        if t.state == ThreadState::Sleeping {
            t.sleep_until = None;
            t.state = ThreadState::Ready;
        }
    }
}

/// Check for sleeping threads that should be woken up.
/// Called from scheduler_tick().
pub fn check_sleeping_threads() {
    let current_tick = unsafe { vivanta_arch_api::boot::timer::ticks() };

    let to_wake: Vec<ThreadId> = rq()
        .iter()
        .filter(|t| t.state == ThreadState::Sleeping)
        .filter(|t| t.sleep_until.map_or(false, |until| current_tick >= until))
        .map(|t| t.id)
        .collect();

    for id in to_wake {
        wake(id);
    }
}

pub fn register(thread: Thread) {
    rq().insert(thread).expect("runqueue full");
}

/// Create a thread with a pre-initialized ArchContext (for fork).
/// The caller must have already set up the kernel stack with ThreadContext
/// at the bottom and ExceptionFrame at the top.
pub fn create_thread_with_context(
    context: vivanta_arch_api::context::ArchContext,
    kernel_stack_pa: u64,
    address_space: crate::vmm::AddressSpaceId,
    priority: crate::scheduler::thread::Priority,
) -> ThreadId {
    let id = rq().alloc_id();
    let thread = Thread {
        id,
        state: ThreadState::Created,
        priority,
        context,
        entry: None,
        address_space,
        level: vivanta_arch_api::context::ExecutionLevel::User,
        sleep_until: None,
        kernel_stack_pa: Some(kernel_stack_pa),
    };
    register(thread);
    id
}

/// Create a Task for an existing thread (for fork).
/// Returns the new TaskId.
pub fn create_task_for_thread(
    thread_id: ThreadId,
    address_space: crate::vmm::AddressSpaceId,
    parent: Option<crate::scheduler::task::TaskId>,
) -> crate::scheduler::task::TaskId {
    use crate::scheduler::task::Task;
    let mut task = Task::new(0, thread_id, address_space); // ID will be set by ProcessTable
    if let Some(parent_id) = parent {
        task.set_parent(parent_id);
    }
    let handle = pt().create(task);
    // Update parent's children list
    if let (Some(h), Some(parent_id)) = (handle, parent) {
        if let Some(parent_task) = pt().lookup_mut(parent_id) {
            parent_task.add_child(h.id);
        }
    }
    handle.expect("process table full").id
}

/// Make a freshly created thread runnable.
///
/// Split from creation on purpose: a thread must not be schedulable before its
/// owning `Task` record exists, because `thread_exit` records the exit code
/// through that record. Publishing earlier lets a timer IRQ schedule a user
/// thread whose exit code is then silently dropped.
pub fn publish_thread(id: ThreadId) {
    thread_set_state(id, ThreadState::Ready);
}

pub fn create_user_thread(
    kernel_stack_top: usize,
    kernel_stack_bottom: usize,
    user_stack_top: usize,
    entry: usize,
    address_space: AddressSpaceId,
    priority: Priority,
) -> ThreadId {
    let ctx = unsafe {
        vivanta_arch_api::context::context_init(
            kernel_stack_top,
            kernel_stack_bottom,
            user_stack_top,
            entry,
            vivanta_arch_api::context::ExecutionLevel::User,
        )
    };
    let id = rq().alloc_id();
    let thread = Thread {
        id,
        state: ThreadState::Created,
        priority,
        context: ctx,
        entry: None,
        address_space,
        level: vivanta_arch_api::context::ExecutionLevel::User,
        sleep_until: None,
        kernel_stack_pa: Some((kernel_stack_top - KERNEL_STACK_SIZE) as u64),
    };
    register(thread);
    id
}

pub fn create_kernel_thread(
    entry: ThreadEntry,
    _arg: usize,
    alloc: &mut impl FrameAllocator,
    address_space: AddressSpaceId,
    priority: Priority,
) -> ThreadId {
    // Kernel stack: KERNEL_STACK_SIZE (64 KiB) must be physically contiguous
    // so SP_EL1 is a valid single stack. Use the explicit contiguous contract.
    let stack_base = alloc
        .alloc_contiguous(KERNEL_STACK_SIZE / 4096)
        .expect("kernel stack contiguous alloc failed")
        .addr;
    let stack_top = (stack_base as usize) + KERNEL_STACK_SIZE;
    let stack_bottom = stack_base as usize;
    let ctx = unsafe {
        vivanta_arch_api::context::context_init(
            stack_top,
            stack_bottom,
            0, // user_stack_top — vivanta_kernel threads don't use EL0
            thread_trampoline as *const () as usize,
            vivanta_arch_api::context::ExecutionLevel::Kernel,
        )
    };
    let id = rq().alloc_id();
    let thread = Thread {
        id,
        state: ThreadState::Created,
        priority,
        context: ctx,
        entry: Some(entry),
        address_space,
        level: vivanta_arch_api::context::ExecutionLevel::Kernel,
        sleep_until: None,
        kernel_stack_pa: Some(stack_base),
    };
    register(thread);
    id
}

// ---------------------------------------------------------------------------
// Context switch
// ---------------------------------------------------------------------------

pub fn yield_now() {
    yield_now_with(SwitchOrigin::Voluntary, 0)
}

fn yield_now_with(origin: SwitchOrigin, frame: usize) {
    // The switch origin and the exception-frame base are consumed only by
    // the failpoint harness. Without it they carry no information, so drop
    // them explicitly rather than letting the compiler warn.
    #[cfg(not(feature = "sched-failpoint"))]
    let _ = (origin, frame);

    let _guard = unsafe { vivanta_arch_api::interrupts::disable_interrupts() };

    let current_id = current_thread_id();
    let current_as = rq().get(current_id).map(|t| t.address_space).unwrap_or(0);

    let next_id = match rq().find_next_ready(current_id, true) {
        Some(id) => id,
        None => {
            return;
        }
    };

    if current_id == next_id {
        return;
    }

    // G4 running invariant: exactly one thread Running at any instant.
    // Transition order:
    //   current: Running -> Ready
    //   next:    Ready  -> Running   (BEFORE the context switch, so an EL0
    //            thread entered via eret_to_user_stub is already Running;
    //            the post-switch bookkeeping can no longer be skipped)
    thread_set_state(current_id, ThreadState::Ready);
    thread_set_state(next_id, ThreadState::Running);

    // Activate address space if different
    let next_as = rq().get(next_id).unwrap().address_space;

    if next_as != current_as {
        if cfg!(feature = "trace-address-space") {
            vivanta_boot_common::println!("  [AS switch] thread {} → {}", current_id, next_id);
        }
        let root = crate::vmm::address_space::lookup_root(next_as);
        unsafe {
            vivanta_arch_api::mmu::activate_address_space(root);
        }
    }

    // Publish the new identity as the LAST thing before the switch. Interrupts
    // are not really masked in this kernel, so the window between moving
    // CURRENT_THREAD and actually switching is a race: a tick landing in it
    // would save this thread's registers into the *next* thread's slot.
    // Doing the (potentially TLB-flushing) address-space switch first keeps
    // that window down to the switch call itself.
    CURRENT_THREAD.store(next_id, Ordering::Relaxed);

    // Perform context switch
    unsafe {
        #[cfg(feature = "sched-failpoint")]
        failpoint::record_switch(origin, frame);

        // Copy the next context out first (ArchContext is Copy) so the
        // runqueue is only mutably borrowed once — two rq() calls here would
        // alias the same static store.
        let next_ctx = rq().get(next_id).unwrap().context;
        vivanta_arch_api::context::context_switch(
            &mut rq().get_mut(current_id).unwrap().context,
            next_ctx,
        );
    }
    // We are running as `next` again (it was set Running before the switch).
    //
    // A timer-originated resume is still inside the exception epilogue: the
    // interrupted frame is live on the kernel stack. Unmasking here lets a
    // second tick nest inside that epilogue and overwrite the saved context.
    // Keep IRQs masked and let the vector epilogue restore SPSR in the same
    // `eret` that retires the frame.
    //
    // `frame == 0` is the current proxy for a resume that is not timer-driven
    // (a voluntary yield from thread context). A syscall-originated yield also
    // passes 0 today but still has a live frame; that window is W1 step 2 in
    // docs/planning/mission-2026-12/00-front.md and must not be mistaken for
    // "fixed" by this condition.
    if frame == 0 {
        unsafe { vivanta_arch_api::interrupts::enable_interrupts() };
    }
    core::mem::forget(_guard);

    // Failpoint F3 — nested scheduler entry inside the resume window.
    //
    // This is the open race (mission 2026-10). Unmasking interrupts above
    // happens while the CPU is still inside the exception-handler call chain
    // that led to the switch: the chain has not unwound past the vector
    // epilogue yet, so the victim's ExceptionFrame at [SP_EL1 - 272] — which
    // still holds the victim's EL0 state — is still live. A timer IRQ taken
    // in that window pushes a SECOND frame over the first, destroying the
    // victim's saved EL0 context; when the chain finally unwinds and erets,
    // the thread resumes at the wrong PC and never completes its exit path.
    //
    // The failpoint reproduces the "second scheduler entry while an exception
    // frame is live" condition deterministically instead of waiting for the
    // hardware to deliver a tick inside a window a few instructions wide.
    #[cfg(feature = "sched-failpoint")]
    {
        failpoint::RESUME_UNMASKS.fetch_add(1, Ordering::Relaxed);
        if frame != 0 {
            failpoint::RESUME_IN_FRAME.fetch_add(1, Ordering::Relaxed);
        }
        // F3 must inject the CAUSE, not the consequence: a live timer frame
        // with IRQs actually unmasked. Before the fix this is true and the
        // reproducer fires; after it, the condition is false and the fire
        // mode stays clean.
        if failpoint::is_armed(failpoint::FP_F3_RESUME_NESTED)
            && frame != 0
            && unsafe { vivanta_arch_api::interrupts::interrupts_enabled() }
        {
            failpoint::RESUME_NESTED_ENTRIES.fetch_add(1, Ordering::Relaxed);
            schedule_tick();
            maybe_reschedule(frame);
        }
    }
}

pub fn schedule_tick() {
    check_sleeping_threads();
    NEED_RESCHEDULE.store(true, Ordering::Relaxed);
}

pub fn maybe_reschedule(frame: usize) {
    if !NEED_RESCHEDULE.load(Ordering::Relaxed) {
        return;
    }
    NEED_RESCHEDULE.store(false, Ordering::Relaxed);
    #[cfg(feature = "sched-failpoint")]
    {
        failpoint::CONSUMED_NO_SWITCH.fetch_add(1, Ordering::Relaxed);
    }
    // The exception-frame base is threaded down to the switch site: it is
    // only meaningful for a switch made from inside an exception handler.
    yield_now_with(SwitchOrigin::Timer, frame);
}

// ---------------------------------------------------------------------------
// Thread lifecycle
// ---------------------------------------------------------------------------

/// Find the Task that owns the given thread, if any.
///
/// M6: threads are owned by Tasks (`Task.threads`); this is how the scheduler
/// links a terminating thread back to its process container.
pub fn task_for_thread(tid: ThreadId) -> Option<TaskId> {
    pt().iter()
        .find(|t| t.threads.contains(&tid))
        .map(|t| t.task_id)
}

extern "C" fn thread_trampoline(_arg: usize) {
    // First entry of a kernel thread: the previous thread's InterruptGuard is
    // still "held" across the context switch, so IRQs are disabled here.
    // Enable them so timer preemption can reschedule this thread (G4).
    unsafe {
        vivanta_arch_api::interrupts::enable_interrupts();
    }
    let current_id = current_thread_id();
    // M6: when a task's first thread starts executing, mark the task Running.
    if let Some(tid) = task_for_thread(current_id) {
        if let Some(task) = pt().lookup_mut(tid) {
            if task.state == TaskState::Created {
                task.state = TaskState::Running;
            }
        }
    }
    let entry = rq()
        .get(current_id)
        .and_then(|t| t.entry)
        .expect("trampoline: no entry");
    thread_set_state(current_id, ThreadState::Running);
    entry(0);
    thread_exit(0); // entry returned => normal completion
}

/// Called from the arch EL0 fault handler (G3 fault containment): terminate
/// the current task without returning to EL0. A fault is an abnormal exit
/// (convention: negative code).
#[unsafe(no_mangle)]
pub extern "Rust" fn user_fault_terminate() -> ! {
    thread_exit(-1)
}

/// Terminate the current thread and mark its owning Task as exited.
///
/// M6 (G6-A/G6-B): the process container learns the thread's exit code so
/// `Task::exit()` / `TaskState::Exited` become real, and the parent/monitor
/// can collect it on reap.
pub fn thread_exit(exit_code: i32) -> ! {
    let _guard = unsafe { vivanta_arch_api::interrupts::disable_interrupts() };

    // Snapshot the current ThreadId FIRST (ThreadId is stable across slot
    // reuse; never read it after cleanup may have removed/reused slots).
    let current_id = current_thread_id();
    let current_as = rq().get(current_id).unwrap().address_space;

    // M6 (G6-A/G6-B): notify the owning Task of this thread's exit code.
    // Only the LAST thread of a task transitions it to Exited; intermediate
    // threads just end (state stays Running until the last one).
    if let Some(tid) = task_for_thread(current_id) {
        let remaining = pt()
            .lookup(tid)
            .map(|t| {
                t.threads
                    .iter()
                    .filter(|th| **th != current_id && rq().get(**th).is_some())
                    .count()
            })
            .unwrap_or(0);
        if remaining == 0 {
            if let Some(task) = pt().lookup_mut(tid) {
                if task.state != TaskState::Exited {
                    task.exit(exit_code);
                    let parent = task.parent;
                    vivanta_boot_common::println!(
                        "  [task] Task {} -> Exited code={} parent={:?}",
                        tid,
                        exit_code,
                        parent
                    );
                    // Send SIGCHLD to parent and wake waiters for this child (tid)
                    if let Some(parent_id) = parent {
                        if let Some(parent_task) = pt().lookup_mut(parent_id) {
                            parent_task.signals.send(crate::signal::Signal::Chld);
                        }
                    }
                    // Wake waiters waiting for tid (specific) or 0 (any)
                    // SAFETY: wake_waiters is IRQ-guarded; correct id is the exiting child's TaskId
                    wake_waiters(tid);
                }
            }
        }
    }

    // Remove previously terminated threads (never the current one — it is
    // still present; we mark it Terminated after cleanup).
    cleanup();

    thread_set_state(current_id, ThreadState::Terminated);

    // Find next thread to run
    let next_id = match rq().find_next_ready(current_id, false) {
        Some(id) => id,
        None => panic!("thread_exit: no thread to run"),
    };

    // G4 running invariant: next becomes Running BEFORE the switch so the
    // resumed thread (including an EL0 thread) is Running while executing.
    if next_id != current_id {
        thread_set_state(next_id, ThreadState::Running);
    }

    // Activate address space if different
    let next = rq().get(next_id).unwrap();
    if next.address_space != current_as {
        if cfg!(feature = "trace-address-space") {
            vivanta_boot_common::println!("  [AS switch] thread {} → {}", current_id, next_id);
        }
        let root = crate::vmm::address_space::lookup_root(next.address_space);
        unsafe {
            vivanta_arch_api::mmu::activate_address_space(root);
        }
    }

    // Publish the new identity as the last thing before the switch (same
    // reasoning as in yield_now).
    CURRENT_THREAD.store(next_id, Ordering::Relaxed);

    // Perform context switch
    unsafe {
        #[cfg(feature = "sched-failpoint")]
        failpoint::record_switch(SwitchOrigin::Exit, 0);

        // Copy the next context out first (ArchContext is Copy) so the
        // runqueue is only mutably borrowed once — two rq() calls here would
        // alias the same static store.
        let next_ctx = rq().get(next_id).unwrap().context;
        vivanta_arch_api::context::context_switch(
            &mut rq().get_mut(current_id).unwrap().context,
            next_ctx,
        );
    }
    // Only reached if the switch to `next` immediately yields back here
    // (a yield_now() of the successor). Enable IRQs for this thread and drop
    // the guard without restoring the outgoing thread's DAIF — same reason as
    // in yield_now().
    unsafe { vivanta_arch_api::interrupts::enable_interrupts() };
    core::mem::forget(_guard);
    unreachable!()
}

fn cleanup() {
    // Remove terminated threads (except boot and idle)
    let boot_id = BOOT_THREAD_ID.load(Ordering::Relaxed);
    let idle_id = IDLE_THREAD_ID.load(Ordering::Relaxed);

    let to_remove: Vec<ThreadId> = rq()
        .iter()
        .filter(|t| t.state == ThreadState::Terminated && t.id != boot_id && t.id != idle_id)
        .map(|t| t.id)
        .collect();

    for id in to_remove {
        let removed = rq().remove(id);
        if let Some(t) = removed {
            // G2 reclamation: return the contiguous kernel stack frames to the
            // physical allocator. Boot/idle threads use static stacks (None).
            if let Some(pa) = t.kernel_stack_pa {
                unsafe {
                    if let Some(alloc) = STACK_ALLOCATOR {
                        let frames = KERNEL_STACK_SIZE / 4096;
                        for i in 0..frames {
                            (*alloc).free_frame(vivanta_arch_api::pmm::PhysFrame {
                                addr: pa + (i as u64) * 4096,
                            });
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Initialization
// ---------------------------------------------------------------------------

static mut IDLE_STACK: [u8; KERNEL_STACK_SIZE] = [0; KERNEL_STACK_SIZE];

pub fn init_boot() {
    let kernel_as = crate::vmm::KERNEL_ADDRESS_SPACE_ID;
    unsafe {
        let boot_ctx = vivanta_arch_api::context::context_capture_current();
        let boot_id = rq().alloc_id();

        rq().insert(Thread {
            id: boot_id,
            state: ThreadState::Running,
            priority: Priority::Normal,
            context: boot_ctx,
            entry: None,
            address_space: kernel_as,
            level: vivanta_arch_api::context::ExecutionLevel::Kernel,
            sleep_until: None,
            kernel_stack_pa: None, // static boot stack, never freed
        })
        .expect("Failed to insert boot thread");

        BOOT_THREAD_ID.store(boot_id, Ordering::Relaxed);
        CURRENT_THREAD.store(boot_id, Ordering::Relaxed);

        // Create idle thread
        let idle_id = rq().alloc_id();
        let idle_bottom = &mut IDLE_STACK[0] as *mut u8 as usize;
        let idle_top = idle_bottom + KERNEL_STACK_SIZE;
        let idle_ctx = vivanta_arch_api::context::context_init(
            idle_top,
            idle_bottom,
            0, // user_stack_top — idle thread never enters EL0
            0,
            vivanta_arch_api::context::ExecutionLevel::Kernel,
        );

        rq().insert(Thread {
            id: idle_id,
            state: ThreadState::Ready,
            priority: Priority::Idle,
            context: idle_ctx,
            entry: None,
            address_space: kernel_as,
            level: vivanta_arch_api::context::ExecutionLevel::Kernel,
            sleep_until: None,
            kernel_stack_pa: None, // static idle stack, never freed
        })
        .expect("Failed to insert idle thread");

        IDLE_THREAD_ID.store(idle_id, Ordering::Relaxed);
    }
}

// ---------------------------------------------------------------------------
// External entry points
// ---------------------------------------------------------------------------

/// Called from the arch timer handler via the arch-api boundary.
/// Body is fully safe: it only touches kernel-internal scheduling state.
#[unsafe(no_mangle)]
pub extern "Rust" fn scheduler_tick() {
    schedule_tick();
}

/// Called from the arch IRQ dispatcher via the arch-api boundary.
/// The raw frame handle is inspected, never dereferenced here.
#[unsafe(no_mangle)]
pub extern "Rust" fn scheduler_reschedule(frame: usize) {
    maybe_reschedule(frame);
}

/// Called from kernel_main via vivanta_arch_api::boot::sched::sched_init_boot().
#[unsafe(no_mangle)]
pub extern "Rust" fn sched_init_boot() {
    init_boot();
}
