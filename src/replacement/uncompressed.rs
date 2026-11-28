use skyline::{
    hook,
    hooks::InlineCtx,
    libc::{c_void, memcpy},
    patching::Patch,
};

use crate::{offsets, reg_x};

/// Finish the stock copy before attempting replacement. The game may request its enlarged
/// destination size, but the service buffer holds only the remaining stock bytes.
fn memcpy_uncompressed_fix(ctx: &InlineCtx) {
    let buffer_size = reg_x!(ctx, 2) as usize;
    let (stock, hash) = crate::GLOBAL_FILESYSTEM.write().unwrap().sub_remaining_bytes(buffer_size);
    if stock != 0 {
        let dest = reg_x!(ctx, 0) as *mut c_void;
        let src = reg_x!(ctx, 1) as *const c_void;
        unsafe {
            memcpy(dest, src, stock);
        }
    }
    if let Some(hash) = hash {
        super::threads::handle_file_replace(hash);
    }
}

#[hook(offset = offsets::memcpy_1(), inline)]
fn memcpy_1(ctx: &InlineCtx) {
    trace!(
        target: "no-mod-path",
        "[ResInflateThread::Memcpy1] Entering function"
    );
    memcpy_uncompressed_fix(ctx)
}

#[hook(offset = offsets::memcpy_2(), inline)]
fn memcpy_2(ctx: &InlineCtx) {
    trace!(
        target: "no-mod-path",
        "[ResInflateThread::Memcpy2] Entering function"
    );
    memcpy_uncompressed_fix(ctx)
}

#[hook(offset = offsets::memcpy_3(), inline)]
fn memcpy_3(ctx: &InlineCtx) {
    trace!(
        target: "no-mod-path",
        "[ResInflateThread::Memcpy3] Entering function"
    );
    memcpy_uncompressed_fix(ctx)
}

pub fn install() {
    // Must patch memcpy offsets before we install the hooks, otherwise the inline hook will not get called
    // and might crash
    Patch::in_text(offsets::memcpy_1()).nop().expect("Unable to patch Memcpy1");
    Patch::in_text(offsets::memcpy_2()).nop().expect("Unable to patch Memcpy2");
    Patch::in_text(offsets::memcpy_3()).nop().expect("Unable to patch Memcpy3");

    skyline::install_hooks!(memcpy_1, memcpy_2, memcpy_3);
}
