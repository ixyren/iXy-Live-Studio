use ixy_core::MeterDecayRate;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

/// Snapshot of stereo audio meter readings in dBFS (`[-60.0, 0.0]`).
#[derive(Debug, Clone, Copy, Default)]
pub struct AudioLevels {
    pub magnitude_l: f32,
    pub magnitude_r: f32,
    pub peak_l: f32,
    pub peak_r: f32,
    pub peak_hold_l: f32,
    pub peak_hold_r: f32,
}

/// Lock-free atomic audio meter with OBS Studio peak-hold & decay ballistics.
pub struct AtomicAudioMeter {
    mag_l_bits: AtomicU32,
    mag_r_bits: AtomicU32,
    peak_l_bits: AtomicU32,
    peak_r_bits: AtomicU32,
    hold_l_bits: AtomicU32,
    hold_r_bits: AtomicU32,
    hold_l_ts_ms: AtomicU64,
    hold_r_ts_ms: AtomicU64,
}

impl Default for AtomicAudioMeter {
    fn default() -> Self {
        Self::new()
    }
}

impl AtomicAudioMeter {
    pub fn new() -> Self {
        let floor = (-60.0_f32).to_bits();
        Self {
            mag_l_bits: AtomicU32::new(floor),
            mag_r_bits: AtomicU32::new(floor),
            peak_l_bits: AtomicU32::new(floor),
            peak_r_bits: AtomicU32::new(floor),
            hold_l_bits: AtomicU32::new(floor),
            hold_r_bits: AtomicU32::new(floor),
            hold_l_ts_ms: AtomicU64::new(0),
            hold_r_ts_ms: AtomicU64::new(0),
        }
    }

    pub fn push_sample(
        &self,
        peak_l_db: f32,
        peak_r_db: f32,
        mag_l_db: f32,
        mag_r_db: f32,
        now_ms: u64,
        dt_sec: f32,
        decay: MeterDecayRate,
    ) {
        let prev_peak_l = f32::from_bits(self.peak_l_bits.load(Ordering::Relaxed));
        let prev_peak_r = f32::from_bits(self.peak_r_bits.load(Ordering::Relaxed));
        let fall = decay.db_per_sec() * dt_sec;

        let next_peak_l = peak_l_db.max(prev_peak_l - fall).clamp(-60.0, 0.0);
        let next_peak_r = peak_r_db.max(prev_peak_r - fall).clamp(-60.0, 0.0);
        let next_mag_l = mag_l_db.clamp(-60.0, 0.0);
        let next_mag_r = mag_r_db.clamp(-60.0, 0.0);

        self.peak_l_bits
            .store(next_peak_l.to_bits(), Ordering::Relaxed);
        self.peak_r_bits
            .store(next_peak_r.to_bits(), Ordering::Relaxed);
        self.mag_l_bits
            .store(next_mag_l.to_bits(), Ordering::Relaxed);
        self.mag_r_bits
            .store(next_mag_r.to_bits(), Ordering::Relaxed);

        self.update_hold(
            next_peak_l,
            &self.hold_l_bits,
            &self.hold_l_ts_ms,
            now_ms,
        );
        self.update_hold(
            next_peak_r,
            &self.hold_r_bits,
            &self.hold_r_ts_ms,
            now_ms,
        );
    }

    fn update_hold(
        &self,
        peak_db: f32,
        hold_bits: &AtomicU32,
        ts_ms: &AtomicU64,
        now_ms: u64,
    ) {
        let cur_hold = f32::from_bits(hold_bits.load(Ordering::Relaxed));
        let last_ms = ts_ms.load(Ordering::Relaxed);
        if peak_db >= cur_hold || now_ms.saturating_sub(last_ms) > 1500 {
            hold_bits.store(peak_db.to_bits(), Ordering::Relaxed);
            ts_ms.store(now_ms, Ordering::Relaxed);
        }
    }

    pub fn snapshot(&self) -> AudioLevels {
        AudioLevels {
            magnitude_l: f32::from_bits(self.mag_l_bits.load(Ordering::Relaxed)),
            magnitude_r: f32::from_bits(self.mag_r_bits.load(Ordering::Relaxed)),
            peak_l: f32::from_bits(self.peak_l_bits.load(Ordering::Relaxed)),
            peak_r: f32::from_bits(self.peak_r_bits.load(Ordering::Relaxed)),
            peak_hold_l: f32::from_bits(self.hold_l_bits.load(Ordering::Relaxed)),
            peak_hold_r: f32::from_bits(self.hold_r_bits.load(Ordering::Relaxed)),
        }
    }
}

/// Normalizes a dBFS value in `[-60.0, 0.0]` into `[0.0, 1.0]` for GPU meter rendering.
pub fn db_to_meter_norm(db: f32) -> f32 {
    ((db + 60.0) / 60.0).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_meter_hold_and_decay() {
        let meter = AtomicAudioMeter::new();
        meter.push_sample(-6.0, -9.0, -14.0, -18.0, 100, 0.016, MeterDecayRate::Fast);
        let snap1 = meter.snapshot();
        assert!((snap1.peak_l - (-6.0)).abs() < 0.01);
        assert!((snap1.peak_hold_l - (-6.0)).abs() < 0.01);

        // Silent sample 500ms later: peak decays, hold persists within 1500ms
        meter.push_sample(-60.0, -60.0, -60.0, -60.0, 600, 0.5, MeterDecayRate::Fast);
        let snap2 = meter.snapshot();
        assert!(snap2.peak_l < -10.0);
        assert!((snap2.peak_hold_l - (-6.0)).abs() < 0.01);

        // After 1600ms, peak hold resets to current peak
        meter.push_sample(-60.0, -60.0, -60.0, -60.0, 1800, 0.5, MeterDecayRate::Fast);
        let snap3 = meter.snapshot();
        assert!(snap3.peak_hold_l < -15.0);
    }
}
