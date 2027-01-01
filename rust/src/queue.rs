//! File audio stéréo 48 kHz entre le moteur et le micro virtuel.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};

/// 250 ms de son ; le surplus est abandonné.
const CAPACITY: usize = 24_000;
/// Au-delà de 130 ms de retard, on repart de zéro.
const LATE: usize = 12_480;

#[derive(Clone, Default)]
pub struct Queue(Arc<Mutex<VecDeque<f32>>>);

impl Queue {
    fn lock(&self) -> MutexGuard<'_, VecDeque<f32>> {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn push(&self, stereo: &[f32]) {
        let mut q = self.lock();
        if q.len() > LATE {
            q.clear();
        }
        let room = CAPACITY - q.len();
        q.extend(&stereo[..stereo.len().min(room)]);
    }

    /// Remplit `stereo` ; le manque devient du silence.
    pub fn read(&self, stereo: &mut [f32]) {
        let mut q = self.lock();
        for v in stereo {
            *v = q.pop_front().unwrap_or(0.0);
        }
    }

    pub fn clear(&self) {
        self.lock().clear();
    }
}
