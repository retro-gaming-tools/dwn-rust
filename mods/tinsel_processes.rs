//! Tinsel's process dispatcher, `tin3_dxd.exe` 0x45c4bc (Borland register
//! call, the process to start from in eax). The original longjmps onto the
//! chosen process's own stack, which recompiled code can't do; the runtime
//! runs each process on a fiber of its own instead (`host/tinsel.rs`, where
//! the tests are).

use recomp_runtime::{host, Cpu};

pub fn f_0045c4bc(cpu: &mut Cpu) {
    host::tinsel::dispatch(cpu);
}
