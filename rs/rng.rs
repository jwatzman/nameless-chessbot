use std::time;

use rand_core::SeedableRng;

pub fn deterministic() -> impl rand_core::Rng {
    rand_xoshiro::Xoshiro256PlusPlus::seed_from_u64(1)
}

#[expect(dead_code)] // For later.
pub fn from_current_time() -> impl rand_core::Rng {
    // Just seed from current time nanos, truncated (wraps every ~584 years).
    let t = time::SystemTime::now()
        .duration_since(time::UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64;
    rand_xoshiro::Xoshiro256PlusPlus::seed_from_u64(t)
}
