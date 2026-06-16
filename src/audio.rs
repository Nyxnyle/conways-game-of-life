use crate::life::{Cell, CellChange};
#[cfg(feature = "app")]
use rodio::{OutputStream, OutputStreamHandle, Sink, buffer::SamplesBuffer};

#[cfg(feature = "app")]
const SAMPLE_RATE: u32 = 44_100;
#[cfg(feature = "app")]
const CHANNELS: u16 = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToneEvent {
    pub frequency_hz: f32,
    pub duration_seconds: f32,
    pub amplitude: f32,
    pub pan: f32,
}

impl ToneEvent {
    pub fn for_change(change: CellChange, generation: u64, population: usize) -> Self {
        let cell = match change {
            CellChange::Born(cell) | CellChange::Died(cell) => cell,
        };
        let shape_hash = spatial_hash(cell, generation, population);
        let base = match change {
            CellChange::Born(_) => 180.0,
            CellChange::Died(_) => 92.0,
        };
        let frequency_hz = base * 2.0_f32.powf((shape_hash % 24) as f32 / 12.0);
        let duration_seconds = match change {
            CellChange::Born(_) => 0.13,
            CellChange::Died(_) => 0.09,
        };
        let pan = ((cell.x as f32 / 20.0).sin()).clamp(-0.85, 0.85);
        let amplitude = (0.08 + (population.min(160) as f32 / 160.0) * 0.10).clamp(0.05, 0.18);

        Self {
            frequency_hz,
            duration_seconds,
            amplitude,
            pan,
        }
    }
}

pub struct ProceduralAudio {
    #[cfg(feature = "app")]
    _stream: OutputStream,
    #[cfg(feature = "app")]
    handle: OutputStreamHandle,
}

#[cfg(feature = "app")]
impl ProceduralAudio {
    pub fn try_new() -> Option<Self> {
        let (_stream, handle) = OutputStream::try_default().ok()?;
        Some(Self { _stream, handle })
    }

    pub fn play_changes(&self, changes: &[CellChange], generation: u64, population: usize) {
        for change in changes.iter().take(28) {
            let event = ToneEvent::for_change(*change, generation, population);
            if let Ok(sink) = Sink::try_new(&self.handle) {
                sink.append(render_tone(event));
                sink.detach();
            }
        }
    }
}

#[cfg(feature = "app")]
fn render_tone(event: ToneEvent) -> SamplesBuffer<f32> {
    let frames = (SAMPLE_RATE as f32 * event.duration_seconds) as usize;
    let mut samples = Vec::with_capacity(frames * CHANNELS as usize);
    let left_gain = (1.0 - event.pan) * 0.5;
    let right_gain = (1.0 + event.pan) * 0.5;

    for frame in 0..frames {
        let t = frame as f32 / SAMPLE_RATE as f32;
        let envelope = (1.0 - t / event.duration_seconds).powf(1.8);
        let wave = (t * event.frequency_hz * std::f32::consts::TAU).sin()
            + 0.25 * (t * event.frequency_hz * 2.01 * std::f32::consts::TAU).sin();
        let sample = wave * event.amplitude * envelope;
        samples.push(sample * left_gain);
        samples.push(sample * right_gain);
    }

    SamplesBuffer::new(CHANNELS, SAMPLE_RATE, samples)
}

fn spatial_hash(cell: Cell, generation: u64, population: usize) -> u64 {
    let mut x = cell.x as i64 as u64;
    x ^= (cell.y as i64 as u64).rotate_left(17);
    x ^= generation.rotate_left(7);
    x ^= (population as u64).rotate_left(29);
    x = x.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^ (x >> 32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_change_produces_same_tone() {
        let change = CellChange::Born(Cell::new(3, -2));

        assert_eq!(
            ToneEvent::for_change(change, 8, 20),
            ToneEvent::for_change(change, 8, 20)
        );
    }

    #[test]
    fn births_and_deaths_have_different_audio_identities() {
        let born = ToneEvent::for_change(CellChange::Born(Cell::new(3, -2)), 8, 20);
        let died = ToneEvent::for_change(CellChange::Died(Cell::new(3, -2)), 8, 20);

        assert!(born.frequency_hz > died.frequency_hz);
        assert!(born.duration_seconds > died.duration_seconds);
    }

    #[test]
    fn population_changes_the_tone_color() {
        let low = ToneEvent::for_change(CellChange::Born(Cell::new(1, 1)), 1, 3);
        let high = ToneEvent::for_change(CellChange::Born(Cell::new(1, 1)), 1, 120);

        assert!(high.amplitude > low.amplitude);
    }
}
