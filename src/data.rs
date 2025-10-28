use std::{
    cell::Cell,
    sync::{LazyLock, atomic::AtomicU64},
    time::{Duration, Instant},
};

use async_std::sync::RwLock;

pub enum Phase {
    MainMenu,
    Level(u64),
    Pause(u64),
}

pub static START: LazyLock<Instant> = LazyLock::new(Instant::now);

static NANOS: AtomicU64 = AtomicU64::new(0);

pub fn update_dt() {
    NANOS.store(
        START.elapsed().as_nanos().try_into().unwrap(),
        std::sync::atomic::Ordering::Release,
    );
}

pub fn dt() -> Duration {
    Duration::from_nanos(NANOS.load(std::sync::atomic::Ordering::Relaxed))
}

/// Current game phase
pub static PHASE: RwLock<Phase> = const { RwLock::new(Phase::MainMenu) };
